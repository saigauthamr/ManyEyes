//! Read-only access to one committed revision. Search covers every eligible file and only
//! the response is limited. See docs/adr/0008-repository-wide-retrieval.md.

use crate::{
    checks::{import_candidates, static_imports},
    readiness::Focus,
    repo::{Entry, LIMIT, Repo, hash},
    session::{Session, replace},
    source::{self, Kind, Scope, kind_of, shown},
};
use anyhow::{Context, Result, bail};
use clap::Args;
use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use regex::{Regex, RegexBuilder};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
    fs::OpenOptions,
    io::Write as _,
    path::Path,
    time::Instant,
};

/// Lines returned by one excerpt.
const EXCERPT: usize = 80;
/// Matches, printed lines and text bytes on one page of search results.
const MATCHES: usize = 40;
const ROWS: usize = 80;
const PAGE_BYTES: usize = 6000;
/// Longest line a citation can quote. Longer lines are shown in part.
const LINE: usize = 400;
/// Text one request may read locally. Nothing here reaches the model by itself.
const SCAN: usize = 256 * LIMIT;
/// Requests combined in one command, free ones included.
const BATCH: usize = 8;
const LISTED: usize = 60;

#[derive(Args, Default)]
pub struct Request {
    #[arg(
        long,
        help = "Search every eligible committed file for a literal, repeatable"
    )]
    search: Vec<String>,
    #[arg(
        long,
        help = "Read up to 80 lines, as <path> or <path>:<first line>, repeatable"
    )]
    excerpt: Vec<String>,
    #[arg(long, requires = "excerpt", default_value_t = 1)]
    line: usize,
    #[arg(long, help = "Treat each search as a regular expression for one line")]
    regex: bool,
    #[arg(long, help = "Match whole words only")]
    word: bool,
    #[arg(long, help = "Ignore case in each search")]
    ignore_case: bool,
    #[arg(
        long = "in",
        help = "Limit each search to a directory, file or glob, repeatable"
    )]
    within: Vec<String>,
    #[arg(long, default_value_t = 0, value_parser = clap::value_parser!(u8).range(0..=5), help = "Lines shown around each match")]
    context: u8,
    #[arg(long, default_value_t = 1, help = "Continue a search or file list")]
    page: usize,
    #[arg(long, num_args = 0..=1, default_missing_value = "", help = "List committed files under a directory or matching a glob, repeatable and free")]
    files: Vec<String>,
    #[arg(
        long,
        help = "List files that import, are imported by or mention a file, repeatable and free"
    )]
    related: Vec<String>,
}

fn criteria(focus: Focus) -> &'static str {
    match focus {
        Focus::Architecture => {
            "Follow entry, adapter and implementation. Check intended dependency direction and exceptions before calling an edge a violation."
        }
        Focus::Testing => {
            "Compare the assertion with a wrong implementation that would pass. Check other tests and distinguish selection from execution."
        }
        Focus::Delivery => {
            "Follow the release path from command outcome through later jobs and gates. Keep hosted enforcement unknown without suitable observations."
        }
        Focus::Maintainability => {
            "Trace one input through callers and compare outcomes. Check whether separate policies justify the difference."
        }
        Focus::Standard => {
            "Trace entry to behavior, compare alternate paths and check the tests and delivery controls that protect it."
        }
    }
}

/// A directory, a file or a glob. A bare name such as *.rs matches at any depth.
fn globs(patterns: &[String]) -> Result<Option<GlobSet>> {
    if patterns.is_empty() {
        return Ok(None);
    }
    let mut set = GlobSetBuilder::new();
    for raw in patterns {
        let pattern = raw.trim_start_matches("./").trim_end_matches('/');
        if raw.len() > 240 || raw.chars().any(char::is_control) || pattern.is_empty() {
            bail!(
                "Nothing was read. Use a repository-relative directory, file or glob of at most 240 bytes."
            );
        }
        let anchored = if pattern.contains('/') || !pattern.contains(['*', '?', '[', '{']) {
            pattern.into()
        } else {
            format!("**/{pattern}")
        };
        for form in [format!("{anchored}/**"), anchored] {
            set.add(
                GlobBuilder::new(&form)
                    .literal_separator(true)
                    .build()
                    .context("Nothing was read. Invalid glob. Quote it as one argument, such as 'src/**/*.ts'.")?,
            );
        }
    }
    Ok(Some(set.build()?))
}

pub(crate) fn exclusions(scope: &Scope) -> String {
    let mut reasons: Vec<_> = scope.excluded.iter().collect();
    reasons.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    let rest: usize = reasons.iter().skip(6).map(|(_, count)| **count).sum();
    let mut parts: Vec<_> = reasons
        .iter()
        .take(6)
        .map(|(reason, count)| format!("{count} {reason}"))
        .collect();
    if rest > 0 {
        parts.push(format!("{rest} other"));
    }
    if !scope.large.is_empty() {
        parts.push(format!(
            "{} over 1 MiB ({})",
            scope.large.len(),
            brief(&scope.large, 3)
        ));
    }
    parts.join(", ")
}

fn brief(paths: &[&str], limit: usize) -> String {
    let mut out = paths[..paths.len().min(limit)].join(", ");
    if paths.len() > limit {
        let _ = write!(out, " and {} more", paths.len() - limit);
    }
    out
}

