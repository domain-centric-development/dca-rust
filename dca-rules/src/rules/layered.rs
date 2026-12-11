//! Layered rules on the source: where transactions are run and wired, and what a crate of the
//! two-crate form holds.

use std::collections::BTreeSet;

use super::at_line;
use crate::Violation;
use crate::model::{Layer, Workspace};

/// DCA-LAY-004: TransactionBoundary is named in the application, the outgoing adapters and the
/// composition root only; a configured transaction type in the application and the outgoing
/// adapters only.
pub(super) fn lay_004(ws: &Workspace) -> Vec<Violation> {
    let mut out = vec![];
    for m in ws.project_modules() {
        let Some(layer) = ws.module_layer(m) else {
            continue;
        };
        let runs = layer == Layer::Application || ws.module_in_side(m, "outgoing");
        let wires = runs || matches!(layer, Layer::Infrastructure | Layer::Bootstrap);
        if runs {
            continue;
        }
        let mut seen = BTreeSet::new();
        for (t, line, text) in ws.module_targets(m) {
            let boundary = ws.building_block(&t).as_deref() == Some("TransactionBoundary");
            let transaction = ws.is_configured(&t, &ws.config.transaction_types);
            let refused = (boundary && !wires) || (transaction && !runs);
            if refused && seen.insert(text.clone()) {
                let what = if boundary {
                    "the transaction boundary"
                } else {
                    "a transaction type"
                };
                out.push(at_line(ws, "DCA-LAY-004", m, "", line, format!(
                    "names `{text}`, {what}, in {} - a transaction is run by the application through TransactionBoundary and opened by an outgoing adapter",
                    place(ws, m, layer)
                )));
            }
        }
    }
    out
}

fn place(ws: &Workspace, m: usize, layer: Layer) -> String {
    if ws.module_in_side(m, "incoming") {
        "an incoming adapter".into()
    } else {
        format!("the {} crate", layer.name())
    }
}

/// The modules a crate of the two-crate form holds by name.
const LAYER_MODULES: &[&str] = &[
    "domain",
    "application",
    "adapters",
    "api",
    "events",
    "infrastructure",
];

/// DCA-LAY-007 (informational): in a crate that carries a context but no layer, every top-level
/// module that is none of the layer modules.
pub(super) fn lay_007(ws: &Workspace) -> Vec<Violation> {
    let mut out = vec![];
    for c in ws
        .crates
        .iter()
        .filter(|c| c.context.is_some() && c.layer.is_none())
    {
        let Some(root) = c.root else { continue };
        for (name, child) in &ws.modules[root].children {
            if !LAYER_MODULES.contains(&name.as_str()) {
                out.push(at_line(
                    ws,
                    "DCA-LAY-007",
                    *child,
                    "",
                    ws.modules[*child].line,
                    format!(
                        "module `{name}` of `{}` sits in no layer - move it into one of {}",
                        c.package,
                        LAYER_MODULES.join(", ")
                    ),
                ));
            }
        }
    }
    out
}

/// DCA-LAY-008: an application crate depends on no configured persistence or transaction crate.
pub(super) fn lay_008(ws: &Workspace) -> Vec<Violation> {
    let configured: BTreeSet<String> = ws
        .config
        .persistence_crates
        .iter()
        .map(|c| c.replace('-', "_"))
        .collect();
    let mut out = vec![];
    for c in ws
        .crates
        .iter()
        .filter(|c| c.layer == Some(Layer::Application))
    {
        for dep in c.deps.iter().filter(|d| d.normal) {
            if configured.contains(&dep.package.replace('-', "_")) {
                out.push(super::graph::at_crate(
                    ws,
                    "DCA-LAY-008",
                    c,
                    format!(
                        "the application depends on `{}`, a persistence crate; it reaches storage through output ports",
                        dep.package
                    ),
                ));
            }
        }
    }
    out
}

