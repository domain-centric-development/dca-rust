//! Hexagonal rules: what the adapter sides may name, where ports and their implementations sit.

use quote::ToTokens;
use syn::spanned::Spanned;

use super::{at, at_line, in_layer, target_has_role};
use crate::Violation;
use crate::model::{DeclKind, Layer, Target, Workspace};

/// Modules on an adapter side, the event-consumer submodule left out when `skip_consumers`.
fn side_modules(ws: &Workspace, side: &str, skip_consumers: bool) -> Vec<usize> {
    ws.project_modules()
        .filter(|m| ws.module_in_side(*m, side))
        .filter(|m| {
            !(skip_consumers
                && ws.modules[*m].path.get(1) == Some(&ws.config.event_consumer_module))
        })
        .collect()
}

/// Every target a set of modules names that `bad` refuses, once per module and target.
fn named(
    ws: &Workspace,
    rule: &'static str,
    modules: Vec<usize>,
    bad: impl Fn(&Target) -> Option<String>,
) -> Vec<Violation> {
    let mut out = vec![];
    for m in modules {
        let mut seen = std::collections::BTreeSet::new();
        for (t, line, text) in ws.module_targets(m) {
            if let Some(msg) = bad(&t)
                && seen.insert(text.clone())
            {
                out.push(at_line(
                    ws,
                    rule,
                    m,
                    "",
                    line,
                    format!("names `{text}`: {msg}"),
                ));
            }
        }
    }
    out
}

fn is_type(ws: &Workspace, t: &Target) -> bool {
    matches!(t, Target::Decl(d) if matches!(ws.decls[*d].kind, DeclKind::Struct | DeclKind::Enum))
}

pub(super) fn hex_003(ws: &Workspace) -> Vec<Violation> {
    named(
        ws,
        "DCA-HEX-003",
        side_modules(ws, "incoming", false),
        |t| {
            target_has_role(ws, t, "Repository")
                .then(|| "an incoming adapter calls a use case, never a repository".into())
        },
    )
}

pub(super) fn hex_004(ws: &Workspace) -> Vec<Violation> {
    named(
        ws,
        "DCA-HEX-004",
        side_modules(ws, "incoming", false),
        |t| {
            let m = ws.target_module(t)?;
            matches!(
                ws.module_layer(m),
                Some(Layer::Infrastructure | Layer::Bootstrap)
            )
            .then(|| {
                "an incoming adapter uses the application's input ports, not the infrastructure"
                    .into()
            })
        },
    )
}

pub(super) fn hex_006(ws: &Workspace) -> Vec<Violation> {
    let mut out = vec![];
    for m in side_modules(ws, "incoming", true) {
        let krate = ws.modules[m].krate;
        let mut seen = std::collections::BTreeSet::new();
        for (t, line, text) in ws.module_targets(m) {
            let Some(tm) = ws.target_module(&t) else {
                continue;
            };
            if ws.modules[tm].krate == krate
                && ws.module_in_side(tm, "outgoing")
                && seen.insert(text.clone())
            {
                out.push(at_line(
                    ws,
                    "DCA-HEX-006",
                    m,
                    "",
                    line,
                    format!("names `{text}` in the outgoing adapters; go through the use case"),
                ));
            }
        }
    }
    out
}

pub(super) fn hex_007(ws: &Workspace) -> Vec<Violation> {
    let mut out = vec![];
    for m in side_modules(ws, "incoming", true) {
        let ctx = ws.crates[ws.modules[m].krate].context.clone();
        let mut seen = std::collections::BTreeSet::new();
        for (t, line, text) in ws.module_targets(m) {
            let Some(tm) = ws.target_module(&t) else {
                continue;
            };
            let other = &ws.crates[ws.modules[tm].krate];
            if other.context.is_some() && other.context != ctx && seen.insert(text.clone()) {
                out.push(at_line(ws, "DCA-HEX-007", m, "", line, format!(
                    "names `{text}` of context `{}`; an incoming adapter depends on no other context, an event consumer only on the events it subscribes to",
                    other.context.clone().unwrap_or_default()
                )));
            }
        }
    }
    out
}

pub(super) fn hex_008(ws: &Workspace) -> Vec<Violation> {
    ws.type_decls()
        .filter(|d| {
            ws.decl_name(*d).ends_with(&ws.config.suffixes.repository)
                && !ws.decl_in_side(*d, "outgoing")
        })
        .map(|d| {
            at(
                ws,
                "DCA-HEX-008",
                d,
                format!(
                    "`{}` is named a repository but sits outside the outgoing adapters",
                    ws.decl_name(d)
                ),
            )
        })
        .collect()
}

pub(super) fn hex_009(ws: &Workspace) -> Vec<Violation> {
    ws.trait_decls()
        .filter(|d| {
            in_layer(ws, *d, Layer::Application)
                && ws.in_shared(&ws.modules[ws.decls[*d].module].path)
        })
        .filter(|d| !ws.has_role(*d, "OutputPort"))
        .map(|d| {
            at(
                ws,
                "DCA-HEX-009",
                d,
                format!(
                    "trait `{}` in application::{} does not extend OutputPort",
                    ws.decl_name(d),
                    ws.config.modules.shared
                ),
            )
        })
        .collect()
}

pub(super) fn hex_010(ws: &Workspace) -> Vec<Violation> {
    ws.traits_with_role("OutputPort")
        .filter(|d| in_layer(ws, *d, Layer::Domain))
        .map(|d| {
            at(
                ws,
                "DCA-HEX-010",
                d,
                format!(
                    "output port `{}` is declared in the domain; declare it in the application",
                    ws.decl_name(d)
                ),
            )
        })
        .collect()
}