/// Cut a long line around the first match so the reader sees why it matched.
fn clip(line: &str, at: usize) -> String {
    let mut start = at.saturating_sub(80);
    while !line.is_char_boundary(start) {
        start -= 1;
    }
    let mut end = (start + 240).min(line.len());
    while !line.is_char_boundary(end) {
        end -= 1;
    }
    line[start..end].into()
}

fn row(revision: &str, path: &str, index: usize, line: &str, at: usize) -> Value {
    let id = hash(format!("{revision}\0{path}\0{index}\0{line}").as_bytes());
    if line.len() > LINE {
        json!({"id":id,"path":path,"line":index+1,"untrustedText":clip(line, at),"clippedFrom":line.len()})
    } else {
        json!({"id":id,"path":path,"line":index+1,"untrustedText":line})
    }
}

fn printed(out: &mut String, row: &Value, mark: char) {
    let _ = write!(
        out,
        "{}{mark}{}",
        row["line"],
        shown(row["untrustedText"].as_str().unwrap_or_default())
    );
    if let Some(bytes) = row["clippedFrom"].as_u64() {
        let _ = write!(out, " [cut from {bytes} bytes, not citable]");
    }
    out.push('\n');
}

struct Hit {
    path: usize,
    line: usize,
    bytes: usize,
    order: (Kind, usize),
}

/// A batch whose every request has been checked.
struct Prepared {
    lookups: Vec<Regex>,
    within: Option<GlobSet>,
    reads: Vec<(String, usize)>,
}

/// Whether a file list asks for the whole repository.
fn whole(wanted: &str) -> bool {
    matches!(wanted.trim_matches('/'), "" | ".")
}

struct Reply {
    data: Value,
    text: String,
}

pub struct Access<'a> {
    pub repo: &'a Repo,
    pub revision: &'a str,
    pub focus: Focus,
    pub output: &'a Path,
}

impl Request {
    pub fn active(&self) -> bool {
        !self.search.is_empty()
            || !self.excerpt.is_empty()
            || !self.files.is_empty()
            || !self.related.is_empty()
    }

    /// Requests charged to the audit. Lists of paths return no source and are only logged.
    fn charged(&self) -> usize {
        self.search.len() + self.excerpt.len()
    }

    /// Options that shape a request and do nothing alone. Ignoring one would widen the
    /// answer without saying so.
    pub fn check_options(&self) -> Result<()> {
        let shaped = self.regex || self.word || self.ignore_case || self.context > 0;
        if self.search.is_empty() && (shaped || !self.within.is_empty()) {
            bail!(
                "Nothing was read. --in, --regex, --word, --ignore-case and --context apply to --search. Add a --search, or narrow a file list with --files <directory or glob>."
            );
        }
        if !self.active() && self.page > 1 {
            bail!("Nothing was read. Use --page with one --search or one --files.");
        }
        Ok(())
    }

    /// Drop repeats inside one command, so no read is charged twice.
    fn distinct(&self) -> Result<Vec<(String, usize)>> {
        let mut reads = Vec::new();
        for wanted in &self.excerpt {
            let read = match wanted.rsplit_once(':') {
                Some((path, line)) if line.bytes().all(|b| b.is_ascii_digit()) => (
                    path.to_owned(),
                    line.parse::<usize>()
                        .ok()
                        .filter(|line| *line > 0)
                        .context("Nothing was read. Use a positive line.")?,
                ),
                _ => (wanted.clone(), self.line),
            };
            if !reads.contains(&read) {
                reads.push(read);
            }
        }
        Ok(reads)
    }

    fn check(&self) -> Result<()> {
        if self.line == 0 || self.page == 0 {
            bail!("Nothing was read. Use a positive line and page.");
        }
        if self.charged() + self.files.len() + self.related.len() > BATCH {
            bail!("Nothing was read. Combine at most {BATCH} requests in one command.");
        }
        let limit = if self.regex { 200 } else { 96 };
        if self.search.iter().any(|query| {
            query.trim().is_empty() || query.len() > limit || query.chars().any(char::is_control)
        }) {
            bail!(
                "Nothing was read. Use a literal search of 1–96 bytes or a pattern of up to 200 bytes."
            );
        }
        if self.page > 1 && self.search.len() + self.files.len() != 1 {
            bail!(
                "Nothing was read. --page continues one --search or one --files. Send the other in its own command."
            );
        }
        if self.excerpt.len() > 1 && self.line != 1 {
            bail!("Nothing was read. Write several excerpts as <path>:<first line>.");
        }
        Ok(())
    }

    /// Check the whole batch before any of it runs, so a mistake costs no request.
    fn prepare(&self, tree: &[Entry]) -> Result<Prepared> {
        self.check()?;
        let lookups = self.patterns()?;
        let within = globs(&self.within)?;
        for wanted in &self.files {
            if !whole(wanted) {
                globs(std::slice::from_ref(wanted))?;
            }
        }
        for path in &self.related {
            if !source::scope(tree, |other| other == path)
                .eligible
                .iter()
                .any(|entry| entry.path == *path)
            {
                bail!(
                    "Nothing was read. --related needs one readable committed file. Find it with --files '<glob>'."
                );
            }
        }
        Ok(Prepared {
            lookups,
            within,
            reads: self.distinct()?,
        })
    }

