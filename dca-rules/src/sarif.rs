//! The run as SARIF 2.1.0: every rule of the catalogue with its state in this run, one result per
//! violation. The shape is the one every DCA rule suite writes.

use std::path::{Component, Path, PathBuf};

use serde_json::{Value, json};

use crate::{CatalogueEntry, Outcome, Violation, Workspace, catalogue, model, once, rules, run};

/// A rule's state in one run, `properties.state` in SARIF.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleState {
    /// The rule was evaluated.
    Enabled,
    /// `[workspace.metadata.dca] disabled` left it out.
    Disabled,
    /// Experimental and not switched on in `[workspace.metadata.dca] experimental`.
    ExperimentalOff,
    /// `status: n/a` in the catalogue, or a rule the Rust suite does not implement.
    NotApplicable,
}

impl RuleState {
    /// The value of `properties.state`.
    pub fn as_str(self) -> &'static str {
        match self {
            RuleState::Enabled => "enabled",
            RuleState::Disabled => "disabled",
            RuleState::ExperimentalOff => "experimental-off",
            RuleState::NotApplicable => "not-applicable",
        }
    }
}

/// One catalogue rule in one run.
#[derive(Debug)]
pub struct RuleRun {
    /// The rule's catalogue entry.
    pub entry: &'static CatalogueEntry,
    /// Its state in this run.
    pub state: RuleState,
    /// What it found; empty unless the rule ran.
    pub violations: Vec<Violation>,
}

/// Runs every rule of the catalogue over a loaded workspace, in catalogue order.
pub fn run_all(ws: &Workspace) -> Vec<RuleRun> {
    run_all_by(|id| run(ws, id))
}

/// Every rule of the catalogue, each implemented one run through `run`.
fn run_all_by(run: impl Fn(&str) -> Outcome) -> Vec<RuleRun> {
    catalogue()
        .iter()
        .map(|entry| {
            if entry.status == "n/a" || rules::find(&entry.id).is_none() {
                return RuleRun {
                    entry,
                    state: RuleState::NotApplicable,
                    violations: vec![],
                };
            }
            let (state, violations) = match run(&entry.id) {
                Outcome::Ran { violations, .. } => (RuleState::Enabled, violations),
                Outcome::NotSwitchedOn => (RuleState::ExperimentalOff, vec![]),
                Outcome::Disabled => (RuleState::Disabled, vec![]),
            };
            RuleRun {
                entry,
                state,
                violations,
            }
        })
        .collect()
}

fn library() -> (String, String) {
    let v: Value =
        serde_json::from_str(include_str!("../rules.json")).expect("rules.json is valid JSON");
    (
        v["library"].as_str().unwrap_or_default().to_string(),
        v["version"].as_str().unwrap_or_default().to_string(),
    )
}

/// The SARIF 2.1.0 document of a run; paths are relative to `root`. `completed` is false when the
/// suite could not run to the end.
pub fn sarif_document(runs: &[RuleRun], root: &Path, completed: bool) -> Value {
    let (name, version) = library();
    let mut descriptors = vec![];
    let mut overrides = vec![];
    let mut results = vec![];
    for (index, r) in runs.iter().enumerate() {
        let e = r.entry;
        let informational = e.status == "informational";
        let level = if informational { "note" } else { "error" };
        let default_enabled = e.status != "n/a"
            && e.maturity != "experimental"
            && r.state != RuleState::NotApplicable;
        let mut descriptor = json!({
            "id": e.id,
            "shortDescription": { "text": e.title },
            "fullDescription": { "text": e.rationale },
            "defaultConfiguration": { "enabled": default_enabled, "level": level },
            "properties": {
                "set": e.set,
                "maturity": e.maturity,
                "status": e.status,
                "state": r.state.as_str(),
            },
        });
        if e.status == "n/a" {
            // rules.json gives a rule without a Rust meaning no maturity.
            descriptor["properties"]
                .as_object_mut()
                .expect("properties is an object")
                .remove("maturity");
        }
        descriptors.push(descriptor);
        let enabled = r.state == RuleState::Enabled;
        if enabled != default_enabled {
            overrides.push(json!({
                "descriptor": { "id": e.id, "index": index },
                "configuration": { "enabled": enabled, "level": level },
            }));
        }
        for v in &r.violations {
            let mut result = json!({
                "ruleId": e.id,
                "ruleIndex": index,
                "level": level,
                "message": { "text": format!("{}: {}", v.location, v.message) },
            });
            if let Some(file) = &v.file {
                let mut artifact = match relative(file, root) {
                    Some(rel) => json!({ "uri": rel, "uriBaseId": "PROJECTROOT" }),
                    None => json!({ "uri": file_uri(file, false) }),
                };
                let mut physical = json!({ "artifactLocation": artifact.take() });
                if let Some(line) = v.line {
                    physical["region"] = json!({ "startLine": line });
                }
                result["locations"] = json!([{ "physicalLocation": physical }]);
            }
            results.push(result);
        }
    }
    json!({
        "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
        "version": "2.1.0",
        "runs": [{
            "tool": { "driver": { "name": name, "version": version, "rules": descriptors } },
            "originalUriBaseIds": { "PROJECTROOT": { "uri": file_uri(root, true) } },
            "invocations": [{
                "executionSuccessful": completed,
                "ruleConfigurationOverrides": overrides,
            }],
            "results": results,
        }],
    })
}

