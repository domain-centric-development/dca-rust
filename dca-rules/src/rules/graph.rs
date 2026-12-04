//! Rules over the crate graph: which crate may name which in its Cargo.toml.
//!
//! The compiler refuses every use of a crate that is not a dependency; these rules refuse the
//! dependency itself, so adding a line to Cargo.toml does not open a layer.

use crate::Violation;
use crate::model::{Crate, Layer, Workspace};

/// A violation that belongs to a crate: its manifest is the file, without a line.
pub(crate) fn at_crate(
    ws: &Workspace,
    rule: &'static str,
    c: &Crate,
    message: String,
) -> Violation {
    Violation {
        rule,
        location: crate_location(ws, c),
        message,
        file: Some(c.manifest_dir.join("Cargo.toml")),
        line: None,
    }
}

/// A violation that belongs to the workspace as a whole and to no file.
fn at_workspace(rule: &'static str, message: String) -> Violation {
    Violation {
        rule,
        location: "workspace".into(),
        message,
        file: None,
        line: None,
    }
}

pub(crate) fn crate_location(ws: &Workspace, c: &Crate) -> String {
    let manifest = c.manifest_dir.join("Cargo.toml");
    let rel = manifest.strip_prefix(&ws.root).unwrap_or(&manifest);
    format!("{} ({})", c.package, rel.display())
}

/// Every normal dependency of a crate in `from` on a workspace crate that `forbidden` refuses.
fn forbidden_deps(
    ws: &Workspace,
    rule: &'static str,
    from: impl Fn(&Crate) -> bool,
    forbidden: impl Fn(&Crate, &Crate) -> Option<String>,
) -> Vec<Violation> {
    let mut out = vec![];
    for c in ws.crates.iter().filter(|c| from(c)) {
        for dep in c.deps.iter().filter(|d| d.normal) {
            let Some(k) = ws.dep_crate(dep) else { continue };
            if let Some(msg) = forbidden(c, &ws.crates[k]) {
                out.push(at_crate(ws, rule, c, msg));
            }
        }
    }
    out
}

fn layer_is(c: &Crate, l: Layer) -> bool {
    c.layer == Some(l)
}

fn describe(c: &Crate) -> String {
    match (c.layer, &c.context) {
        (Some(l), Some(ctx)) => format!("`{}` ({} of {ctx})", c.package, l.name()),
        (Some(l), None) if c.shared_kernel => {
            format!("`{}` ({} of the shared kernel)", c.package, l.name())
        }
        (Some(l), None) => format!("`{}` ({})", c.package, l.name()),
        _ => format!("`{}`", c.package),
    }
}

pub(super) fn lay_002(ws: &Workspace) -> Vec<Violation> {
    forbidden_deps(
        ws,
        "DCA-LAY-002",
        |c| layer_is(c, Layer::Domain),
        |_, to| {
            matches!(to.layer, Some(Layer::Infrastructure | Layer::Bootstrap)).then(|| {
                format!(
                    "the domain depends on {}; the domain sees no infrastructure",
                    describe(to)
                )
            })
        },
    )
}

pub(super) fn lay_003(ws: &Workspace) -> Vec<Violation> {
    forbidden_deps(
        ws,
        "DCA-LAY-003",
        |c| layer_is(c, Layer::Application),
        |_, to| {
            matches!(to.layer, Some(Layer::Infrastructure | Layer::Bootstrap)).then(|| {
                format!(
                    "the application depends on {}; it uses output ports, which adapters implement",
                    describe(to)
                )
            })
        },
    )
}

pub(super) fn oni_001(ws: &Workspace) -> Vec<Violation> {
    forbidden_deps(
        ws,
        "DCA-ONI-001",
        |c| layer_is(c, Layer::Domain),
        |_, to| {
            layer_is(to, Layer::Application).then(|| {
                format!(
                    "the domain depends on {}; the domain is the innermost layer",
                    describe(to)
                )
            })
        },
    )
}

pub(super) fn oni_002(ws: &Workspace) -> Vec<Violation> {
    let mut out = vec![];
    for c in ws.crates.iter().filter(|c| layer_is(c, Layer::Domain)) {
        for dep in c.deps.iter().filter(|d| d.normal) {
            let allowed = dep.package == ws.config.building_blocks
                || ws.config.domain_allowed_crates.contains(&dep.package);
            // Another domain crate of the same context, or of the shared kernel.
            let domain_alongside = ws.dep_crate(dep).is_some_and(|k| {
                let to = &ws.crates[k];
                layer_is(to, Layer::Domain)
                    && (to.shared_kernel || (to.context.is_some() && to.context == c.context))
            });
            if !allowed && !domain_alongside {
                out.push(at_crate(
                    ws,
                    "DCA-ONI-002",
                    c,
                    format!(
                        "the domain depends on `{}`; allowed are the building blocks, the shared kernel's domain and [workspace.metadata.dca] domain-allowed-crates",
                        dep.package
                    ),
                ));
            }
        }
    }
    out
}

pub(super) fn hex_001(ws: &Workspace) -> Vec<Violation> {
    forbidden_deps(
        ws,
        "DCA-HEX-001",
        |c| layer_is(c, Layer::Domain),
        |_, to| {
            layer_is(to, Layer::Adapters).then(|| format!("the domain depends on {}", describe(to)))
        },
    )
}