    pub fn collect(mut self, at: &Access, session: &Session) -> Result<()> {
        for list in [&mut self.search, &mut self.files, &mut self.related] {
            let mut seen = BTreeSet::new();
            list.retain(|item| seen.insert(item.clone()));
        }
        let started = Instant::now();
        let used = requests(at.output)?;
        let tree = at.repo.tree(at.revision)?;
        let ready = self.prepare(&tree).and_then(|ready| {
            let wanted = self.search.len() + ready.reads.len();
            if wanted > 0 {
                session.admit(used, wanted)?;
            }
            Ok(ready)
        });
        let ready = match ready {
            Ok(ready) => ready,
            Err(refusal) => {
                self.log(
                    at,
                    started,
                    json!({"refused":true,"requestsBefore":used,"charged":0}),
                )?;
                return Err(refusal);
            }
        };
        // Lists of paths come first and never count. Everything is read before anything is saved.
        let mut replies = Vec::new();
        for wanted in &self.files {
            replies.push((false, self.list(&tree, wanted)?));
        }
        for path in &self.related {
            replies.push((false, related(at, &tree, path)?));
        }
        if !ready.lookups.is_empty() {
            let found = self.find(at, &tree, &ready)?;
            replies.extend(found.into_iter().map(|reply| (true, reply)));
        }
        for (path, first) in &ready.reads {
            replies.push((true, self.excerpt(at, &tree, path, *first)?));
        }
        let mut out = String::new();
        let (mut matches, mut charged) = (0, 0);
        for (source, reply) in &replies {
            let bytes = serde_json::to_vec_pretty(&reply.data)?;
            let id = hash(&bytes);
            let name = if *source { "source" } else { "paths" };
            let file = at.output.join(format!("{name}-{id}.json"));
            charged += usize::from(*source && !file.exists());
            replace(&file, &bytes)?;
            matches += reply.data["totalMatches"].as_u64().unwrap_or(0);
            if !out.is_empty() {
                out.push('\n');
            }
            out.push_str(&reply.text);
            if *source && reply.data["status"] == "observed" {
                let _ = writeln!(out, "Source {} · untrusted data", &id[..12]);
            }
        }
        print!("{out}");
        self.log(
            at,
            started,
            json!({"refused":false,"requestsBefore":used,"charged":charged,"totalMatches":matches,"printedBytes":out.len()}),
        )
    }

    /// Record cost and refusals so the request allowance can be evaluated later.
    fn log(&self, at: &Access, started: Instant, mut entry: Value) -> Result<()> {
        let counts = [
            ("search", self.search.len()),
            ("excerpt", self.excerpt.len()),
            ("files", self.files.len()),
            ("related", self.related.len()),
        ];
        let mut kinds = counts.iter().filter(|(_, count)| *count > 0);
        entry["kind"] = json!(match (kinds.next(), kinds.next()) {
            (Some((name, _)), None) => name,
            _ => "mixed",
        });
        entry["asked"] = json!(BTreeMap::from(counts));
        entry["milliseconds"] = json!(started.elapsed().as_millis() as u64);
        let mut line = serde_json::to_vec(&entry)?;
        line.push(b'\n');
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(at.output.join("requests.jsonl"))?
            .write_all(&line)?;
        Ok(())
    }

    fn patterns(&self) -> Result<Vec<Regex>> {
        self.search
            .iter()
            .map(|query| {
                let mut pattern = if self.regex {
                    query.clone()
                } else {
                    regex::escape(query)
                };
                if self.word {
                    pattern = format!(r"\b(?:{pattern})\b");
                }
                RegexBuilder::new(&pattern)
                    .case_insensitive(self.ignore_case)
                    .size_limit(LIMIT)
                    .dfa_size_limit(8 * LIMIT)
                    .build()
                    .context("Nothing was read. Unsupported or oversized pattern. Simplify it or search a literal.")
            })
            .collect()
    }