pub(super) fn hex_011(ws: &Workspace) -> Vec<Violation> {
    named(
        ws,
        "DCA-HEX-011",
        side_modules(ws, "incoming", false),
        |t| {
            (is_type(ws, t) && target_has_role(ws, t, "InputPort"))
                .then(|| "a use case type; depend on its input-port trait".into())
        },
    )
}

pub(super) fn hex_012(ws: &Workspace) -> Vec<Violation> {
    named(
        ws,
        "DCA-HEX-012",
        side_modules(ws, "incoming", false),
        |t| {
            target_has_role(ws, t, "DomainService")
                .then(|| "a domain service; an incoming adapter calls a use case".into())
        },
    )
}

pub(super) fn hex_013(ws: &Workspace) -> Vec<Violation> {
    named(
        ws,
        "DCA-HEX-013",
        side_modules(ws, "outgoing", false),
        |t| {
            target_has_role(ws, t, "InputPort")
                .then(|| "an input port; an outgoing adapter implements output ports".into())
        },
    )
}

/// Whether a type names an input port - the bridge in the composition root that implements an
/// output port by driving another context's use case: a field whose type, through generic
/// arguments and the bounds of the type and its impl blocks, names one, or such a bound itself.
fn names_an_input_port(ws: &Workspace, d: usize) -> bool {
    let is_port = |t: &Target| target_has_role(ws, t, "InputPort");
    let m = ws.decls[d].module;
    let generics = super::type_and_impl_generics(ws, d);
    if ws
        .fields(d)
        .iter()
        .any(|f| ws.type_targets(m, f.ty, &generics).iter().any(is_port))
    {
        return true;
    }
    let mut c = crate::model::PathCollector::default();
    for g in &generics {
        syn::visit::Visit::visit_generics(&mut c, g);
    }
    // A bound read in the module of the impl that writes it.
    let modules: Vec<usize> = std::iter::once(m)
        .chain(
            ws.impls
                .iter()
                .filter(|i| i.self_decl == Some(d))
                .map(|i| i.module),
        )
        .collect();
    c.paths.iter().any(|p| {
        modules
            .iter()
            .any(|mm| ws.resolve_path(*mm, p).is_some_and(|t| is_port(&t)))
    })
}

pub(super) fn hex_019(ws: &Workspace) -> Vec<Violation> {
    ws.types_with_role("OutputPort")
        .filter(|d| !ws.is_building_block_decl(*d) && !ws.decl_in_side(*d, "outgoing"))
        .filter(|d| {
            !(matches!(
                ws.layer_of_decl(*d),
                Some(Layer::Infrastructure | Layer::Bootstrap)
            ) && names_an_input_port(ws, *d))
        })
        .map(|d| {
            at(
                ws,
                "DCA-HEX-019",
                d,
                format!(
                    "`{}` implements an output port outside the outgoing adapters",
                    ws.decl_name(d)
                ),
            )
        })
        .collect()
}

/// Whether a called name asks if the caller holds a role or an authority: `has_role`,
/// `has_any_role`, `has_authority`, `has_any_authority`, `is_in_role`, `is_user_in_role`.
fn asks_for_a_role(name: &str) -> bool {
    let rest = name
        .strip_prefix("has_any_")
        .or_else(|| name.strip_prefix("has_"));
    matches!(rest, Some("role" | "authority")) || name == "is_in_role" || name == "is_user_in_role"
}

/// The role questions a body asks: method calls and calls of a path, with their line.
#[derive(Default)]
struct RoleQuestions {
    found: Vec<(String, usize)>,
}

impl<'ast> syn::visit::Visit<'ast> for RoleQuestions {
    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        let name = call.method.to_string();
        if asks_for_a_role(&name) {
            self.found.push((name, call.method.span().start().line));
        }
        syn::visit::visit_expr_method_call(self, call);
    }

    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        if let syn::Expr::Path(p) = &*call.func
            && let Some(last) = p.path.segments.last()
            && asks_for_a_role(&last.ident.to_string())
        {
            self.found
                .push((last.ident.to_string(), last.ident.span().start().line));
        }
        syn::visit::visit_expr_call(self, call);
    }
}

/// The names of the functions a router routes behind a configured authorization layer: every path
/// named in the receiver of a `.layer(...)` / `.route_layer(...)` call whose argument calls one of
/// the layer functions - the routes added before the layer, as the router applies it.
#[derive(Default)]
struct LayeredHandlers<'a> {
    layers: Option<&'a std::collections::BTreeSet<String>>,
    handlers: std::collections::BTreeSet<String>,
}

impl<'ast> syn::visit::Visit<'ast> for LayeredHandlers<'_> {
    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        let layers = self.layers.expect("layers set");
        let is_layer = matches!(call.method.to_string().as_str(), "layer" | "route_layer");
        let calls_a_configured_layer = call.args.iter().any(|a| {
            let mut c = crate::model::PathCollector::default();
            syn::visit::Visit::visit_expr(&mut c, a);
            c.paths.iter().any(|p| {
                p.segments
                    .last()
                    .is_some_and(|s| layers.contains(&s.ident.to_string()))
            })
        });
        if is_layer && calls_a_configured_layer {
            let mut c = crate::model::PathCollector::default();
            syn::visit::Visit::visit_expr(&mut c, &call.receiver);
            for p in &c.paths {
                if let Some(s) = p.segments.last() {
                    self.handlers.insert(s.ident.to_string());
                }
            }
        }
        syn::visit::visit_expr_method_call(self, call);
    }
}