/// DCA-ONI-004: the domain is synchronous outside its gateways and domain services - no async
/// function or block, no `.await`, no function that returns a `Future` elsewhere - and names no
/// configured async runtime crate anywhere.
pub(super) fn oni_004(ws: &Workspace) -> Vec<Violation> {
    #[derive(Default)]
    struct Async(Vec<(usize, String)>);
    /// Whether a type or a set of bounds names a future: `Future`, `BoxFuture`, `ScopedBoxFuture`.
    fn names_future(idents: &[String]) -> bool {
        idents
            .iter()
            .any(|i| matches!(i.as_str(), "Future" | "BoxFuture" | "ScopedBoxFuture"))
    }
    fn paths_in(f: impl FnOnce(&mut crate::model::PathCollector)) -> Vec<String> {
        let mut c = crate::model::PathCollector::default();
        f(&mut c);
        c.paths
            .iter()
            .filter_map(|p| p.segments.last().map(|s| s.ident.to_string()))
            .collect()
    }
    impl<'ast> syn::visit::Visit<'ast> for Async {
        fn visit_signature(&mut self, s: &'ast syn::Signature) {
            let line = s.ident.span().start().line;
            let future = matches!(&s.output, syn::ReturnType::Type(_, ty)
                if names_future(&super::type_idents(ty)));
            if s.asyncness.is_some() {
                self.0.push((line, format!("`{}` is async", s.ident)));
            } else if future {
                self.0
                    .push((line, format!("`{}` returns a Future", s.ident)));
            }
            let takes = s.inputs.iter().any(|a| match a {
                syn::FnArg::Typed(pt) => names_future(&super::type_idents(&pt.ty)),
                syn::FnArg::Receiver(_) => false,
            }) || names_future(&paths_in(|c| {
                syn::visit::Visit::visit_generics(c, &s.generics)
            }));
            if takes {
                self.0.push((line, format!("`{}` takes a Future", s.ident)));
            }
            syn::visit::visit_signature(self, s);
        }
        fn visit_field(&mut self, f: &'ast syn::Field) {
            if names_future(&super::type_idents(&f.ty)) {
                let name = f
                    .ident
                    .as_ref()
                    .map(ToString::to_string)
                    .unwrap_or_else(|| "a tuple field".to_string());
                self.0.push((
                    syn::spanned::Spanned::span(&f.ty).start().line,
                    format!("the field `{name}` holds a Future"),
                ));
            }
            syn::visit::visit_field(self, f);
        }
        fn visit_expr_await(&mut self, e: &'ast syn::ExprAwait) {
            self.0
                .push((e.await_token.span.start().line, "awaits".to_string()));
            syn::visit::visit_expr_await(self, e);
        }
        fn visit_expr_async(&mut self, e: &'ast syn::ExprAsync) {
            self.0.push((
                e.async_token.span.start().line,
                "builds an async block".to_string(),
            ));
            syn::visit::visit_expr_async(self, e);
        }
    }
    let runtimes: BTreeSet<String> = ws
        .config
        .async_runtime_crates
        .iter()
        .map(|c| c.replace('-', "_"))
        .collect();
    let mut out = vec![];
    for m in ws
        .project_modules()
        .filter(|m| ws.module_layer(*m) == Some(Layer::Domain))
    {
        let mut v = Async::default();
        for (idx, item) in ws.modules[m].items.iter().enumerate() {
            if super::may_be_async(ws, m, idx) {
                continue;
            }

            syn::visit::Visit::visit_item(&mut v, item);
        }
        let mut seen = BTreeSet::new();
        for (t, line, text) in ws.module_targets(m) {
            if let crate::Target::External { krate, .. } = &t
                && runtimes.contains(krate)
                && seen.insert(text.clone())
            {
                v.0.push((
                    line,
                    format!("names `{text}` of the async runtime `{krate}`"),
                ));
            }
        }
        for (line, what) in v.0 {
            out.push(at_line(
                ws,
                "DCA-ONI-004",
                m,
                "",
                line,
                format!("{what} - the domain is synchronous outside its gateways and domain services; async belongs to those, the ports and the adapters"),
            ));
        }
    }
    out
}

/// DCA-LAY-001 (informational): doctrine only - the layered architecture is followed. Nothing is
/// selected: the dependency direction is held by the crate graph and the hexagonal rules, and a
/// classic layered check would refuse the outgoing adapters that implement application ports.
pub(super) fn lay_001(_ws: &Workspace) -> Vec<Violation> {
    vec![]
}

/// Modules of the domain crates, the shared kernel's included.
fn domain_modules(ws: &Workspace) -> Vec<usize> {
    ws.project_modules()
        .filter(|m| ws.module_layer(*m) == Some(Layer::Domain))
        .collect()
}

/// What of std reaches outside the process: the file system, paths, the network, processes, the
/// environment, standard input and output, and the system clock.
fn reaches_outside(t: &crate::Target) -> bool {
    let crate::Target::External { krate, path } = t else {
        return false;
    };
    krate == "std"
        && match path.first().map(String::as_str) {
            Some("fs" | "path" | "net" | "process" | "env" | "io") => true,
            Some("time") => matches!(
                path.get(1).map(String::as_str),
                Some("SystemTime" | "Instant")
            ),
            _ => false,
        }
}