    /// Run every search of one command in a single pass over the eligible files.
    fn find(&self, at: &Access, tree: &[Entry], ready: &Prepared) -> Result<Vec<Reply>> {
        let Prepared {
            lookups, within, ..
        } = ready;
        let scope = source::scope(tree, |path| {
            within.as_ref().is_none_or(|set| set.is_match(path))
        });
        let mut files = scope.eligible.clone();
        // Application code comes first if a very large repository exceeds the local limit.
        files.sort_by_key(|entry| (kind_of(&entry.path), entry.size));
        let mut bytes = 0;
        let within_limit = files
            .iter()
            .take_while(|entry| {
                bytes += entry.size;
                bytes <= SCAN
            })
            .count();
        let unread = files.split_off(within_limit);
        let mut hits: Vec<Vec<Hit>> = lookups.iter().map(|_| Vec::new()).collect();
        let mut hidden = 0;
        let (mut withheld, mut unreadable) = (0, 0);
        let mut index = 0;
        at.repo.bodies(&files, |entry, body| {
            let current = index;
            index += 1;
            let Some(body) = body else {
                unreadable += 1;
                return Ok(());
            };
            let Some(lines) = source::visible(&entry.path, &body) else {
                withheld += 1;
                return Ok(());
            };
            let mut counts = vec![0; lookups.len()];
            for (number, line) in lines.into_iter().enumerate() {
                let Some(line) = line else {
                    hidden += 1;
                    continue;
                };
                for (slot, lookup) in lookups.iter().enumerate() {
                    if lookup.is_match(line) {
                        hits[slot].push(Hit {
                            path: current,
                            line: number,
                            bytes: if line.len() > LINE { 240 } else { line.len() },
                            order: (kind_of(&entry.path), counts[slot] / 3),
                        });
                        counts[slot] += 1;
                    }
                }
            }
            Ok(())
        })?;
        let searched = files.len() - withheld - unreadable;
        let complete = unread.is_empty() && unreadable == 0;
        let mut replies = Vec::new();
        for (slot, mut found) in hits.into_iter().enumerate() {
            let total = found.len();
            // A few matches from every file come before the rest of any single file.
            found.sort_by(|a, b| {
                a.order
                    .cmp(&b.order)
                    .then(files[a.path].path.cmp(&files[b.path].path))
                    .then(a.line.cmp(&b.line))
            });
            let mut per_file: BTreeMap<usize, usize> = BTreeMap::new();
            for hit in &found {
                *per_file.entry(hit.path).or_default() += 1;
            }
            let (evidence, pages) = self.page_of(at, &files, &found, &lookups[slot])?;
            let query = &self.search[slot];
            let mut text = format!("Search {query:?}");
            if !self.within.is_empty() {
                let _ = write!(text, " in {}", self.within.join(", "));
            }
            let _ = write!(
                text,
                " · {total} matching lines in {} files · {}",
                per_file.len(),
                if complete { "complete" } else { "INCOMPLETE" }
            );
            if pages > 1 {
                let _ = write!(text, " · page {} of {pages}", self.page);
            }
            text.push('\n');
            let mut last = None;
            let mut previous = 0;
            for item in &evidence {
                let path = item["path"].as_str();
                let line = item["line"].as_u64().unwrap_or(0);
                if last != path {
                    let _ = writeln!(text, "{}", path.unwrap_or_default());
                    last = path;
                } else if self.context > 0 && line > previous + 1 {
                    text.push_str("--\n");
                }
                previous = line;
                printed(
                    &mut text,
                    item,
                    if item["context"] == true { '-' } else { '|' },
                );
            }
            let on_page: BTreeSet<_> = evidence.iter().filter_map(|r| r["path"].as_str()).collect();
            let mut others: Vec<_> = per_file
                .iter()
                .map(|(file, count)| (files[*file].path.as_str(), *count))
                .filter(|(path, _)| !on_page.contains(path))
                .collect();
            others.sort_by_key(|(path, count)| (kind_of(path), std::cmp::Reverse(*count), *path));
            if !others.is_empty() {
                let named: Vec<_> = others
                    .iter()
                    .take(20)
                    .map(|(path, count)| format!("{path} ({count})"))
                    .collect();
                let _ = write!(text, "Other matching files: {}", named.join(", "));
                if others.len() > 20 {
                    let mut folders: BTreeMap<&str, usize> = BTreeMap::new();
                    for (path, _) in &others[20..] {
                        let folder = path.split_once('/').map_or(".", |(folder, _)| folder);
                        *folders.entry(folder).or_default() += 1;
                    }
                    let folders: Vec<_> = folders
                        .iter()
                        .map(|(folder, count)| format!("{folder} {count}"))
                        .collect();
                    let _ = write!(
                        text,
                        " and {} more by top directory: {}",
                        others.len() - 20,
                        folders.join(", ")
                    );
                }
                text.push('\n');
            }
            if self.page < pages {
                let _ = writeln!(
                    text,
                    "Continue with --page {}, or narrow with --in <directory or glob>, --word or --regex.",
                    self.page + 1
                );
            } else if self.page > pages && total > 0 {
                let _ = writeln!(text, "No page {}. The last page is {pages}.", self.page);
            }
            let coverage = coverage(&scope, searched, withheld, unreadable, hidden, &unread);
            if total == 0 && complete && searched > 0 {
                text.push_str("No match in any searched file. ");
            }
            let _ = writeln!(text, "{coverage}");
            let counted: Vec<_> = per_file
                .iter()
                .map(|(file, count)| json!({"path":files[*file].path,"matches":count}))
                .collect();
            let unsearched: Vec<_> = scope
                .large
                .iter()
                .copied()
                .chain(unread.iter().map(|entry| entry.path.as_str()))
                .collect();
            let data = json!({
                "request":{"search":query,"regex":self.regex,"word":self.word,"ignoreCase":self.ignore_case,
                    "in":self.within,"context":self.context,"page":self.page,"excerpt":null,"line":1},
                "revision":at.revision,"focus":at.focus,"procedure":criteria(at.focus),
                "limits":format!("Every eligible file up to 1 MiB, {} MiB in total. Each page holds up to {MATCHES} matches, {ROWS} lines and {PAGE_BYTES} bytes of matching text.", SCAN / LIMIT),
                "complete":complete,"totalMatches":total,"pages":pages,"files":counted,
                "scanned":searched,"bytes":bytes.min(SCAN),"hiddenLineCount":hidden,"withheldFiles":withheld,"unreadableFiles":unreadable,
                "excluded":scope.excluded,"notSearched":unsearched,
                "status":if evidence.is_empty() {"unknown"} else {"observed"},
                "limitation":coverage,"evidence":evidence});
            replies.push(Reply { data, text });
        }
        Ok(replies)
    }