/// DCA-HEX-020 (experimental, informational). A check that reads nothing but the caller's roles is
/// declared on the route - an extractor in the handler's signature or a layer on its route - not
/// decided by a branch in the handler's own body.
pub(super) fn hex_020(ws: &Workspace) -> Vec<Violation> {
    let extractors = &ws.config.authorization_extractors;
    let layers = &ws.config.authorization_layers;
    if extractors.is_empty() && layers.is_empty() {
        return vec![];
    }
    let incoming = side_modules(ws, "incoming", false);
    let mut layered = LayeredHandlers {
        layers: Some(layers),
        ..Default::default()
    };
    if !layers.is_empty() {
        let crates: std::collections::BTreeSet<usize> =
            incoming.iter().map(|m| ws.modules[*m].krate).collect();
        for m in ws
            .project_modules()
            .filter(|m| crates.contains(&ws.modules[*m].krate))
        {
            for item in &ws.modules[m].items {
                syn::visit::Visit::visit_item(&mut layered, item);
            }
        }
    }
    let declared = |sig: &syn::Signature| {
        layered.handlers.contains(&sig.ident.to_string())
            || sig.inputs.iter().any(|a| match a {
                syn::FnArg::Typed(t) => super::type_idents(&t.ty)
                    .iter()
                    .any(|i| extractors.contains(i)),
                syn::FnArg::Receiver(_) => false,
            })
    };
    let declare = extractors
        .iter()
        .map(|e| format!("the extractor `{e}`"))
        .chain(layers.iter().map(|l| format!("the layer `{l}`")))
        .collect::<Vec<_>>()
        .join(" or ");
    let mut out = vec![];
    for m in incoming {
        let mut functions: Vec<(&syn::Signature, &syn::Block)> = vec![];
        for item in &ws.modules[m].items {
            match item {
                syn::Item::Fn(f) => functions.push((&f.sig, &f.block)),
                syn::Item::Impl(i) => {
                    for ii in &i.items {
                        if let syn::ImplItem::Fn(f) = ii {
                            functions.push((&f.sig, &f.block));
                        }
                    }
                }
                _ => {}
            }
        }
        for (sig, block) in functions {
            if declared(sig) {
                continue;
            }
            let mut questions = RoleQuestions::default();
            syn::visit::Visit::visit_block(&mut questions, block);
            for (name, line) in questions.found {
                out.push(at_line(
                    ws,
                    "DCA-HEX-020",
                    m,
                    &sig.ident.to_string(),
                    line,
                    format!(
                        "`{}` reads the caller's roles through `{name}` in its own body; declare a claims-only check with {declare}, and leave a check that needs the stored data to the use case",
                        sig.ident
                    ),
                ));
            }
        }
    }
    out
}

// --- handlers the router presets register ---------------------------------------------------------

/// The HTTP verbs a router registers a handler for.
const VERBS: &[&str] = &[
    "get", "post", "put", "delete", "patch", "head", "options", "trace", "any",
];

/// A function a configured router preset registers as a handler.
struct Handler {
    module: usize,
    name: String,
    line: usize,
    verbs: std::collections::BTreeSet<String>,
}

/// The verb a call registers through `krate`'s routing function (`get(..)`, `web::get()`), when the
/// callee resolves to a function of that name in that crate.
fn routing_verb(ws: &Workspace, m: usize, e: &syn::Expr, krate: &str) -> Option<String> {
    let syn::Expr::Call(c) = e else { return None };
    let syn::Expr::Path(p) = &*c.func else {
        return None;
    };
    let (k, name) = ws.crate_and_name(&ws.resolve_path(m, &p.path)?)?;
    (k == krate && VERBS.contains(&name.as_str())).then_some(name)
}

/// Collects the handlers a router expression registers: `axum` - a function passed to a routing
/// function (`get(show)`) or to a verb method chained on one (`get(show).post(create)`);
/// `actix-web` - a function passed to `.to(..)` on a routing function (`web::get().to(show)`).
struct Registrations<'w> {
    ws: &'w Workspace,
    m: usize,
    axum: bool,
    actix: bool,
    found: Vec<(syn::Path, String)>,
}

impl Registrations<'_> {
    /// The verb of an axum method router expression: a routing call or a verb chained on one.
    fn axum_router(&self, e: &syn::Expr) -> Option<String> {
        match e {
            syn::Expr::MethodCall(mc) if VERBS.contains(&mc.method.to_string().as_str()) => self
                .axum_router(&mc.receiver)
                .map(|_| mc.method.to_string()),
            _ => routing_verb(self.ws, self.m, e, "axum"),
        }
    }

    fn handler(&mut self, arg: Option<&syn::Expr>, verb: String) {
        if let Some(syn::Expr::Path(p)) = arg {
            self.found.push((p.path.clone(), verb));
        }
    }
}