/// DCA-ONI-005: the domain names nothing of std that reaches outside the process, and writes
/// nothing to the standard output or error.
pub(super) fn oni_005(ws: &Workspace) -> Vec<Violation> {
    /// The macros of std that write to the standard output or error.
    #[derive(Default)]
    struct Prints(Vec<(usize, String)>);
    impl<'ast> syn::visit::Visit<'ast> for Prints {
        fn visit_macro(&mut self, mac: &'ast syn::Macro) {
            let segs: Vec<String> = mac
                .path
                .segments
                .iter()
                .map(|s| s.ident.to_string())
                .collect();
            let std_or_bare = segs.len() == 1 || (segs.len() == 2 && segs[0] == "std");
            if let Some(name) = segs.last()
                && std_or_bare
                && matches!(
                    name.as_str(),
                    "print" | "println" | "eprint" | "eprintln" | "dbg"
                )
            {
                self.0.push((
                    syn::spanned::Spanned::span(&mac.path).start().line,
                    format!("{name}!"),
                ));
            }
            syn::visit::visit_macro(self, mac);
        }
    }
    let mut out = vec![];
    for m in domain_modules(ws) {
        let mut seen = BTreeSet::new();
        for (t, line, text) in ws.module_targets(m) {
            if reaches_outside(&t) && seen.insert(text.clone()) {
                out.push(at_line(ws, "DCA-ONI-005", m, "", line, format!(
                    "names `{text}` ({}) - the domain reaches nothing outside the process; files, the network, processes, the environment and the clock reach it through a port or as a value",
                    ws.target_name(&t)
                )));
            }
        }
        let mut prints = Prints::default();
        for item in &ws.modules[m].items {
            syn::visit::Visit::visit_item(&mut prints, item);
        }
        for (line, name) in prints.0 {
            out.push(at_line(ws, "DCA-ONI-005", m, "", line, format!(
                "calls `{name}`, which writes to the standard output or error - the domain reaches nothing outside the process; what it has to say leaves it as a value or an event"
            )));
        }
    }
    out
}

/// The separators that split text into lines or tab fields.
fn line_or_tab(e: &syn::Expr) -> Option<String> {
    let syn::Expr::Lit(l) = e else {
        return None;
    };
    match &l.lit {
        syn::Lit::Char(c) if matches!(c.value(), '\n' | '\t') => Some(format!("{:?}", c.value())),
        syn::Lit::Str(s) if matches!(s.value().as_str(), "\n" | "\t" | "\r\n") => {
            Some(format!("{:?}", s.value()))
        }
        _ => None,
    }
}

/// DCA-ONI-006 (heuristic): the domain splits no text into lines or tab fields - no `.lines()`, no
/// `split` and its kin on a line break or a tab.
pub(super) fn oni_006(ws: &Workspace) -> Vec<Violation> {
    #[derive(Default)]
    struct Splits(Vec<(usize, String)>);
    impl<'ast> syn::visit::Visit<'ast> for Splits {
        fn visit_expr_method_call(&mut self, mc: &'ast syn::ExprMethodCall) {
            let name = mc.method.to_string();
            let line = mc.method.span().start().line;
            if name == "lines" && mc.args.is_empty() {
                self.0.push((line, "`.lines()`".to_string()));
            } else if matches!(
                name.as_str(),
                "split" | "splitn" | "rsplit" | "rsplitn" | "split_terminator" | "split_inclusive"
            ) && let Some(sep) = mc.args.last().and_then(line_or_tab)
            {
                let lead = if mc.args.len() > 1 { "..., " } else { "" };
                self.0.push((line, format!("`.{name}({lead}{sep})`")));
            }
            syn::visit::visit_expr_method_call(self, mc);
        }
        fn visit_macro(&mut self, mac: &'ast syn::Macro) {
            let (exprs, _) = crate::model::macro_args(mac);
            for e in &exprs {
                self.visit_expr(e);
            }
            syn::visit::visit_macro(self, mac);
        }
    }
    let mut out = vec![];
    for m in domain_modules(ws) {
        let mut v = Splits::default();
        for item in &ws.modules[m].items {
            syn::visit::Visit::visit_item(&mut v, item);
        }
        for (line, what) in v.0 {
            out.push(at_line(ws, "DCA-ONI-006", m, "", line, format!(
                "calls {what}, splitting text into lines or tab fields - reading a document is the adapter's work; the domain receives the model"
            )));
        }
    }
    out
}