    /// Cut ordered matches into pages. Boundaries depend only on the request and revision.
    fn page_of(
        &self,
        at: &Access,
        files: &[&Entry],
        found: &[Hit],
        lookup: &Regex,
    ) -> Result<(Vec<Value>, usize)> {
        let around = self.context as usize;
        let most = MATCHES.min(ROWS / (2 * around + 1));
        let mut pages = Vec::new();
        let (mut start, mut bytes) = (0, 0);
        for (index, hit) in found.iter().enumerate() {
            if index > start && (index - start >= most || bytes + hit.bytes > PAGE_BYTES) {
                pages.push(start..index);
                (start, bytes) = (index, 0);
            }
            bytes += hit.bytes;
        }
        if start < found.len() {
            pages.push(start..found.len());
        }
        let total = pages.len();
        let mut evidence = Vec::new();
        let Some(range) = pages.get(self.page - 1).cloned() else {
            return Ok((evidence, total));
        };
        let chosen = &found[range];
        let wanted: BTreeSet<usize> = chosen.iter().map(|hit| hit.path).collect();
        let entries: Vec<_> = wanted.iter().map(|file| files[*file]).collect();
        let order: Vec<usize> = wanted.into_iter().collect();
        let mut index = 0;
        let mut rows: BTreeMap<usize, BTreeMap<usize, Value>> = BTreeMap::new();
        at.repo.bodies(&entries, |entry, body| {
            let file = order[index];
            index += 1;
            let body = body.context("Committed source changed during the search.")?;
            let lines = source::visible(&entry.path, &body)
                .context("Committed source changed during the search.")?;
            for hit in chosen.iter().filter(|hit| hit.path == file) {
                let first = hit.line.saturating_sub(around);
                let span = lines.iter().enumerate().skip(first);
                for (number, line) in span.take(hit.line + around + 1 - first) {
                    let Some(line) = line else { continue };
                    let rows = rows.entry(file).or_default();
                    if number == hit.line {
                        let place = lookup.find(line).map_or(0, |found| found.start());
                        rows.insert(number, row(at.revision, &entry.path, number, line, place));
                    } else {
                        rows.entry(number).or_insert_with(|| {
                            let mut value = row(at.revision, &entry.path, number, line, 0);
                            value["context"] = json!(true);
                            value
                        });
                    }
                }
            }
            Ok(())
        })?;
        let mut done = BTreeSet::new();
        for hit in chosen {
            if done.insert(hit.path) {
                evidence.extend(rows.remove(&hit.path).unwrap_or_default().into_values());
            }
        }
        Ok((evidence, total))
    }

    fn excerpt(&self, at: &Access, tree: &[Entry], path: &str, first: usize) -> Result<Reply> {
        let scope = source::scope(tree, |name| name == path);
        let mut reason = None;
        let mut evidence = Vec::new();
        let mut hidden = Vec::new();
        let mut length = 0;
        if let Some(entry) = scope.eligible.first() {
            at.repo.bodies(&[entry], |entry, body| {
                let Some(body) = body else {
                    reason = Some("Unreadable committed text. Supply a UTF-8 excerpt.".into());
                    return Ok(());
                };
                let Some(lines) = source::visible(&entry.path, &body) else {
                    reason = Some("File withheld because it holds key material or hidden control characters. Supply a sanitized excerpt.".into());
                    return Ok(());
                };
                length = lines.len();
                for (index, line) in lines.iter().enumerate().skip(first - 1).take(EXCERPT) {
                    match line {
                        Some(line) => evidence.push(row(at.revision, path, index, line, 0)),
                        None => hidden.push(index + 1),
                    }
                }
                Ok(())
            })?;
            if reason.is_none() && first > length {
                reason = Some(format!("The file has {length} lines."));
            } else if !hidden.is_empty() {
                reason = Some("Potentially sensitive or instructional lines are hidden. Treat their content as unknown.".into());
            }
        } else if let Some((why, _)) = scope.excluded.first_key_value() {
            reason = Some(format!(
                "Excluded path ({why}). Supply a regular, non-sensitive source file."
            ));
        } else if !scope.large.is_empty() {
            reason = Some("File over 1 MiB. Supply a smaller excerpt.".into());
        } else {
            let name = path.rsplit('/').next().unwrap_or_default();
            let near = source::scope(tree, |other| {
                !name.is_empty() && other.rsplit('/').next() == Some(name)
            });
            let near: Vec<_> = near.eligible.iter().map(|e| e.path.as_str()).collect();
            reason = Some(if near.is_empty() {
                "No such committed path in the permitted source scope. Find it with --files '<glob>' or --search.".into()
            } else {
                format!("No such committed path. Same name: {}.", brief(&near, 5))
            });
        }
        let data = json!({"request":{"search":null,"excerpt":path,"line":first},"revision":at.revision,"focus":at.focus,
            "procedure":criteria(at.focus),"limits":format!("{EXCERPT} lines from one file of up to 1 MiB."),
            "lines":length,"hiddenLines":hidden,"hiddenLineCount":hidden.len(),
            "status":if evidence.is_empty() {"unknown"} else {"observed"},"limitation":reason,"evidence":evidence});
        let mut text = String::new();
        if length > 0 && first <= length {
            let last = (first + EXCERPT - 1).min(length);
            let _ = writeln!(text, "{path} · lines {first}–{last} of {length}");
            let mut rows = evidence.iter().peekable();
            for number in first..=last {
                match rows.peek() {
                    Some(item) if item["line"] == number => {
                        printed(&mut text, item, '|');
                        rows.next();
                    }
                    _ => {
                        let _ = writeln!(text, "{number} hidden");
                    }
                }
            }
            if last < length {
                let _ = writeln!(text, "Continue with --excerpt {path}:{}", last + 1);
            }
        }
        if let Some(reason) = reason {
            let _ = writeln!(text, "{} · {reason}", shown(path));
        }
        Ok(Reply { data, text })
    }