impl<'ast> syn::visit::Visit<'ast> for Registrations<'_> {
    fn visit_expr_call(&mut self, c: &'ast syn::ExprCall) {
        if self.axum
            && let Some(verb) = routing_verb(self.ws, self.m, &syn::Expr::Call(c.clone()), "axum")
        {
            self.handler(c.args.first(), verb);
        }
        syn::visit::visit_expr_call(self, c);
    }

    fn visit_expr_method_call(&mut self, mc: &'ast syn::ExprMethodCall) {
        let method = mc.method.to_string();
        if self.axum && VERBS.contains(&method.as_str()) && self.axum_router(&mc.receiver).is_some()
        {
            self.handler(mc.args.first(), method.clone());
        }
        if self.actix
            && method == "to"
            && let Some(verb) = routing_verb(self.ws, self.m, &mc.receiver, "actix_web")
        {
            self.handler(mc.args.first(), verb);
        }
        syn::visit::visit_expr_method_call(self, mc);
    }
}

/// Every handler the configured router presets register, anywhere in the workspace: a free function
/// passed to a registration (axum, actix-web) or one that carries a route attribute (`#[get(..)]`,
/// `#[route(..)]`; actix-web, rocket).
fn handlers(ws: &Workspace) -> Vec<Handler> {
    let routers = &ws.config.routers;
    let axum = routers.contains("axum");
    let actix = routers.contains("actix-web");
    let attributes = actix || routers.contains("rocket");
    let mut by_fn: std::collections::BTreeMap<(usize, String), Handler> = Default::default();
    let mut add = |module: usize, name: String, line: usize, verb: String| {
        by_fn
            .entry((module, name.clone()))
            .or_insert_with(|| Handler {
                module,
                name,
                line,
                verbs: Default::default(),
            })
            .verbs
            .insert(verb);
    };
    for m in ws.project_modules() {
        if axum || actix {
            let mut r = Registrations {
                ws,
                m,
                axum,
                actix,
                found: vec![],
            };
            for item in &ws.modules[m].items {
                syn::visit::Visit::visit_item(&mut r, item);
            }
            for (path, verb) in r.found {
                if let Some(Target::Decl(d)) = ws.resolve_path(m, &path)
                    && ws.decls[d].kind == DeclKind::Fn
                {
                    add(
                        ws.decls[d].module,
                        ws.decl_name(d).to_string(),
                        ws.decls[d].line,
                        verb,
                    );
                }
            }
        }
        if attributes {
            for item in &ws.modules[m].items {
                let syn::Item::Fn(f) = item else { continue };
                for a in &f.attrs {
                    let Some(last) = a.path().segments.last() else {
                        continue;
                    };
                    let name = last.ident.to_string();
                    let verb = if VERBS.contains(&name.as_str()) {
                        name
                    } else if name == "route" {
                        let tokens = a.meta.to_token_stream().to_string();
                        if tokens.contains("GET") {
                            "get"
                        } else {
                            "route"
                        }
                        .to_string()
                    } else {
                        continue;
                    };
                    add(
                        m,
                        f.sig.ident.to_string(),
                        f.sig.ident.span().start().line,
                        verb,
                    );
                }
            }
        }
    }
    by_fn.into_values().collect()
}

/// DCA-HEX-018 (experimental): a handler the router presets register sits in the incoming module
/// of an adapters crate.
pub(super) fn hex_018(ws: &Workspace) -> Vec<Violation> {
    handlers(ws)
        .into_iter()
        .filter(|h| !ws.module_in_side(h.module, "incoming"))
        .map(|h| {
            at_line(ws, "DCA-HEX-018", h.module, &h.name, h.line, format!(
                "`{}` is registered as a handler outside the incoming module of an adapters crate",
                h.name
            ))
        })
        .collect()
}