/// Loads the workspace around `dir`, runs every rule of the catalogue and writes the run as SARIF.
/// Returns the file written, or `None` where writing is switched off.
///
/// The file goes to `target/dca/rules.sarif` in the workspace (Cargo's target directory, so
/// `CARGO_TARGET_DIR` is respected), or to `sarif-path` in `[workspace.metadata.dca]`; `sarif =
/// false` writes nothing. Paths in it are relative to the project root: `sarif-root`, else the
/// nearest directory at or above the workspace that holds `.git`, else the workspace directory.
/// The environment beats the configuration: `DCA_SARIF` (a path, or `off`) and `DCA_SARIF_ROOT`.
/// Violations do not fail it; it panics only when the workspace cannot be read or the file cannot
/// be written.
pub fn write_sarif(dir: &str) -> Option<PathBuf> {
    let (path, doc, problems) = once::ask(dir, |read| {
        let path = sarif_path(&read.ws)?;
        let root = project_root(&read.ws);
        let completed = read.ws.problems.is_empty();
        let runs = if completed {
            run_all_by(|id| read.run(id))
        } else {
            vec![]
        };
        let doc = sarif_document(&runs, &root, completed);
        Some((path, doc, read.ws.problems.clone()))
    })
    .unwrap_or_else(|e| panic!("[SARIF] cannot load the workspace: {e}"))?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .unwrap_or_else(|e| panic!("[SARIF] cannot create {}: {e}", parent.display()));
    }
    let text = serde_json::to_string_pretty(&doc).expect("SARIF serialises");
    std::fs::write(&path, text + "\n")
        .unwrap_or_else(|e| panic!("[SARIF] cannot write {}: {e}", path.display()));
    if !problems.is_empty() {
        panic!(
            "[SARIF] files the suite could not read:\n{}",
            problems.join("\n")
        );
    }
    println!("[SARIF] {}", path.display());
    Some(path)
}

fn env(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.is_empty())
}

/// Where the SARIF file of a workspace goes, or `None` where writing is switched off.
pub(crate) fn sarif_path(ws: &Workspace) -> Option<PathBuf> {
    resolve_path(env("DCA_SARIF"), &ws.config, &ws.root, &ws.target_dir)
}

fn resolve_path(
    env: Option<String>,
    config: &model::Config,
    start: &Path,
    target_dir: &Path,
) -> Option<PathBuf> {
    match env {
        Some(v) if v.eq_ignore_ascii_case("off") => None,
        Some(v) => Some(start.join(v)),
        None if !config.sarif => None,
        None => Some(match &config.sarif_path {
            Some(p) => start.join(p),
            None => target_dir.join("dca").join("rules.sarif"),
        }),
    }
}

/// The project root SARIF paths are relative to.
pub(crate) fn project_root(ws: &Workspace) -> PathBuf {
    if let Some(r) = env("DCA_SARIF_ROOT").or_else(|| ws.config.sarif_root.clone()) {
        return ws.root.join(r);
    }
    ws.root
        .ancestors()
        .find(|d| d.join(".git").exists())
        .unwrap_or(&ws.root)
        .to_path_buf()
}

/// `file` relative to `root`, written with `/` and percent-encoded; `None` when it lies outside.
fn relative(file: &Path, root: &Path) -> Option<String> {
    let rel = normal(file).strip_prefix(normal(root)).ok()?.to_path_buf();
    let parts: Vec<String> = rel
        .components()
        .map(|c| encode(&c.as_os_str().to_string_lossy()))
        .collect();
    Some(parts.join("/"))
}

/// An absolute `file:` URI; a directory's ends with `/`.
fn file_uri(path: &Path, dir: bool) -> String {
    let p = normal(path);
    let mut segments = vec![];
    for c in p.components() {
        match c {
            Component::Prefix(x) => {
                segments.push(x.as_os_str().to_string_lossy().replace('\\', ""))
            }
            Component::RootDir => {}
            other => segments.push(encode(&other.as_os_str().to_string_lossy())),
        }
    }
    let mut uri = format!("file:///{}", segments.join("/"));
    if dir && !uri.ends_with('/') {
        uri.push('/');
    }
    uri
}

/// Removes `.` and resolves `..` without touching the file system.
fn normal(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

/// Percent-encodes a path segment: everything but unreserved characters.
fn encode(segment: &str) -> String {
    let mut out = String::new();
    for b in segment.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}