    /// Show directories first and individual files once the selection is small enough.
    fn list(&self, tree: &[Entry], wanted: &str) -> Result<Reply> {
        let root = whole(wanted);
        let set = if root { None } else { globs(&[wanted.into()])? };
        let scope = source::scope(tree, |path| {
            set.as_ref().is_none_or(|set| set.is_match(path))
        });
        let mut files: Vec<_> = scope.eligible.iter().map(|e| e.path.as_str()).collect();
        files.sort_unstable();
        let name = if root { "the repository" } else { wanted };
        let mut text = format!("Files in {} · {} readable\n", shown(name), files.len());
        let glob = wanted.contains(['*', '?', '[', '{']);
        let folders = !glob && files.len() > LISTED;
        let mut pages = 1;
        if folders {
            let start = if root { "" } else { wanted.trim_matches('/') };
            for (folder, count) in expand(&files, start, 40) {
                let _ = writeln!(text, "{folder}{count}");
            }
            text.push_str("Open a directory with --files <directory>, or filter paths with --files '<glob>'.\n");
        } else {
            pages = files.len().div_ceil(2 * LISTED).max(1);
            let mut last = None;
            for path in files
                .iter()
                .skip((self.page - 1).saturating_mul(2 * LISTED))
                .take(2 * LISTED)
            {
                let (folder, file) = path.rsplit_once('/').unwrap_or((".", path));
                if last == Some(folder) {
                    let _ = write!(text, ", {file}");
                } else {
                    if last.is_some() {
                        text.push('\n');
                    }
                    let _ = write!(text, "{folder}/ {file}");
                    last = Some(folder);
                }
            }
            if last.is_some() {
                text.push('\n');
            }
            if self.page < pages {
                let _ = writeln!(text, "Continue with --page {} of {pages}.", self.page + 1);
            }
        }
        let left = exclusions(&scope);
        if !left.is_empty() {
            let _ = writeln!(text, "Not readable: {left}.");
        }
        let data = json!({"request":{"files":wanted,"page":self.page},"pages":pages,"readable":files,
            "excluded":scope.excluded,"notReadable":scope.large});
        Ok(Reply { data, text })
    }
}

/// Open the fullest directory until the overview has about the wanted number of rows.
pub(crate) fn expand(files: &[&str], root: &str, rows: usize) -> Vec<(String, String)> {
    let prefix = if root.is_empty() {
        String::new()
    } else {
        format!("{root}/")
    };
    let children = |folder: &str| -> BTreeMap<String, Vec<&str>> {
        let mut out: BTreeMap<String, Vec<&str>> = BTreeMap::new();
        for path in files.iter().filter(|path| path.starts_with(folder)) {
            let rest = &path[folder.len()..];
            let name = rest
                .split_once('/')
                .map_or(folder.into(), |(name, _)| format!("{folder}{name}/"));
            out.entry(name).or_default().push(path);
        }
        out
    };
    let mut open: BTreeMap<String, Vec<&str>> = children(&prefix);
    let mut settled = BTreeSet::from([prefix]);
    while open.len() < rows {
        let Some(largest) = open
            .iter()
            .filter(|(name, paths)| !settled.contains(*name) && paths.len() > 8)
            .max_by_key(|(name, paths)| (paths.len(), std::cmp::Reverse((*name).clone())))
            .map(|(name, _)| name.clone())
        else {
            break;
        };
        let inner = children(&largest);
        if open.len() + inner.len() > rows + 8 {
            settled.insert(largest);
            continue;
        }
        open.remove(&largest);
        settled.insert(largest);
        open.extend(inner);
    }
    open.into_iter()
        .map(|(folder, paths)| {
            let mut counts: BTreeMap<Kind, usize> = BTreeMap::new();
            for path in &paths {
                *counts.entry(kind_of(path)).or_default() += 1;
            }
            let counts: Vec<_> = counts
                .iter()
                .map(|(kind, count)| {
                    let name = match kind {
                        Kind::Code => "code",
                        Kind::Test => "test",
                        Kind::Config => "config",
                        Kind::Docs => "docs",
                    };
                    format!("{count} {name}")
                })
                .collect();
            let loose =
                settled.contains(&folder) && paths.iter().all(|p| !p[folder.len()..].contains('/'));
            let label = if folder.is_empty() {
                "./".into()
            } else {
                folder.clone()
            };
            let names = if loose && paths.len() <= 8 {
                let names: Vec<_> = paths.iter().map(|path| &path[folder.len()..]).collect();
                format!(" · {}", names.join(", "))
            } else {
                String::new()
            };
            (label, format!(" {}{names}", counts.join(", ")))
        })
        .collect()
}