/// DCA-HEX-014 (experimental): a handler registered for GET drives no command - it names no
/// command type and calls no method on an input port that takes a command, in its own body or in a
/// free function of the same module it calls (one level).
pub(super) fn hex_014(ws: &Workspace) -> Vec<Violation> {
    let takes_command = |t: &Target| match t {
        Target::Decl(d) if ws.decls[*d].kind == DeclKind::Trait => {
            ws.has_role(*d, "InputPort") && super::usecase::takes_command(ws, *d)
        }
        Target::Decl(d) => ws.implements[*d].iter().any(|i| {
            matches!(i, Target::Decl(t) if ws.decls[*t].kind == DeclKind::Trait
                && ws.has_role(*t, "InputPort")
                && super::usecase::takes_command(ws, *t))
        }),
        _ => false,
    };
    let free_fn = |m: usize, name: &str| {
        ws.modules[m].items.iter().find_map(|i| match i {
            syn::Item::Fn(f) if f.sig.ident == name => Some(f),
            _ => None,
        })
    };
    let mut out = vec![];
    for h in handlers(ws)
        .into_iter()
        .filter(|h| h.verbs.contains("get") && ws.module_in_side(h.module, "incoming"))
    {
        let m = h.module;
        let Some(handler) = free_fn(m, &h.name) else {
            continue;
        };
        // The handler, then the free functions of its module it calls.
        let mut bodies: Vec<(&syn::ItemFn, Option<String>)> = vec![(handler, None)];
        #[derive(Default)]
        struct Called(Vec<syn::Path>);
        impl<'ast> syn::visit::Visit<'ast> for Called {
            fn visit_expr_call(&mut self, c: &'ast syn::ExprCall) {
                if let syn::Expr::Path(p) = &*c.func {
                    self.0.push(p.path.clone());
                }
                syn::visit::visit_expr_call(self, c);
            }
        }
        let mut called = Called::default();
        syn::visit::Visit::visit_block(&mut called, &handler.block);
        for p in &called.0 {
            if let Some(Target::Decl(d)) = ws.resolve_path(m, p)
                && ws.decls[d].kind == DeclKind::Fn
                && ws.decls[d].module == m
                && ws.decl_name(d) != h.name
                && let Some(f) = free_fn(m, ws.decl_name(d))
                && !bodies.iter().any(|(b, _)| b.sig.ident == f.sig.ident)
            {
                bodies.push((f, Some(ws.decl_name(d).to_string())));
            }
        }
        let mut seen = std::collections::BTreeSet::new();
        for (f, through) in bodies {
            let via = through
                .map(|t| format!(", through `{t}`,"))
                .unwrap_or_default();
            let mut c = crate::model::PathCollector::default();
            syn::visit::Visit::visit_item_fn(&mut c, f);
            for p in &c.paths {
                if let Some(Target::Decl(d)) = ws.resolve_path(m, p)
                    && ws.decl_name(d).ends_with("Command")
                    && in_layer(ws, d, Layer::Application)
                    && seen.insert(format!("{via}{d}"))
                {
                    out.push(at_line(ws, "DCA-HEX-014", m, &h.name, p.span().start().line, format!(
                        "`{}` answers GET and{via} builds the command `{}` - a GET reads; register the handler for POST, PUT, PATCH or DELETE",
                        h.name,
                        ws.decl_name(d)
                    )));
                }
            }
            let function = super::Function {
                sig: &f.sig,
                block: &f.block,
                self_decl: None,
                outer_generics: None,
            };
            let receivers = super::Receivers::of(ws, m, &function, &takes_command);
            if receivers.is_empty() {
                continue;
            }
            struct Drives<'a> {
                receivers: &'a super::Receivers,
                found: Vec<(usize, String)>,
            }
            impl<'ast> syn::visit::Visit<'ast> for Drives<'_> {
                fn visit_expr_method_call(&mut self, mc: &'ast syn::ExprMethodCall) {
                    if let Some(r) = self.receivers.named_by(&mc.receiver) {
                        self.found
                            .push((mc.method.span().start().line, format!("{r}.{}", mc.method)));
                    }
                    syn::visit::visit_expr_method_call(self, mc);
                }
            }
            let mut v = Drives {
                receivers: &receivers,
                found: vec![],
            };
            syn::visit::Visit::visit_block(&mut v, &f.block);
            for (line, call) in v.found {
                if seen.insert(format!("{via}{call}")) {
                    out.push(at_line(ws, "DCA-HEX-014", m, &h.name, line, format!(
                        "`{}` answers GET and{via} calls `{call}` on an input port that takes a command - a GET reads; register the handler for POST, PUT, PATCH or DELETE",
                        h.name
                    )));
                }
            }
        }
    }
    out
}

// --- what outgoing adapters do to an aggregate -----------------------------------------------------

/// DCA-HEX-021 (experimental): an outgoing adapter calls no `&mut self` method of an aggregate - it
/// stores the aggregate's state, it does not change it. A method of a building-block trait passes.
pub(super) fn hex_021(ws: &Workspace) -> Vec<Violation> {
    struct Changes<'a> {
        receivers: &'a super::Receivers,
        mutating: &'a std::collections::BTreeSet<String>,
        found: Vec<(usize, String)>,
    }
    impl<'ast> syn::visit::Visit<'ast> for Changes<'_> {
        fn visit_expr_method_call(&mut self, mc: &'ast syn::ExprMethodCall) {
            if self.mutating.contains(&mc.method.to_string())
                && let Some(r) = self.receivers.named_by(&mc.receiver)
            {
                self.found
                    .push((mc.method.span().start().line, format!("{r}.{}", mc.method)));
            }
            syn::visit::visit_expr_method_call(self, mc);
        }
    }
    let roots: Vec<(usize, std::collections::BTreeSet<String>)> = ws
        .types_with_role("AggregateRoot")
        .filter(|d| !ws.is_building_block_decl(*d))
        .map(|d| (d, mutating_methods(ws, d)))
        .filter(|(_, mutating)| !mutating.is_empty())
        .collect();
    let mut out = vec![];
    for m in side_modules(ws, "outgoing", false) {
        for f in super::functions(ws, m) {
            for (d, mutating) in &roots {
                let receivers = super::Receivers::of(ws, m, &f, &|t| *t == Target::Decl(*d));
                if receivers.is_empty() {
                    continue;
                }
                let mut v = Changes {
                    receivers: &receivers,
                    mutating,
                    found: vec![],
                };
                syn::visit::Visit::visit_block(&mut v, f.block);
                for (line, call) in v.found {
                    out.push(at_line(ws, "DCA-HEX-021", m, &f.name(), line, format!(
                        "`{}` calls `{call}`, which changes the aggregate `{}` - an outgoing adapter stores what the aggregate decided",
                        f.name(),
                        ws.decl_name(*d)
                    )));
                }
            }
        }
    }
    out
}

/// The names of the methods that change the aggregate `d`: `&mut self`, and none a building block
/// declares.
fn mutating_methods(ws: &Workspace, d: usize) -> std::collections::BTreeSet<String> {
    ws.methods(d)
        .into_iter()
        .filter(|mm| {
            mm.receiver_mut()
                && mm
                    .trait_target
                    .as_ref()
                    .is_none_or(|t| ws.building_block(t).is_none())
        })
        .map(|mm| mm.name)
        .collect()
}

// --- one output port, one concept -----------------------------------------------------------------