pub(super) fn hex_002(ws: &Workspace) -> Vec<Violation> {
    forbidden_deps(
        ws,
        "DCA-HEX-002",
        |c| layer_is(c, Layer::Application),
        |_, to| {
            layer_is(to, Layer::Adapters).then(|| format!("the application depends on {}; adapters depend on the application, not the reverse", describe(to)))
        },
    )
}

pub(super) fn hex_005(ws: &Workspace) -> Vec<Violation> {
    forbidden_deps(
        ws,
        "DCA-HEX-005",
        |c| layer_is(c, Layer::Adapters),
        |from, to| {
            (layer_is(to, Layer::Infrastructure)
                && to.context.is_some()
                && to.context != from.context)
                .then(|| {
                    format!(
                        "the adapters depend on {}, another context's infrastructure",
                        describe(to)
                    )
                })
        },
    )
}

/// A crate of another context than `from`'s. The shared kernel has no context; DCA-STR-002 refuses
/// every dependency of it on a context.
fn other_context(from: &Crate, to: &Crate) -> bool {
    !from.shared_kernel && to.context.is_some() && to.context != from.context
}

pub(super) fn str_002(ws: &Workspace) -> Vec<Violation> {
    forbidden_deps(
        ws,
        "DCA-STR-002",
        |c| c.shared_kernel,
        |_, to| {
            to.context.is_some().then(|| {
                format!(
                    "the shared kernel depends on {}, a bounded context",
                    describe(to)
                )
            })
        },
    )
}

pub(super) fn str_003(ws: &Workspace) -> Vec<Violation> {
    forbidden_deps(
        ws,
        "DCA-STR-003",
        |c| layer_is(c, Layer::Application),
        |from, to| {
            other_context(from, to).then(|| format!("the application depends on {} of another context; reach it through an outgoing adapter", describe(to)))
        },
    )
}

pub(super) fn str_004(ws: &Workspace) -> Vec<Violation> {
    forbidden_deps(
        ws,
        "DCA-STR-004",
        |c| layer_is(c, Layer::Domain),
        |from, to| {
            other_context(from, to)
                .then(|| format!("the domain depends on {} of another context", describe(to)))
        },
    )
}

pub(super) fn str_006(ws: &Workspace) -> Vec<Violation> {
    forbidden_deps(
        ws,
        "DCA-STR-006",
        |c| layer_is(c, Layer::Adapters),
        |from, to| {
            (other_context(from, to) && !to.layer.is_some_and(Layer::is_published))
            .then(|| format!("the adapters depend on {}; another context is reached through its api and events crates only", describe(to)))
        },
    )
}

/// Whether any workspace crate holds production code: an item outside `#[cfg(test)]` in the module
/// tree of its library or binary target that is not a program entry point. A crate with test targets
/// only, or whose library root holds nothing but comments and test modules (a crate that runs the
/// architecture tests), holds none; nor does a binary crate whose only item is `fn main`.
fn holds_production_code(ws: &Workspace) -> bool {
    ws.modules
        .iter()
        .any(|m| !m.items.is_empty() && !is_entry_point(ws, m))
}

/// The root module of a binary target - a crate without a library target - whose only item outside
/// `#[cfg(test)]` is `fn main` and which declares no module: the program entry point a project
/// generator writes before any production code exists.
fn is_entry_point(ws: &Workspace, m: &crate::model::Module) -> bool {
    ws.crates[m.krate].binary
        && m.parent.is_none()
        && m.children.is_empty()
        && matches!(m.items.as_slice(), [syn::Item::Fn(f)] if f.sig.ident == "main")
}

/// DCA-STR-011: at least one crate declares a context, once the workspace holds production code.
pub(super) fn str_011(ws: &Workspace) -> Vec<Violation> {
    if ws.crates.iter().any(|c| c.context.is_some()) || !holds_production_code(ws) {
        vec![]
    } else {
        vec![at_workspace(
            "DCA-STR-011",
            "no crate declares a bounded context; set context in [package.metadata.dca]".into(),
        )]
    }
}

/// DCA-STR-012: at least one crate declares a layer, once the workspace holds production code.
pub(super) fn str_012(ws: &Workspace) -> Vec<Violation> {
    if ws.crates.iter().any(|c| c.layer.is_some()) || !holds_production_code(ws) {
        vec![]
    } else {
        vec![at_workspace(
            "DCA-STR-012",
            "no crate declares a layer; set layer in [package.metadata.dca]".into(),
        )]
    }
}

/// DCA-STR-001 (informational): each bounded context with its crates, and the shared kernel.
pub(super) fn str_001(ws: &Workspace) -> Vec<Violation> {
    let named = |c: &Crate| match c.layer {
        Some(l) => format!("{} ({})", c.package, l.name()),
        None => c.package.clone(),
    };
    let mut out: Vec<Violation> = ws
        .contexts()
        .into_iter()
        .map(|ctx| {
            let crates: Vec<String> = ws
                .crates
                .iter()
                .filter(|c| c.context.as_deref() == Some(ctx.as_str()))
                .map(named)
                .collect();
            at_workspace(
                "DCA-STR-001",
                format!("context `{ctx}`: {}", crates.join(", ")),
            )
        })
        .collect();
    let kernel: Vec<String> = ws
        .crates
        .iter()
        .filter(|c| c.shared_kernel)
        .map(named)
        .collect();
    if !kernel.is_empty() {
        out.push(at_workspace(
            "DCA-STR-001",
            format!("shared kernel: {}", kernel.join(", ")),
        ));
    }
    out
}