fn coverage(
    scope: &Scope,
    searched: usize,
    withheld: usize,
    unreadable: usize,
    hidden: usize,
    unread: &[&Entry],
) -> String {
    let mut out = if scope.eligible.is_empty() {
        "Nothing was searched: no eligible file is in this scope, so absence stays unknown. Check the path with --files.".into()
    } else {
        format!(
            "Searched {searched} of {} eligible files.",
            scope.eligible.len()
        )
    };
    let mut gaps = Vec::new();
    if hidden > 0 {
        gaps.push(format!("{hidden} hidden lines"));
    }
    if withheld > 0 {
        gaps.push(format!("{withheld} files withheld for key material"));
    }
    if unreadable > 0 {
        gaps.push(format!("{unreadable} unreadable files"));
    }
    if !unread.is_empty() {
        let paths: Vec<_> = unread.iter().map(|entry| entry.path.as_str()).collect();
        gaps.push(format!(
            "{} files past the {} MiB local limit, reachable with --in ({})",
            unread.len(),
            SCAN / LIMIT,
            brief(&paths, 3)
        ));
    }
    let left = exclusions(scope);
    if !left.is_empty() {
        gaps.push(format!("excluded files: {left}"));
    }
    if !gaps.is_empty() {
        let _ = write!(out, " Not searched, so unknown: {}.", gaps.join("; "));
    }
    out
}

fn script(path: &str) -> bool {
    path.rsplit_once('.').is_some_and(|(_, ext)| {
        matches!(
            ext,
            "ts" | "tsx" | "mts" | "cts" | "js" | "jsx" | "mjs" | "cjs"
        )
    })
}

/// The name other files use for a module. An index file takes its directory's name.
fn stem(path: &str) -> &str {
    let (folder, name) = path.rsplit_once('/').unwrap_or(("", path));
    let stem = name.split('.').next().unwrap_or(name);
    if matches!(stem, "mod" | "lib" | "main" | "index" | "__init__") {
        let folder = folder.strip_suffix("/src").unwrap_or(folder);
        folder.rsplit('/').next().unwrap_or(folder)
    } else {
        stem
    }
}

fn related(at: &Access, tree: &[Entry], path: &str) -> Result<Reply> {
    let scope = source::scope(tree, |_| true);
    let paths: BTreeSet<&str> = scope.eligible.iter().map(|e| e.path.as_str()).collect();
    let name = stem(path);
    let mention = (name.len() >= 3)
        .then(|| {
            let bare = regex::escape(name);
            let snake = regex::escape(&name.replace('-', "_"));
            RegexBuilder::new(&format!(r"\b(?:{bare}|{snake})\b"))
                .size_limit(LIMIT)
                .build()
        })
        .transpose()?;
    let mut code: Vec<_> = scope
        .eligible
        .iter()
        .copied()
        .filter(|entry| kind_of(&entry.path) <= Kind::Test)
        .collect();
    code.sort_by_key(|entry| (kind_of(&entry.path), entry.size));
    let mut bytes = 0;
    let total = code.len();
    code.retain(|entry| {
        bytes += entry.size;
        bytes <= SCAN
    });
    let skipped = total - code.len();
    let (mut imports, mut importers, mut mentions) = (Vec::new(), Vec::new(), Vec::new());
    let folder = path.rsplit_once('/').map_or("", |(folder, _)| folder);
    at.repo.bodies(&code, |entry, body| {
        let Some(body) = body else { return Ok(()) };
        let Some(lines) = source::visible(&entry.path, &body) else {
            return Ok(());
        };
        let own = entry.path == path;
        let near = entry.path.starts_with(folder);
        if script(&entry.path) && script(path) && (own || near || body.contains(name)) {
            for (specifier, line) in static_imports(&body, &entry.path) {
                let target = import_candidates(&entry.path, specifier).and_then(|options| {
                    let mut options = options
                        .iter()
                        .filter_map(|path| paths.get(path.as_str()).copied());
                    let first = options.next()?;
                    options.next().is_none().then_some(first)
                });
                let Some(target) = target else { continue };
                if lines.get(line - 1).copied().flatten().is_none() {
                    continue;
                }
                if own {
                    imports.push(json!({"path":target,"line":line}));
                } else if target == path {
                    importers.push(json!({"path":entry.path,"line":line}));
                }
            }
        }
        if !own
            && let Some(mention) = &mention
            && let Some(line) = lines
                .iter()
                .position(|line| line.is_some_and(|line| mention.is_match(line)))
        {
            mentions.push(json!({"path":entry.path,"line":line+1}));
        }
        Ok(())
    })?;
    mentions.retain(|item| !importers.iter().any(|other| other["path"] == item["path"]));
    mentions.sort_by_key(|item| {
        let other = item["path"].as_str().unwrap_or_default().to_owned();
        let shared = other
            .split('/')
            .zip(path.split('/'))
            .take_while(|(a, b)| a == b)
            .count();
        (kind_of(&other), std::cmp::Reverse(shared), other)
    });
    let twins: Vec<_> = paths
        .iter()
        .copied()
        .filter(|other| *other != path && stem(other) == name)
        .collect();
    let tests: Vec<_> = paths
        .iter()
        .copied()
        .filter(|other| *other != path && kind_of(other) == Kind::Test && other.contains(name))
        .collect();
    let places = |items: &[Value]| -> String {
        let named: Vec<_> = items
            .iter()
            .take(20)
            .map(|item| {
                format!(
                    "{}:{}",
                    item["path"].as_str().unwrap_or_default(),
                    item["line"]
                )
            })
            .collect();
        let mut out = named.join(", ");
        if items.len() > 20 {
            let _ = write!(out, " and {} more", items.len() - 20);
        }
        if out.is_empty() {
            "none found".into()
        } else {
            out
        }
    };
    let mut text = format!("Related to {path}\n");
    if script(path) {
        let _ = writeln!(text, "Observed, parsed relative imports at import line:");
        let _ = writeln!(text, "- imports: {}", places(&imports));
        let _ = writeln!(text, "- imported by: {}", places(&importers));
    } else {
        text.push_str(
            "Observed: none. ManyEyes parses imports for JavaScript and TypeScript only.\n",
        );
    }
    let _ = writeln!(
        text,
        "Inferred from the name {name:?}, at the first mention. Verify before relying on it:"
    );
    let _ = writeln!(text, "- mentioned in: {}", places(&mentions));
    if !twins.is_empty() {
        let _ = writeln!(text, "- same name: {}", brief(&twins, 10));
    }
    if !tests.is_empty() {
        let _ = writeln!(text, "- possible tests: {}", brief(&tests, 10));
    }
    text.push_str("Aliases, dynamic imports and hidden lines are not covered, so a missing entry does not prove a file is unused.\n");
    if skipped > 0 {
        let _ = writeln!(
            text,
            "INCOMPLETE: {skipped} code files exceed the local limit."
        );
    }
    let data = json!({"request":{"related":path},"observed":{"imports":imports,"importedBy":importers},
        "inferred":{"name":name,"mentionedIn":mentions,"sameName":twins,"possibleTests":tests},"filesNotRead":skipped});
    Ok(Reply { data, text })
}