/// The roles whose types are the domain's own concepts, the types a port's signatures name.
const DOMAIN_TYPE_ROLES: &[&str] = &[
    "AggregateRoot",
    "Owned",
    "Entity",
    "Value",
    "Id",
    "DomainEvent",
    "Specification",
];

/// DCA-HEX-022 (experimental): the methods of an output port, linked when their signatures share a
/// domain type, form at most one connected group - groups that share no domain type are unrelated
/// concepts behind one trait, two ports. A method naming no domain type neither links nor splits, nor
/// does a parameterless accessor naming identities only (the implementation's own identity); a
/// first-class collection names its element type beside itself.
pub(super) fn hex_022(ws: &Workspace) -> Vec<Violation> {
    use std::collections::{BTreeMap, BTreeSet};
    let domain_type = |d: usize| {
        matches!(ws.decls[d].kind, DeclKind::Struct | DeclKind::Enum)
            && !ws.is_building_block_decl(d)
            && (ws.layer_of_decl(d) == Some(Layer::Domain)
                || DOMAIN_TYPE_ROLES.iter().any(|r| ws.has_role(d, r)))
    };
    let mut out = vec![];
    for p in ws.traits_with_role("OutputPort") {
        let mut types_of: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for mm in ws.trait_methods(p) {
            let generics = mm.generics();
            let mut tys: Vec<&syn::Type> = mm.params();
            if let syn::ReturnType::Type(_, ty) = &mm.sig.output {
                tys.push(ty);
            }
            let parameterless = mm.params().is_empty();
            let mut named: BTreeSet<usize> = BTreeSet::new();
            for ty in tys {
                for t in ws.type_targets(mm.module, ty, &generics) {
                    if let Target::Decl(d) = t
                        && domain_type(d)
                    {
                        named.insert(d);
                    }
                }
            }
            if parameterless && !named.is_empty() && named.iter().all(|d| ws.has_role(*d, "Id")) {
                named.clear();
            }
            let elements: Vec<usize> = named
                .iter()
                .filter_map(|d| element_of(ws, *d, &domain_type))
                .collect();
            named.extend(elements);
            types_of
                .entry(mm.name.clone())
                .or_default()
                .extend(named.iter().map(|d| ws.decl_name(*d).to_string()));
        }
        let groups = concept_groups(&types_of);
        if groups.len() > 1 {
            out.push(super::at(ws, "DCA-HEX-022", p, format!(
                "`{}` has {} method groups that share no domain type: {} - split the port along the groups, one port per concept, each named for it",
                ws.decl_name(p),
                groups.len(),
                groups.join("; ")
            )));
        }
    }
    out
}

/// The element type of a first-class collection: a type whose fields name exactly one other domain
/// type, held in a collection, a slice or an array.
fn element_of(ws: &Workspace, d: usize, domain_type: &dyn Fn(usize) -> bool) -> Option<usize> {
    use std::collections::BTreeSet;
    let mut named: BTreeSet<usize> = BTreeSet::new();
    let mut collection = false;
    for (f, targets) in super::field_targets(ws, d) {
        let domain: Vec<usize> = targets
            .into_iter()
            .filter_map(|t| match t {
                Target::Decl(e) if e != d && domain_type(e) => Some(e),
                _ => None,
            })
            .collect();
        if !domain.is_empty() && is_collection(f.ty) {
            collection = true;
        }
        named.extend(domain);
    }
    match (collection, named.len()) {
        (true, 1) => named.into_iter().next(),
        _ => None,
    }
}

/// A collection type: a slice, an array or a standard collection of elements.
fn is_collection(ty: &syn::Type) -> bool {
    const COLLECTIONS: &[&str] = &[
        "Vec",
        "VecDeque",
        "LinkedList",
        "BTreeSet",
        "HashSet",
        "BinaryHeap",
    ];
    match ty {
        syn::Type::Array(_) | syn::Type::Slice(_) => true,
        syn::Type::Reference(r) => is_collection(&r.elem),
        syn::Type::Path(p) => p
            .path
            .segments
            .last()
            .is_some_and(|s| COLLECTIONS.contains(&s.ident.to_string().as_str())),
        _ => false,
    }
}

/// The connected groups of the methods that name a domain type - two methods are linked when they
/// name one type - each worded with its methods and the types that hold it, in a stable order.
/// Methods naming no domain type are in no group.
fn concept_groups(
    types_of: &std::collections::BTreeMap<String, std::collections::BTreeSet<String>>,
) -> Vec<String> {
    use std::collections::{BTreeMap, BTreeSet};
    fn find(parent: &BTreeMap<String, String>, m: &str) -> String {
        let p = &parent[m];
        if p == m { p.clone() } else { find(parent, p) }
    }
    let mut parent: BTreeMap<String, String> = BTreeMap::new();
    let mut first_with: BTreeMap<String, String> = BTreeMap::new();
    for (method, types) in types_of {
        if types.is_empty() {
            continue;
        }
        parent
            .entry(method.clone())
            .or_insert_with(|| method.clone());
        for ty in types {
            match first_with.get(ty) {
                Some(other) => {
                    let (a, b) = (find(&parent, method), find(&parent, other));
                    parent.insert(a, b);
                }
                None => {
                    first_with.insert(ty.clone(), method.clone());
                }
            }
        }
    }
    let mut methods_of: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut held_by: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for m in parent.keys() {
        let root = find(&parent, m);
        methods_of
            .entry(root.clone())
            .or_default()
            .insert(m.clone());
        held_by
            .entry(root)
            .or_default()
            .extend(types_of[m].iter().cloned());
    }
    let mut groups: Vec<String> = methods_of
        .iter()
        .map(|(root, methods)| {
            format!(
                "{{{}}} held by {}",
                methods.iter().cloned().collect::<Vec<_>>().join(", "),
                held_by[root].iter().cloned().collect::<Vec<_>>().join(", ")
            )
        })
        .collect();
    groups.sort();
    groups
}

