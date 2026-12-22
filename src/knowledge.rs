use anyhow::{Context, Result, ensure};
use clap::Subcommand;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

pub const CATALOG: &str = include_str!("../knowledge/catalog.json");

#[derive(Subcommand)]
pub enum Command {
    List,
    Show { id: String },
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Catalog {
    schema_version: u32,
    entries: Vec<Entry>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Entry {
    id: String,
    version: u32,
    family: String,
    description: String,
    applicability: String,
    evidence_needs: Vec<String>,
    state: String,
    requires: Vec<String>,
    sources: Vec<Source>,
    guide: Option<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Source {
    url: String,
    license: String,
    r#use: String,
}

fn id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 80
        && value.split('.').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        })
}

impl Catalog {
    fn validate(&self) -> Result<BTreeMap<&str, &Entry>> {
        ensure!(self.schema_version == 1, "Unsupported knowledge schema.");
        ensure!(
            self.entries.len() <= 256,
            "Knowledge catalog exceeds 256 entries."
        );
        let mut index = BTreeMap::new();
        for entry in &self.entries {
            ensure!(
                id(&entry.id) && id(&entry.family) && entry.version > 0,
                "Invalid criterion identity."
            );
            ensure!(
                index.insert(entry.id.as_str(), entry).is_none(),
                "Duplicate criterion {}.",
                entry.id
            );
            match entry.state.as_str() {
                "planned" => ensure!(
                    entry.guide.is_none() && entry.requires.is_empty(),
                    "Planned criterion contains runnable content."
                ),
                "runnable" | "reference" => {
                    ensure!(
                        entry
                            .guide
                            .as_ref()
                            .is_some_and(|guide| !guide.trim().is_empty() && guide.len() <= 16384),
                        "Missing or oversized guide."
                    );
                    ensure!(
                        !entry.sources.is_empty()
                            && entry.sources.iter().all(|source| source
                                .url
                                .starts_with("https://")
                                && !source.url.chars().any(char::is_whitespace)
                                && !source.license.trim().is_empty()
                                && matches!(source.r#use.as_str(), "original" | "reference")),
                        "Missing or invalid source provenance."
                    );
                }
                _ => anyhow::bail!("Unknown criterion support state."),
            }
        }
        let mut visited = BTreeSet::new();
        for entry in &self.entries {
            visit(
                &entry.id,
                &index,
                &mut BTreeSet::new(),
                &mut visited,
                &mut Vec::new(),
            )?;
        }
        Ok(index)
    }
}

fn visit<'a>(
    key: &'a str,
    index: &BTreeMap<&str, &'a Entry>,
    stack: &mut BTreeSet<&'a str>,
    visited: &mut BTreeSet<&'a str>,
    entries: &mut Vec<&'a Entry>,
) -> Result<()> {
    if visited.contains(key) {
        return Ok(());
    }
    ensure!(stack.insert(key), "Knowledge reference cycle.");
    let entry = index.get(key).context("Missing knowledge reference.")?;
    for dep in &entry.requires {
        ensure!(id(dep), "Invalid knowledge reference.");
        let target = index
            .get(dep.as_str())
            .context("Missing knowledge reference.")?;
        ensure!(
            target.state == "reference",
            "Dependencies must refer to shared reference entries."
        );
        visit(dep, index, stack, visited, entries)?;
    }
    stack.remove(key);
    visited.insert(key);
    entries.push(entry);
    Ok(())
}

pub fn invoke(command: Command) -> Result<()> {
    let catalog: Catalog = serde_json::from_str(CATALOG)?;
    let index = catalog.validate()?;
    let output = match command {
        Command::List => {
            let entries = catalog.entries.iter().map(|entry| json!({
                "id":entry.id,"version":entry.version,"family":entry.family,"description":entry.description,
                "applicability":entry.applicability,"evidenceNeeds":entry.evidence_needs,"state":entry.state
            })).collect::<Vec<Value>>();
            json!({"schemaVersion":1,"entries":entries,"catalogBytes":serde_json::to_vec(&entries)?.len()})
        }
        Command::Show { id } => {
            let entry = index
                .get(id.as_str())
                .context("Unknown criterion. Use manyeyes knowledge list.")?;
            ensure!(
                entry.state != "planned",
                "Criterion planned. Use an existing audit focus."
            );
            let mut selected = Vec::new();
            visit(
                &id,
                &index,
                &mut BTreeSet::new(),
                &mut BTreeSet::new(),
                &mut selected,
            )?;
            let bytes: usize = selected
                .iter()
                .filter_map(|entry| entry.guide.as_ref())
                .map(String::len)
                .sum();
            json!({"schemaVersion":1,"selected":id,"guideBytes":bytes,"entries":selected})
        }
    };
    println!("{}", serde_json::to_string_pretty(&output)?);
    Ok(())
}

pub fn select(family: &str) -> Result<(Value, Vec<String>)> {
    let catalog: Catalog = serde_json::from_str(CATALOG)?;
    select_from(&catalog, family)
}

pub fn available(family: &str) -> Result<bool> {
    let catalog: Catalog = serde_json::from_str(CATALOG)?;
    catalog.validate()?;
    Ok(catalog
        .entries
        .iter()
        .any(|entry| entry.family == family && entry.state == "runnable"))
}

fn select_from(catalog: &Catalog, family: &str) -> Result<(Value, Vec<String>)> {
    let index = catalog.validate()?;
    let mut entries = Vec::new();
    let mut visited = BTreeSet::new();
    for entry in &catalog.entries {
        if entry.family == family && entry.state == "runnable" {
            visit(
                &entry.id,
                &index,
                &mut BTreeSet::new(),
                &mut visited,
                &mut entries,
            )?;
        }
    }
    ensure!(
        !entries.is_empty(),
        "Trusted guide unavailable for {family}. Use knowledge list for supported criteria."
    );
    let guides: Vec<_> = entries
        .iter()
        .filter_map(|entry| entry.guide.clone())
        .collect();
    let metadata: Vec<_> = entries.iter().map(|entry| json!({
        "id":entry.id,"version":entry.version,"bytes":entry.guide.as_ref().map_or(0, String::len),
        "reason":if entry.state=="runnable" {"Requested audit focus"} else {"Required shared reference"}
    })).collect();
    Ok((
        json!({"schemaVersion":1,"family":family,"criteria":metadata,
        "guideBytes":guides.iter().map(String::len).sum::<usize>(),
        "catalogBytes":0,"catalogDigest":crate::repo::hash(CATALOG.as_bytes())}),
        guides,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn focused_payload_omits_unrelated_large_guide_and_fails_when_unavailable() {
        let mut catalog: Catalog = serde_json::from_str(CATALOG).unwrap();
        let (original, content) = select_from(&catalog, "delivery").unwrap();
        let sources = serde_json::to_value(&catalog.entries[1].sources).unwrap();
        let unrelated = catalog
            .entries
            .iter_mut()
            .find(|entry| entry.family == "architecture")
            .unwrap();
        unrelated.guide = Some("Z".repeat(16000));
        unrelated.state = "runnable".into();
        unrelated.sources = serde_json::from_value(sources).unwrap();
        let (selected, payload) = select_from(&catalog, "delivery").unwrap();
        assert_eq!(selected, original);
        assert_eq!(payload, content);
        catalog.entries.retain(|entry| entry.family != "testing");
        assert!(select_from(&catalog, "testing").is_err());
    }

    #[test]
    fn catalog_rejects_invalid_metadata_and_dependencies() {
        let valid: Value = serde_json::from_str(CATALOG).unwrap();
        let mut duplicate = valid.clone();
        duplicate["entries"][1]["id"] = valid["entries"][0]["id"].clone();
        let mut schema = valid.clone();
        schema["schemaVersion"] = json!(2);
        let mut missing = valid.clone();
        missing["entries"][1]["requires"] = json!(["shared.absent"]);
        let mut escape = valid.clone();
        escape["entries"][1]["requires"] = json!(["../outside"]);
        let mut cycle = valid.clone();
        cycle["entries"][0]["requires"] = json!(["shared.evidence"]);
        let mut license = valid.clone();
        license["entries"][1]["sources"][0]["license"] = json!("");
        let mut no_source = valid;
        no_source["entries"][1]["sources"] = json!([]);
        for invalid in [
            duplicate, schema, missing, escape, cycle, license, no_source,
        ] {
            let catalog: Catalog = serde_json::from_value(invalid).unwrap();
            assert!(catalog.validate().is_err());
        }
    }
}
