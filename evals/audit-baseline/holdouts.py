"""Draw one holdout per stack without anyone choosing. See release-protocol.md.

Usage: holdouts.py <freeze-commit> <output-directory>
"""
import datetime
import hashlib
import json
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
LICENSES = {"mit", "apache-2.0", "bsd-2-clause", "bsd-3-clause", "isc", "0bsd", "unlicense"}
TRIED = {"ky", "zod", "ofetch", "anyhow", "ripgrep", "fd"}
STACKS = {
    "typescript": ("package.json", r"\.(ts|tsx|mts|cts|js|jsx|mjs|cjs)$"),
    "rust": ("Cargo.toml", r"\.rs$"),
}


def api(path):
    return json.loads(subprocess.check_output(["gh", "api", path], text=True, timeout=60))


def named(repo):
    """Is the project already mentioned in this checkout?"""
    return subprocess.run(["git", "-C", str(ROOT), "grep", "-qiF", repo["full_name"]]).returncode == 0


def reject(repo, manifest, source):
    if repo["owner"]["login"] == "saigauthamr" or repo["name"].lower() in TRIED or named(repo):
        return "excluded by name"
    if ((repo["license"] or {}).get("key")) not in LICENSES:
        return "license"
    if repo["fork"] or repo["archived"]:
        return "fork or archived"
    commit = api(f"repos/{repo['full_name']}/commits/{repo['default_branch']}")
    when = datetime.datetime.fromisoformat(commit["commit"]["committer"]["date"].replace("Z", "+00:00"))
    if datetime.datetime.now(datetime.timezone.utc) - when > datetime.timedelta(days=365):
        return "no commit in twelve months"
    tree = api(f"repos/{repo['full_name']}/git/trees/{commit['sha']}?recursive=1")
    paths = [item["path"] for item in tree["tree"] if item["type"] == "blob"]
    if tree["truncated"] or manifest not in paths:
        return "no root manifest"
    if manifest == "package.json" and not any(re.search(r"(^|/)tsconfig[^/]*\.json$", path) for path in paths):
        return "no tsconfig"
    count = sum(bool(re.search(source, path)) for path in paths)
    if not 30 <= count <= 300:
        return f"{count} source files"
    if not any(re.search(source, path) and re.search(r"(^|[/._-])(tests?|specs?|__tests__)([/._-]|$)", path) for path in paths):
        return "no test files"
    if not any(re.match(r"\.github/workflows/[^/]+\.ya?ml$", path) for path in paths):
        return "no workflow"
    repo["pinned"], repo["sources"] = commit["sha"], count
    return None


def draw(seed, stack):
    manifest, source = STACKS[stack]
    query = f"search/repositories?q=language:{stack}+stars:500..3000+archived:false+fork:false&sort=stars&order=desc&per_page=60"
    found = api(query)["items"]
    found.sort(key=lambda repo: hashlib.sha256(f"{seed}{repo['full_name']}".encode()).hexdigest())
    rejected = []
    for repo in found:
        reason = reject(repo, manifest, source)
        if reason is None:
            return {"stack": stack, "query": query, "candidates": [item["full_name"] for item in found],
                    "rejected": rejected, "selected": repo["full_name"], "commit": repo["pinned"],
                    "sourceFiles": repo["sources"], "license": repo["license"]["key"]}
        rejected.append({"repository": repo["full_name"], "reason": reason})
    raise SystemExit(f"No {stack} candidate met the criteria.")


def main():
    seed, output = sys.argv[1], Path(sys.argv[2])
    if not re.fullmatch(r"[0-9a-f]{40}", seed):
        raise SystemExit("Give the full freeze commit.")
    output.mkdir(parents=True)
    with ThreadPoolExecutor() as pool:
        picks = list(pool.map(lambda stack: draw(seed, stack), STACKS))
    for pick in picks:
        target = output / pick["stack"]
        subprocess.run(["git", "init", "-q", str(target)], check=True)
        subprocess.run(["git", "-C", str(target), "fetch", "-q", "--depth", "1",
                        f"https://github.com/{pick['selected']}", pick["commit"]], check=True)
        subprocess.run(["git", "-C", str(target), "checkout", "-q", "--detach", "FETCH_HEAD"], check=True)
    (output / "selection.json").write_text(json.dumps({"seed": seed, "picks": picks}, indent=1) + "\n")


if __name__ == "__main__":
    main()