// --- enums formatted for the outside ---------------------------------------------------------------

const FORMAT_MACROS: &[&str] = &[
    "format",
    "format_args",
    "write",
    "writeln",
    "print",
    "println",
    "eprint",
    "eprintln",
    "panic",
];

/// The arguments a format string formats with `?`: positional indexes and names.
fn debug_arguments(fmt: &str) -> (Vec<usize>, Vec<String>) {
    let mut positions = vec![];
    let mut names = vec![];
    let mut next = 0;
    let mut chars = fmt.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '{' {
            if chars.peek() == Some(&'{') {
                chars.next();
                continue;
            }
            let mut inner = String::new();
            for c in chars.by_ref() {
                if c == '}' {
                    break;
                }
                inner.push(c);
            }
            let (arg, spec) = inner.split_once(':').unwrap_or((inner.as_str(), ""));
            let arg = arg.trim();
            let index = if arg.is_empty() {
                next += 1;
                Some(next - 1)
            } else {
                arg.parse::<usize>().ok()
            };
            if spec.contains('?') {
                match index {
                    Some(i) => positions.push(i),
                    None => names.push(arg.to_string()),
                }
            }
        }
    }
    (positions, names)
}

/// DCA-HEX-016 (experimental, informational): an adapter writes the outside's representation, not
/// the name of an inner enum's variant - lists `.to_string()` and `{:?}` applied to an enum declared
/// in a domain or application crate.
pub(super) fn hex_016(ws: &Workspace) -> Vec<Violation> {
    struct Formats<'w> {
        ws: &'w Workspace,
        m: usize,
        receivers: &'w super::Receivers,
        found: Vec<(usize, String, &'static str)>,
    }
    impl Formats<'_> {
        /// The enum an expression is, by name: a receiver typed as one, or a path to one of its
        /// variants.
        fn inner_enum(&self, e: &syn::Expr) -> Option<String> {
            if let Some(r) = self.receivers.named_by(e) {
                return Some(r);
            }
            let syn::Expr::Path(p) = e else { return None };
            if let Some(Target::Decl(d)) = self.ws.resolve_path(self.m, &p.path)
                && is_inner_enum(self.ws, d)
            {
                return Some(super::render_path(&p.path));
            }
            None
        }
    }
    impl<'ast> syn::visit::Visit<'ast> for Formats<'_> {
        fn visit_expr_method_call(&mut self, mc: &'ast syn::ExprMethodCall) {
            if mc.method == "to_string"
                && let Some(what) = self.inner_enum(&mc.receiver)
            {
                self.found
                    .push((mc.method.span().start().line, what, "`.to_string()`"));
            }
            syn::visit::visit_expr_method_call(self, mc);
        }

        fn visit_macro(&mut self, mac: &'ast syn::Macro) {
            let is_format = mac
                .path
                .segments
                .last()
                .is_some_and(|s| FORMAT_MACROS.contains(&s.ident.to_string().as_str()));
            if is_format
                && let Ok(args) = mac.parse_body_with(
                    syn::punctuated::Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated,
                )
            {
                let args: Vec<&syn::Expr> = args.iter().collect();
                if let Some(at) = args.iter().position(
                    |a| matches!(a, syn::Expr::Lit(l) if matches!(l.lit, syn::Lit::Str(_))),
                ) && let syn::Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Str(s),
                    ..
                }) = args[at]
                {
                    let (positions, names) = debug_arguments(&s.value());
                    let rest = &args[at + 1..];
                    let positional: Vec<&syn::Expr> = rest
                        .iter()
                        .copied()
                        .filter(|a| !matches!(a, syn::Expr::Assign(_)))
                        .collect();
                    let mut formatted: Vec<syn::Expr> = positions
                        .iter()
                        .filter_map(|i| positional.get(*i).map(|e| (*e).clone()))
                        .collect();
                    for n in names {
                        let named = rest.iter().find_map(|a| match a {
                            syn::Expr::Assign(asg)
                                if matches!(&*asg.left, syn::Expr::Path(p) if p.path.is_ident(&n)) =>
                            {
                                Some((*asg.right).clone())
                            }
                            _ => None,
                        });
                        match named {
                            Some(e) => formatted.push(e),
                            None => {
                                if let Ok(e) = syn::parse_str::<syn::Expr>(&n) {
                                    formatted.push(e);
                                }
                            }
                        }
                    }
                    for e in formatted {
                        if let Some(what) = self.inner_enum(&e) {
                            self.found.push((s.span().start().line, what, "`{:?}`"));
                        }
                    }
                }
            }
            syn::visit::visit_macro(self, mac);
        }
    }
    let mut out = vec![];
    for m in ws
        .project_modules()
        .filter(|m| ws.module_layer(*m) == Some(Layer::Adapters))
    {
        for f in super::functions(ws, m) {
            let receivers = super::Receivers::of(
                ws,
                m,
                &f,
                &|t| matches!(t, Target::Decl(d) if is_inner_enum(ws, *d)),
            );
            let mut v = Formats {
                ws,
                m,
                receivers: &receivers,
                found: vec![],
            };
            syn::visit::Visit::visit_block(&mut v, f.block);
            for (line, what, how) in v.found {
                out.push(at_line(ws, "DCA-HEX-016", m, &f.name(), line, format!(
                    "`{}` writes `{what}` with {how} - check: is the variant's name the outside's representation, or should the adapter map it?",
                    f.name()
                )));
            }
        }
    }
    out
}