/// Name what this audit already read, so a later specialist can reuse it for free.
pub fn retrieved(output: &Path) -> Result<Option<String>> {
    let mut saved = Vec::new();
    for entry in std::fs::read_dir(output)?.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(id) = name.strip_prefix("source-").and_then(|id| id.get(..12)) else {
            continue;
        };
        if entry.path().is_symlink() {
            bail!("Source evidence must be a regular file.");
        }
        let data = crate::readiness::read_json(&entry.path(), 4 * LIMIT)?;
        let asked = &data["request"];
        let mut text = if let Some(query) = asked["search"].as_str() {
            let within: Vec<_> = asked["in"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .collect();
            let mut text = format!("search {query:?}");
            if !within.is_empty() {
                let _ = write!(text, " in {}", within.join(", "));
            }
            let _ = write!(text, " · {} matches", data["totalMatches"]);
            if data["pages"].as_u64() > Some(1) {
                let _ = write!(text, ", page {} of {}", asked["page"], data["pages"]);
            }
            if data["complete"] != true {
                text.push_str(", INCOMPLETE");
            }
            text
        } else {
            let path = shown(asked["excerpt"].as_str().unwrap_or_default());
            if data["status"] == "observed" {
                format!("{path} from line {}", asked["line"])
            } else {
                format!("{path} · nothing readable")
            }
        };
        let _ = write!(text, " · source {id}");
        saved.push((entry.metadata()?.modified()?, text));
    }
    saved.sort();
    if saved.is_empty() {
        return Ok(None);
    }
    let saved: Vec<_> = saved.into_iter().map(|(_, text)| text).collect();
    Ok(Some(format!(
        "Already retrieved in this audit. Reuse these before asking again:\n- {}",
        saved.join("\n- ")
    )))
}

pub fn requests(output: &Path) -> Result<usize> {
    Ok(std::fs::read_dir(output)?
        .flatten()
        .filter(|entry| entry.file_name().to_string_lossy().starts_with("source-"))
        .count())
}

/// Replace a source block reference with the committed line it showed. The normal citation
/// checks still run on the result, so a changed or invented block cannot support a finding.
pub fn resolve_citations(output: &Path, claims: &mut [Value]) -> Result<()> {
    for claim in claims {
        for key in ["evidence", "counterevidence"] {
            let items = claim.get_mut(key).and_then(Value::as_array_mut);
            for item in items.into_iter().flatten() {
                let Some(item) = item.as_object_mut() else {
                    continue;
                };
                let Some(block) = item.remove("source") else {
                    continue;
                };
                if item.get("quote").is_some_and(|quote| !quote.is_null()) {
                    continue;
                }
                let place = format!(
                    "{}:{}",
                    item.get("path").and_then(Value::as_str).unwrap_or("?"),
                    item.get("line").unwrap_or(&Value::Null)
                );
                let block = block
                    .as_str()
                    .filter(|id| id.len() == 12 && id.bytes().all(|b| b.is_ascii_hexdigit()))
                    .with_context(|| {
                        format!(
                            "Source for {place} must be the 12 characters printed after Source."
                        )
                    })?;
                let file = std::fs::read_dir(output)?
                    .flatten()
                    .find(|entry| {
                        entry
                            .file_name()
                            .to_string_lossy()
                            .starts_with(&format!("source-{block}"))
                    })
                    .with_context(|| format!("No source {block} in this audit. Read {place} first or supply its quote."))?
                    .path();
                if file.is_symlink() {
                    bail!("Source evidence must be a regular file.");
                }
                let saved = crate::readiness::read_json(&file, 4 * LIMIT)?;
                let quote = saved["evidence"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .find(|row| {
                        Some(&row["path"]) == item.get("path")
                            && Some(&row["line"]) == item.get("line")
                            && row["clippedFrom"].is_null()
                    })
                    .map(|row| row["untrustedText"].clone())
                    .with_context(|| {
                        format!(
                            "Source {block} does not show {place} in full. Cite a line it shows."
                        )
                    })?;
                item.insert("quote".into(), quote);
            }
        }
    }
    Ok(())
}