fn is_inner_enum(ws: &Workspace, d: usize) -> bool {
    ws.decls[d].kind == DeclKind::Enum
        && !ws.is_building_block_decl(d)
        && matches!(
            ws.layer_of_decl(d),
            Some(Layer::Domain | Layer::Application)
        )
}

/// DCA-HEX-017 (experimental): an event listener that reaches an input port - a field or a
/// parameter of `on` whose type carries the role, or a path in `on` that names one - runs after the
/// commit: it implements TransactionalEventListener.
pub(super) fn hex_017(ws: &Workspace) -> Vec<Violation> {
    let is_port = |t: &Target| target_has_role(ws, t, "InputPort");
    let mut out = vec![];
    for d in ws.types_with_role("EventListener").filter(|d| {
        !ws.is_building_block_decl(*d) && !ws.has_role(*d, "TransactionalEventListener")
    }) {
        let dm = ws.decls[d].module;
        let generics = super::type_and_impl_generics(ws, d);
        let mut reaches: Vec<String> = ws
            .fields(d)
            .into_iter()
            .filter(|f| ws.type_targets(dm, f.ty, &generics).iter().any(is_port))
            .map(|f| format!("the field `{}`", super::field_label(&f)))
            .collect();
        for m in ws.project_modules() {
            for f in super::functions(ws, m)
                .into_iter()
                .filter(|f| f.self_decl == Some(d) && f.sig.ident == "on")
            {
                let receivers = super::Receivers::of(ws, m, &f, &is_port);
                reaches.extend(receivers.names.iter().map(|n| format!("`{n}` in `on`")));
                reaches.extend(receivers.fields.iter().map(|n| format!("the field `{n}`")));
                reaches.extend(receivers.held.iter().flat_map(|(holder, fields)| {
                    fields
                        .iter()
                        .map(move |n| format!("`{holder}.{n}` in `on`"))
                }));
                let mut c = crate::model::PathCollector::default();
                syn::visit::Visit::visit_block(&mut c, f.block);
                for p in &c.paths {
                    if let Some(t) = ws.resolve_path(m, p)
                        && is_port(&t)
                    {
                        reaches.push(format!("`{}` in `on`", ws.target_name(&t)));
                    }
                }
            }
        }
        reaches.sort();
        reaches.dedup();
        if !reaches.is_empty() {
            out.push(at(ws, "DCA-HEX-017", d, format!(
                "event listener `{}` drives an input port through {} but reacts inside the publishing transaction; implement TransactionalEventListener so it runs after the commit, in a transaction of its own",
                ws.decl_name(d),
                reaches.join(", ")
            )));
        }
    }
    out
}

/// Whether a target is a type of the medium a port reaches: anything of std's `fs`, `path`, `io`
/// (its `Error` and `Result`, the `Read`/`Write`/`BufRead`/`Seek` traits, the readers and writers)
/// or `net`.
fn is_medium(t: &Target) -> bool {
    matches!(t, Target::External { krate, path }
        if krate == "std"
            && path.first().is_some_and(|m| matches!(m.as_str(), "fs" | "path" | "io" | "net")))
}

/// DCA-HEX-023: no method of an output port - nor of a workspace trait an output port extends -
/// names a type of the medium in a parameter, its return type or a bound of its generics.
pub(super) fn hex_023(ws: &Workspace) -> Vec<Violation> {
    use std::collections::BTreeSet;
    let mut ports: BTreeSet<usize> = BTreeSet::new();
    let mut todo: Vec<usize> = ws.traits_with_role("OutputPort").collect();
    while let Some(p) = todo.pop() {
        if !ports.insert(p) {
            continue;
        }
        let syn::Item::Trait(t) = ws.item(p) else {
            continue;
        };
        let m = ws.decls[p].module;
        for b in &t.supertraits {
            if let syn::TypeParamBound::Trait(tb) = b
                && let Some(Target::Decl(s)) = ws.resolve_path(m, &tb.path)
                && ws.decls[s].kind == DeclKind::Trait
                && !ws.is_building_block_decl(s)
            {
                todo.push(s);
            }
        }
    }
    let mut out = vec![];
    for p in ports {
        for mm in ws.trait_methods(p) {
            let generics = mm.generics();
            let mut tys: Vec<&syn::Type> = mm.params();
            if let syn::ReturnType::Type(_, ty) = &mm.sig.output {
                tys.push(ty);
            }
            let mut named: BTreeSet<String> = BTreeSet::new();
            for ty in tys {
                for t in ws.type_targets(mm.module, ty, &generics) {
                    if is_medium(&t) {
                        named.insert(ws.target_name(&t));
                    }
                }
            }
            if !named.is_empty() {
                let names: Vec<String> = named.iter().map(|n| format!("`{n}`")).collect();
                let label = format!("{}::{}", ws.decl_name(p), mm.name);
                out.push(at_line(ws, "DCA-HEX-023", mm.module, &label, mm.line, format!(
                    "output port method `{label}` names {} - a port speaks the model; the adapter behind it reads and writes the medium and hands over the model",
                    names.join(", ")
                )));
            }
        }
    }
    out
}
