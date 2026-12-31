//! Rules only Rust needs.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use quote::ToTokens;

use super::{at, at_line, field_label, field_targets, own_methods, target_has_role, type_key};
use crate::Violation;
use crate::model::{DeclKind, ImplInfo, Layer, MethodRef, ROLES, Target, Workspace};

const SHARED: &[&str] = &["Rc", "Arc", "Cell", "RefCell", "Mutex", "RwLock", "Weak"];

pub(super) fn rs_001(ws: &Workspace) -> Vec<Violation> {
    let mut out = vec![];
    for d in ws
        .type_decls()
        .filter(|d| matches!(ws.layer_of_decl(*d), Some(Layer::Domain)))
    {
        for (f, targets) in field_targets(ws, d) {
            for t in targets {
                if let Target::External { path, .. } = &t
                    && path.last().is_some_and(|l| SHARED.contains(&l.as_str()))
                {
                    out.push(at(ws, "DCA-RS-001", d, format!("field `{}` holds `{}`; the domain owns its state through the aggregate", field_label(&f), ws.target_name(&t))));
                }
            }
        }
    }
    out
}

fn derives(item: &syn::Item) -> Vec<String> {
    let attrs = match item {
        syn::Item::Struct(s) => &s.attrs,
        syn::Item::Enum(e) => &e.attrs,
        _ => return vec![],
    };
    let mut out = vec![];
    for a in attrs.iter().filter(|a| a.path().is_ident("derive")) {
        if let Ok(list) = a.parse_args_with(
            syn::punctuated::Punctuated::<syn::Path, syn::Token![,]>::parse_terminated,
        ) {
            out.extend(
                list.iter()
                    .filter_map(|p| p.segments.last().map(|s| s.ident.to_string())),
            );
        }
    }
    out
}

pub(super) fn rs_002(ws: &Workspace) -> Vec<Violation> {
    let mut out = vec![];
    for d in ws.types_with_role("Entity") {
        for name in derives(ws.item(d)) {
            if matches!(name.as_str(), "PartialEq" | "Eq" | "Hash") {
                out.push(at(ws, "DCA-RS-002", d, format!("entity `{}` derives {name}, which compares every field; implement PartialEq on the id", ws.decl_name(d))));
            }
        }
    }
    out
}

fn has_mut_ref(ty: &syn::Type) -> bool {
    struct V(bool);
    impl<'ast> syn::visit::Visit<'ast> for V {
        fn visit_type_reference(&mut self, r: &'ast syn::TypeReference) {
            if r.mutability.is_some() {
                self.0 = true;
            }
            syn::visit::visit_type_reference(self, r);
        }
    }
    let mut v = V(false);
    syn::visit::Visit::visit_type(&mut v, ty);
    v.0
}

pub(super) fn rs_003(ws: &Workspace) -> Vec<Violation> {
    let mut out = vec![];
    for d in ws.types_with_role("AggregateRoot") {
        for m in ws.methods(d).into_iter().filter(|m| m.inherent && m.public) {
            if let syn::ReturnType::Type(_, ty) = &m.sig.output
                && has_mut_ref(ty)
            {
                out.push(at(ws, "DCA-RS-003", d, format!("`{}::{}` hands out a mutable reference; change parts through the root's operations", ws.decl_name(d), m.name)));
            }
        }
    }
    out
}

pub(super) fn rs_004(ws: &Workspace) -> Vec<Violation> {
    let mut out = vec![];
    for m in ws
        .project_modules()
        .filter(|m| ws.module_layer(*m) == Some(Layer::Domain))
    {
        struct V(Vec<(String, usize)>);
        impl<'ast> syn::visit::Visit<'ast> for V {
            fn visit_signature(&mut self, s: &'ast syn::Signature) {
                let future = match &s.output {
                    syn::ReturnType::Type(_, ty) => {
                        super::type_idents(ty).iter().any(|i| i == "Future")
                    }
                    _ => false,
                };
                if s.asyncness.is_some() || future {
                    self.0
                        .push((s.ident.to_string(), s.ident.span().start().line));
                }
                syn::visit::visit_signature(self, s);
            }
        }
        let mut v = V(vec![]);
        for (idx, item) in ws.modules[m].items.iter().enumerate() {
            if !super::may_be_async(ws, m, idx) {
                syn::visit::Visit::visit_item(&mut v, item);
            }
        }
        for (name, line) in v.0 {
            out.push(at_line(
                ws,
                "DCA-RS-004",
                m,
                &name,
                line,
                "the domain is synchronous outside its gateways and domain services; async belongs to those, the ports and the adapters",
            ));
        }
    }
    out
}

pub(super) fn rs_006(ws: &Workspace) -> Vec<Violation> {
    let mut out = vec![];
    for d in ws.types_with_role("DomainEvent") {
        let syn::Item::Enum(e) = ws.item(d) else {
            continue;
        };
        let m = ws.decls[d].module;
        for v in &e.variants {
            let carries = match &v.fields {
                syn::Fields::Unnamed(f) if f.unnamed.len() == 1 => ws
                    .type_decls_in(m, &f.unnamed[0].ty, &[])
                    .iter()
                    .any(|t| *t != d && ws.has_role(*t, "DomainEvent")),
                _ => false,
            };
            if !carries {
                out.push(at(
                    ws,
                    "DCA-RS-006",
                    d,
                    format!(
                        "variant `{}` of `{}` carries no event type of its own; declare a struct that implements DomainEvent and wrap it",
                        v.ident,
                        ws.decl_name(d)
                    ),
                ));
            }
        }
    }
    out
}

/// The roles a transaction unit may hand out: what takes part in the use case's transaction.
const UNIT_PORTS: &[&str] = &["Repository", "Store", "DomainEventPublisher"];

/// Whether a resolved path is std's, core's or alloc's (`Send`, `Sync`).
fn is_std(target: &Target) -> bool {
    matches!(target, Target::External { krate, .. } if matches!(krate.as_str(), "std" | "core" | "alloc"))
}

/// DCA-RS-007 (experimental): a transaction unit is a port of its use case - declared in the use
/// case's module of an application crate - extends nothing but TransactionUnit and std's auto
/// traits, and hands out only repositories, stores and a domain-event publisher, each in
/// the one form: a generic associated type over a lifetime, handed out by value (`Self::Things<'_>`),
/// not by reference.
pub(super) fn rs_007(ws: &Workspace) -> Vec<Violation> {
    let mut out = vec![];
    for d in ws.traits_with_role("TransactionUnit") {
        let path = &ws.modules[ws.decls[d].module].path;
        let placed = ws.layer_of_decl(d) == Some(Layer::Application)
            && !path.is_empty()
            && !ws.in_shared(path);
        if !placed {
            out.push(at(ws, "DCA-RS-007", d, format!(
                "transaction unit `{}` sits outside a use case's module of an application crate; declare it beside the use case that receives it",
                ws.decl_name(d)
            )));
        }
        let syn::Item::Trait(t) = ws.item(d) else {
            continue;
        };
        let m = ws.decls[d].module;
        for b in &t.supertraits {
            let syn::TypeParamBound::Trait(tb) = b else {
                continue;
            };
            let Some(target) = ws.resolve_path(m, &tb.path) else {
                continue;
            };
            if is_std(&target) || target_has_role(ws, &target, "TransactionUnit") {
                continue;
            }
            out.push(at(ws, "DCA-RS-007", d, format!(
                "transaction unit `{}` extends `{}`; a unit extends TransactionUnit only - what the work needs besides its ports, the use case holds",
                ws.decl_name(d),
                ws.target_name(&target)
            )));
        }
        let mut named: Vec<(syn::Path, String)> = vec![];
        for item in &t.items {
            match item {
                syn::TraitItem::Type(ty) => {
                    if ty.generics.lifetimes().next().is_none() {
                        out.push(at(ws, "DCA-RS-007", d, format!(
                            "transaction unit `{}` declares `type {}` without a lifetime; declare it as `type {}<'a>: .. where Self: 'a` so its port may borrow the unit",
                            ws.decl_name(d),
                            ty.ident,
                            ty.ident
                        )));
                    }
                    for b in &ty.bounds {
                        if let syn::TypeParamBound::Trait(tb) = b {
                            named.push((tb.path.clone(), format!("type {}", ty.ident)));
                        }
                    }
                }
                syn::TraitItem::Fn(f) => {
                    if let syn::ReturnType::Type(_, ty) = &f.sig.output
                        && matches!(&**ty, syn::Type::Reference(_))
                    {
                        out.push(at(ws, "DCA-RS-007", d, format!(
                            "transaction unit `{}` hands out a reference from `fn {}`; hand out `Self::<Port><'_>` by value - an adapter that owns the port binds it to `&'a mut` the adapter",
                            ws.decl_name(d),
                            f.sig.ident
                        )));
                    }
                    if let syn::ReturnType::Type(_, ty) = &f.sig.output {
                        let mut c = crate::model::PathCollector::default();
                        syn::visit::Visit::visit_type(&mut c, ty);
                        for p in c.paths {
                            if p.segments.first().is_some_and(|s| s.ident == "Self") {
                                continue;
                            }
                            named.push((p, format!("fn {}", f.sig.ident)));
                        }
                    }
                }
                _ => {}
            }
        }
        for (p, place) in named {
            let Some(target) = ws.resolve_path(m, &p) else {
                continue;
            };
            if is_std(&target) {
                continue;
            }
            if !UNIT_PORTS.iter().any(|r| target_has_role(ws, &target, r)) {
                out.push(at(ws, "DCA-RS-007", d, format!(
                    "transaction unit `{}` hands out `{}` in `{place}`, which is no repository, store or domain-event publisher",
                    ws.decl_name(d),
                    ws.target_name(&target)
                )));
            }
        }
    }
    out
}

/// Future types a port method may answer with: std's `Future` (through `impl Future`, `dyn
/// Future` or a `Pin<Box<..>>`) and the building blocks' boxed futures.
const FUTURES: &[&str] = &["Future", "BoxFuture", "ScopedBoxFuture"];

/// Items that drive a future to completion: a waker built by hand, or a known runtime's
/// `block_on` and runtime types. Read from resolved paths only.
fn drives_futures(krate: &str, path: &[String]) -> bool {
    match krate {
        "std" | "core" | "alloc" => {
            path.first().is_some_and(|p| p == "task")
                && path.iter().any(|p| {
                    matches!(
                        p.as_str(),
                        "Waker" | "RawWaker" | "Wake" | "RawWakerVTable" | "from_waker"
                    )
                })
        }
        "tokio" => path.first().is_some_and(|p| p == "runtime"),
        "futures" | "futures_executor" | "futures_lite" | "pollster" | "async_std" | "smol" => {
            path.iter().any(|p| p == "block_on" || p == "executor")
        }
        _ => false,
    }
}

/// The building-block roles of the ports that do I/O: a database, a file system, a queue behind them.
/// A plain output port - a clock, an id source - is an in-process provider and may stay synchronous.
const IO_PORTS: &[&str] = &[
    "Repository",
    "Store",
    "DomainEventPublisher",
    "IntegrationEventPublisher",
];

/// DCA-RS-008: the ports with I/O of an application crate answer asynchronously, and no application
/// crate drives a future itself.
pub(super) fn rs_008(ws: &Workspace) -> Vec<Violation> {
    let mut out = vec![];
    for d in ws.traits_with_role("OutputPort") {
        if ws.layer_of_decl(d) != Some(Layer::Application)
            || !IO_PORTS.iter().any(|r| ws.has_role(d, r))
            || ws.has_role(d, "DomainGateway")
            || ws.has_role(d, "DomainService")
        {
            continue;
        }
        let syn::Item::Trait(t) = ws.item(d) else {
            continue;
        };
        let future_types: Vec<String> = t
            .items
            .iter()
            .filter_map(|i| match i {
                syn::TraitItem::Type(a)
                    if a.bounds.iter().any(|b| {
                        matches!(b, syn::TypeParamBound::Trait(tb)
                            if tb.path.segments.last().is_some_and(|s| FUTURES.contains(&s.ident.to_string().as_str())))
                    }) =>
                {
                    Some(a.ident.to_string())
                }
                _ => None,
            })
            .collect();
        for method in ws.trait_methods(d) {
            let answers_later = method.sig.asyncness.is_some()
                || match &method.sig.output {
                    syn::ReturnType::Type(_, ty) => {
                        let idents = super::type_idents(ty);
                        idents.iter().any(|i| FUTURES.contains(&i.as_str()))
                            || idents.iter().any(|i| future_types.contains(i))
                    }
                    syn::ReturnType::Default => false,
                };
            if !answers_later {
                out.push(at_line(
                    ws,
                    "DCA-RS-008",
                    method.module,
                    &format!("{}::{}", ws.decl_name(d), method.name),
                    method.line,
                    "the port does I/O and answers synchronously; its method is async fn or returns a future (impl Future, BoxFuture) - the program drives it from outside the application",
                ));
            }
        }
    }
    for m in ws
        .project_modules()
        .filter(|m| ws.module_layer(*m) == Some(Layer::Application))
    {
        for (t, line, text) in ws.module_targets(m) {
            if let Target::External { krate, path } = &t
                && drives_futures(krate, path)
            {
                out.push(at_line(
                    ws,
                    "DCA-RS-008",
                    m,
                    "",
                    line,
                    format!("`{text}` drives a future inside the application; the executor belongs to the composition root or an incoming adapter"),
                ));
            }
        }
    }
    out
}

/// The roles of an adapter or another implementation behind a port: what a use case receives at
/// construction or from its unit, never builds itself.
const PORT_ROLES: &[&str] = &[
    "OutputPort",
    "Repository",
    "Store",
    "DomainEventPublisher",
    "IntegrationEventPublisher",
    "DomainGateway",
];

/// Types that share what they point to: copying one copies no adapter.
const HANDLES: &[&str] = &["Arc", "Rc", "Weak", "PhantomData"];

/// Whether a value of the type owns a port's adapter, so that cloning it copies the adapter: the
/// type carries a port role, a generic parameter is bound by one, or a container (`Option<P>`, a
/// tuple) holds such a type. A reference or an `Arc` shares the adapter and owns none.
fn owns_a_port(ws: &Workspace, m: usize, ty: &syn::Type, generics: &[&syn::Generics]) -> bool {
    let owns = |ty: &syn::Type| owns_a_port(ws, m, ty, generics);
    match ty {
        syn::Type::Paren(p) => owns(&p.elem),
        syn::Type::Group(g) => owns(&g.elem),
        syn::Type::Array(a) => owns(&a.elem),
        syn::Type::Tuple(t) => t.elems.iter().any(owns),
        syn::Type::Path(p) => {
            let name = match ws.resolve_path(m, &p.path) {
                Some(Target::External { path, .. }) => path.last().cloned(),
                Some(_) => None,
                None => p.path.segments.last().map(|s| s.ident.to_string()),
            };
            if name.is_some_and(|n| HANDLES.contains(&n.as_str())) {
                return false;
            }
            let mut head = p.clone();
            let mut arguments = vec![];
            for segment in &mut head.path.segments {
                if let syn::PathArguments::AngleBracketed(a) =
                    std::mem::replace(&mut segment.arguments, syn::PathArguments::None)
                {
                    arguments.extend(a.args);
                }
            }
            ws.type_targets(m, &syn::Type::Path(head), generics)
                .iter()
                .any(|t| PORT_ROLES.iter().any(|r| target_has_role(ws, t, r)))
                || arguments
                    .iter()
                    .any(|a| matches!(a, syn::GenericArgument::Type(t) if owns(t)))
        }
        _ => false,
    }
}

/// The field of `self` an expression names, itself or through a local bound to it. A call on the
/// field is another value and names none.
fn named_field(e: &syn::Expr, locals: &super::Aliases) -> Option<String> {
    match e {
        syn::Expr::Field(f) if is_self(&f.base) => Some(match &f.member {
            syn::Member::Named(i) => i.to_string(),
            syn::Member::Unnamed(i) => i.index.to_string(),
        }),
        syn::Expr::Reference(r) => named_field(&r.expr, locals),
        syn::Expr::Unary(u) if matches!(u.op, syn::UnOp::Deref(_)) => named_field(&u.expr, locals),
        syn::Expr::Paren(p) => named_field(&p.expr, locals),
        _ => locals.of(e).map(str::to_string),
    }
}

/// What a use case's method body does per call: copies itself or something it holds, or names a
/// path - a struct literal, a unit struct, a called function - whose resolution may be an adapter.
#[derive(Default)]
struct PerCall {
    locals: super::Aliases,
    clones: Vec<usize>,
    field_clones: Vec<(String, usize)>,
    built: Vec<(syn::Path, usize)>,
}

fn is_self(e: &syn::Expr) -> bool {
    match e {
        syn::Expr::Path(p) => p.path.is_ident("self"),
        syn::Expr::Reference(r) => is_self(&r.expr),
        syn::Expr::Unary(u) => is_self(&u.expr),
        syn::Expr::Paren(p) => is_self(&p.expr),
        _ => false,
    }
}

impl PerCall {
    /// Notes a clone of `e` when it is the use case or a field of it.
    fn cloned(&mut self, e: &syn::Expr, line: usize) {
        if is_self(e) {
            self.clones.push(line);
        } else if let Some(field) = named_field(e, &self.locals) {
            self.field_clones.push((field, line));
        }
    }
}

impl<'ast> syn::visit::Visit<'ast> for PerCall {
    fn visit_expr_method_call(&mut self, e: &'ast syn::ExprMethodCall) {
        if e.method == "clone" && e.args.is_empty() {
            self.cloned(&e.receiver, e.method.span().start().line);
        }
        syn::visit::visit_expr_method_call(self, e);
    }

    fn visit_expr_call(&mut self, e: &'ast syn::ExprCall) {
        if let syn::Expr::Path(p) = &*e.func {
            let last = p.path.segments.last().map(|s| s.ident.to_string());
            if last.as_deref() == Some("clone")
                && p.path.segments.len() > 1
                && let Some(copied) = e.args.first()
            {
                self.cloned(copied, p.path.segments[0].ident.span().start().line);
            }
            self.built
                .push((p.path.clone(), p.path.segments[0].ident.span().start().line));
        }
        syn::visit::visit_expr_call(self, e);
    }

    fn visit_expr_struct(&mut self, e: &'ast syn::ExprStruct) {
        self.built
            .push((e.path.clone(), e.path.segments[0].ident.span().start().line));
        syn::visit::visit_expr_struct(self, e);
    }

    fn visit_expr_path(&mut self, e: &'ast syn::ExprPath) {
        if e.qself.is_none() {
            self.built
                .push((e.path.clone(), e.path.segments[0].ident.span().start().line));
        }
        syn::visit::visit_expr_path(self, e);
    }
}

/// The struct or enum of the workspace a path builds when it carries a port role: the type of a
/// struct literal or a unit struct, or the type whose associated function (`new`, `default`, ...)
/// the path calls.
fn built_adapter(ws: &Workspace, m: usize, path: &syn::Path) -> Option<usize> {
    let port = |d: usize| {
        matches!(
            ws.decls[d].kind,
            crate::model::DeclKind::Struct | crate::model::DeclKind::Enum
        ) && PORT_ROLES.iter().any(|r| ws.has_role(d, r))
    };
    if let Some(Target::Decl(d)) = ws.resolve_path(m, path)
        && port(d)
    {
        return Some(d);
    }
    if path.segments.len() > 1 {
        let mut prefix = path.clone();
        prefix.segments.pop();
        prefix.segments.pop_punct();
        if let Some(Target::Decl(d)) = ws.resolve_path(m, &prefix)
            && port(d)
        {
            return Some(d);
        }
    }
    None
}

/// DCA-RS-009: a use case is built once and serves every call. No method of it copies the use case
/// (`self.clone()`, `Clone::clone(self)`) or a port it holds (`self.things.clone()`), or builds an
/// adapter or another implementation behind a port itself; it receives them at construction or from
/// its unit.
pub(super) fn rs_009(ws: &Workspace) -> Vec<Violation> {
    let mut out = vec![];
    for d in ws.types_with_role("InputPort") {
        if ws.is_building_block_decl(d) || ws.layer_of_decl(d) != Some(Layer::Application) {
            continue;
        }
        let name = ws.decl_name(d).to_string();
        let generics = super::type_and_impl_generics(ws, d);
        let ports: BTreeSet<String> = ws
            .fields(d)
            .into_iter()
            .filter(|f| owns_a_port(ws, ws.decls[d].module, f.ty, &generics))
            .map(|f| f.name)
            .collect();
        for method in ws.methods(d) {
            let Some(block) = method.block else { continue };
            let mut v = PerCall {
                locals: super::aliases(block, &mut |e, locals| named_field(e, locals)),
                ..PerCall::default()
            };
            syn::visit::Visit::visit_block(&mut v, block);
            for line in v.clones {
                out.push(at_line(ws, "DCA-RS-009", method.module, &format!("{name}::{}", method.name), line, format!(
                    "use case `{name}` copies itself per call in `{}`; a use case is built once and serves every call - what a call needs comes from its unit",
                    method.name
                )));
            }
            for (field, line) in v.field_clones {
                if ports.contains(&field) {
                    out.push(at_line(ws, "DCA-RS-009", method.module, &format!("{name}::{}", method.name), line, format!(
                        "use case `{name}` clones the port in its field `{field}` in `{}`; an adapter is built once and shared - take a port that needs `&mut self` from the transaction's unit, and call one that answers through `&self` in place",
                        method.name
                    )));
                }
            }
            let mut seen = std::collections::BTreeSet::new();
            for (path, line) in v.built {
                if let Some(adapter) = built_adapter(ws, method.module, &path)
                    && seen.insert(adapter)
                {
                    out.push(at_line(ws, "DCA-RS-009", method.module, &format!("{name}::{}", method.name), line, format!(
                        "use case `{name}` builds `{}` in `{}`; an adapter is built once in the composition root and reaches the use case at construction or from its unit",
                        ws.decl_name(adapter),
                        method.name
                    )));
                }
            }
        }
    }
    out
}

// --- DCA-RS-010: one building block per module ----------------------------------------------------

/// The marker roles that make a trait a port.
const PORT_MARKS: &[&str] = &["InputPort", "OutputPort", "DomainGateway"];

/// A port as an impl or a supertrait names it: the trait and its type arguments. `None` for the
/// arguments matches any: a supertrait over the declaring trait's own parameter, or a marker's.
type PortKey = (String, Option<Vec<String>>);

/// One `impl <Port> for <Type>` of the workspace.
struct PortImpl {
    key: PortKey,
    target: Target,
    label: String,
    /// The building block's marker alone: it declares the role and implements nothing.
    marker: bool,
    module: usize,
    line: usize,
}

fn is_port(ws: &Workspace, t: &Target) -> bool {
    PORT_MARKS.iter().any(|r| target_has_role(ws, t, r))
}

fn trait_id(ws: &Workspace, t: &Target) -> String {
    match (ws.building_block(t), t) {
        (Some(bb), _) => bb,
        (None, Target::Decl(d)) => format!("#{d}"),
        (None, other) => ws.target_name(other),
    }
}

fn type_args(ws: &Workspace, m: usize, path: &syn::Path) -> Vec<String> {
    match path.segments.last().map(|s| &s.arguments) {
        Some(syn::PathArguments::AngleBracketed(a)) => a
            .args
            .iter()
            .filter_map(|a| match a {
                syn::GenericArgument::Type(t) => Some(type_key(ws, m, t)),
                _ => None,
            })
            .collect(),
        _ => vec![],
    }
}

fn covers(ancestor: &PortKey, key: &PortKey) -> bool {
    ancestor.0 == key.0 && (ancestor.1.is_none() || key.1.is_none() || ancestor.1 == key.1)
}

/// Every port `t` extends, transitively: the supertraits of a workspace trait, the roles a building
/// block implies.
fn extended(ws: &Workspace, t: &Target, seen: &mut BTreeSet<String>, out: &mut Vec<PortKey>) {
    if let Some(bb) = ws.building_block(t) {
        for (_, parents) in ROLES.iter().filter(|(n, _)| *n == bb) {
            for p in *parents {
                out.push((p.to_string(), None));
                if let Some((_, grand)) = ROLES.iter().find(|(n, _)| n == p) {
                    out.extend(grand.iter().map(|g| (g.to_string(), None)));
                }
            }
        }
        return;
    }
    let Target::Decl(d) = t else { return };
    let syn::Item::Trait(item) = ws.item(*d) else {
        return;
    };
    if !seen.insert(trait_id(ws, t)) {
        return;
    }
    let m = ws.decls[*d].module;
    let generics: BTreeSet<String> = item
        .generics
        .type_params()
        .map(|p| p.ident.to_string())
        .collect();
    for b in &item.supertraits {
        let syn::TypeParamBound::Trait(tb) = b else {
            continue;
        };
        let Some(parent) = ws.resolve_path(m, &tb.path) else {
            continue;
        };
        let args = type_args(ws, m, &tb.path);
        let open = args.iter().any(|a| generics.contains(a));
        out.push((trait_id(ws, &parent), (!open).then_some(args)));
        extended(ws, &parent, seen, out);
    }
}

fn port_impl(ws: &Workspace, imp: &ImplInfo) -> Option<PortImpl> {
    let target = imp.trait_target.as_ref()?;
    if !is_port(ws, target) {
        return None;
    }
    let syn::Item::Impl(item) = &ws.modules[imp.module].items[imp.item] else {
        return None;
    };
    let (_, path, _) = item.trait_.as_ref()?;
    let label = path
        .segments
        .last()?
        .to_token_stream()
        .to_string()
        .replace(" < ", "<")
        .replace("< ", "<")
        .replace(" <", "<")
        .replace(" >", ">")
        .replace(" ,", ",");
    // An impl over its own parameter (`impl<Q> UseCase<Q> for Decorator`) stands for every
    // argument.
    let args = type_args(ws, imp.module, path);
    let open = args
        .iter()
        .any(|a| item.generics.type_params().any(|p| p.ident == a.as_str()));
    Some(PortImpl {
        key: (trait_id(ws, target), (!open).then_some(args)),
        target: target.clone(),
        label,
        marker: ws
            .building_block(target)
            .is_some_and(|bb| PORT_MARKS.contains(&bb.as_str())),
        module: imp.module,
        line: item.impl_token.span.start().line,
    })
}

/// A building block found in a file.
struct Block {
    line: usize,
    what: String,
}

#[derive(Default)]
struct Blocks(BTreeMap<PathBuf, Vec<Block>>);

impl Blocks {
    fn add(&mut self, ws: &Workspace, module: usize, line: usize, what: String) {
        self.0
            .entry(ws.modules[module].file.clone())
            .or_default()
            .push(Block { line, what });
    }
}

fn selected(ws: &Workspace, m: usize) -> bool {
    let c = &ws.crates[ws.modules[m].krate];
    c.package != ws.config.building_blocks && c.layer.is_some()
}

/// The use cases and the declared ports. An input-port trait stands with a use case of its file,
/// one each.
fn declared_blocks(ws: &Workspace, use_cases: &BTreeSet<usize>, out: &mut Blocks) {
    let mut cases: BTreeMap<PathBuf, Vec<usize>> = BTreeMap::new();
    for &d in use_cases {
        let m = ws.decls[d].module;
        cases.entry(ws.modules[m].file.clone()).or_default().push(d);
        let what = format!("use case `{}`", ws.decl_name(d));
        out.add(ws, m, ws.decls[d].line, what);
    }
    let mut inputs: BTreeMap<PathBuf, Vec<usize>> = BTreeMap::new();
    for d in ws
        .trait_decls()
        .filter(|d| selected(ws, ws.decls[*d].module))
    {
        if ws.has_role(d, "OutputPort") || ws.has_role(d, "DomainGateway") {
            let what = format!("port `{}`", ws.decl_name(d));
            out.add(ws, ws.decls[d].module, ws.decls[d].line, what);
        } else if ws.has_role(d, "InputPort") {
            let file = ws.modules[ws.decls[d].module].file.clone();
            inputs.entry(file).or_default().push(d);
        }
    }
    for (file, mut ports) in inputs {
        let mut free = cases.get(&file).cloned().unwrap_or_default();
        // First the ports a use case implements by name, then one for each use case left.
        ports.retain(|p| {
            let own = free
                .iter()
                .position(|c| ws.implements[*c].contains(&Target::Decl(*p)));
            own.map(|i| free.remove(i)).is_none()
        });
        for p in ports.into_iter().skip(free.len()) {
            let what = format!("input port `{}`", ws.decl_name(p));
            out.add(ws, ws.decls[p].module, ws.decls[p].line, what);
        }
    }
}

/// The adapters: per file, each type once for each port trait it implements there, whatever the
/// type arguments. A port and the ports it
/// extends are one (`Things: Repository<Thing>` with its `Repository<Thing>` impl).
fn adapter_blocks(ws: &Workspace, use_cases: &BTreeSet<usize>, out: &mut Blocks) {
    let mut by_type: BTreeMap<usize, Vec<PortImpl>> = BTreeMap::new();
    for imp in &ws.impls {
        let Some(d) = imp.self_decl else { continue };
        if !matches!(ws.decls[d].kind, DeclKind::Struct | DeclKind::Enum)
            || ws.is_building_block_decl(d)
            || !selected(ws, imp.module)
        {
            continue;
        }
        let input_only = imp.trait_target.as_ref().is_some_and(|t| {
            !target_has_role(ws, t, "OutputPort") && !target_has_role(ws, t, "DomainGateway")
        });
        if input_only && use_cases.contains(&d) {
            continue;
        }
        if let Some(p) = port_impl(ws, imp) {
            by_type.entry(d).or_default().push(p);
        }
    }
    for (d, impls) in by_type {
        let above: Vec<Vec<PortKey>> = impls
            .iter()
            .map(|p| {
                let mut keys = vec![];
                extended(ws, &p.target, &mut BTreeSet::new(), &mut keys);
                keys
            })
            .collect();
        let covering = |i: usize| -> Vec<usize> {
            (0..impls.len())
                .filter(|&j| above[j].iter().any(|a| covers(a, &impls[i].key)))
                .collect()
        };
        let maximal: Vec<bool> = (0..impls.len()).map(|i| covering(i).is_empty()).collect();
        // Keyed by the port trait without its arguments: `Publisher<A>` and `Publisher<B>` are one
        // port's adapter.
        let mut here: BTreeMap<(PathBuf, &str), (usize, usize, String)> = BTreeMap::new();
        for (_, p) in impls.iter().enumerate().filter(|(i, _)| maximal[*i]) {
            let file = ws.modules[p.module].file.clone();
            let found =
                here.entry((file, p.key.0.as_str()))
                    .or_insert((p.module, p.line, p.label.clone()));
            // Named without arguments once the file holds it for several.
            if found.2 != p.label {
                found.2 = found.2.split('<').next().unwrap_or_default().to_string();
            }
        }
        for (i, p) in impls.iter().enumerate() {
            if maximal[i] || p.marker {
                continue;
            }
            let file = ws.modules[p.module].file.clone();
            let ports: Vec<usize> = covering(i).into_iter().filter(|&j| maximal[j]).collect();
            if ports
                .iter()
                .any(|&j| here.contains_key(&(file.clone(), impls[j].key.0.as_str())))
            {
                continue;
            }
            if let Some(&j) = ports.first() {
                here.insert(
                    (file, impls[j].key.0.as_str()),
                    (p.module, p.line, impls[j].label.clone()),
                );
            }
        }
        for (module, line, label) in here.into_values() {
            let what = format!("`{}` as `{label}`", ws.decl_name(d));
            out.add(ws, module, line, what);
        }
    }
}

/// DCA-RS-010: a file holds at most one building block - a use case, a declared port, or what
/// implements one port - and a crate's entry file holds none. Aggregates are DCA-TAC-028..034's.
pub(super) fn rs_010(ws: &Workspace) -> Vec<Violation> {
    let use_cases: BTreeSet<usize> = ws
        .types_with_role("InputPort")
        .filter(|&d| {
            ws.layer_of_decl(d) == Some(Layer::Application) && !ws.is_building_block_decl(d)
        })
        .collect();
    let mut blocks = Blocks::default();
    declared_blocks(ws, &use_cases, &mut blocks);
    adapter_blocks(ws, &use_cases, &mut blocks);
    let entries: BTreeSet<PathBuf> = ws
        .crates
        .iter()
        .filter_map(|c| c.root)
        .map(|m| ws.modules[m].file.clone())
        .collect();
    let mut out = vec![];
    for (file, mut found) in blocks.0 {
        let entry = entries.contains(&file);
        if found.len() < 2 && !entry {
            continue;
        }
        found.sort_by(|a, b| a.line.cmp(&b.line).then(a.what.cmp(&b.what)));
        // The module the file is: the outermost of those read from it.
        let Some(module) = (0..ws.modules.len()).find(|&m| ws.modules[m].file == file) else {
            continue;
        };
        let list = found
            .iter()
            .map(|b| format!("{} (line {})", b.what, b.line))
            .collect::<Vec<_>>()
            .join(", ");
        let count = match found.len() {
            1 => "1 building block".to_string(),
            n => format!("{n} building blocks"),
        };
        let remedy = if entry {
            "an entry file declares and re-exports modules only; move each into a module of its own"
        } else {
            "a module holds one, with the small types only it owns"
        };
        out.push(at_line(
            ws,
            "DCA-RS-010",
            module,
            "",
            found[0].line,
            format!("{count} in this file: {list}; {remedy}"),
        ));
    }
    out
}

// --- DCA-RS-011 and DCA-RS-012: a store records and is read ---------------------------------------

/// The store traits of the project, each with the methods it declares and inherits from the
/// workspace traits it extends, the trait that declares each.
fn store_ports(ws: &Workspace) -> Vec<(usize, Vec<MethodRef<'_>>)> {
    ws.traits_with_role("Store")
        .filter(|&p| !ws.is_building_block_decl(p))
        .map(|p| {
            let mut seen = BTreeSet::new();
            let mut queue = vec![p];
            let mut methods = vec![];
            while let Some(t) = queue.pop() {
                if !seen.insert(t) {
                    continue;
                }
                methods.extend(ws.trait_methods(t));
                let syn::Item::Trait(item) = ws.item(t) else {
                    continue;
                };
                for bound in &item.supertraits {
                    if let syn::TypeParamBound::Trait(b) = bound
                        && let Some(Target::Decl(s)) = ws.resolve_path(ws.decls[t].module, &b.path)
                        && !ws.is_building_block_decl(s)
                    {
                        queue.push(s);
                    }
                }
            }
            (p, methods)
        })
        .collect()
}

/// The structs and enums of the project a type names, type aliases followed.
fn named_types(
    ws: &Workspace,
    m: usize,
    ty: &syn::Type,
    generics: &[&syn::Generics],
    seen: &mut BTreeSet<usize>,
) -> BTreeSet<usize> {
    let mut out = BTreeSet::new();
    for d in ws.type_decls_in(m, ty, generics) {
        match ws.decls[d].kind {
            DeclKind::Struct | DeclKind::Enum if !ws.is_building_block_decl(d) => {
                out.insert(d);
            }
            DeclKind::TypeAlias if seen.insert(d) => {
                if let syn::Item::Type(alias) = ws.item(d) {
                    let module = ws.decls[d].module;
                    out.extend(named_types(ws, module, &alias.ty, &[&alias.generics], seen));
                }
            }
            _ => {}
        }
    }
    out
}

fn type_arguments(segment: &syn::PathSegment) -> Vec<&syn::Type> {
    match &segment.arguments {
        syn::PathArguments::AngleBracketed(a) => a
            .args
            .iter()
            .filter_map(|a| match a {
                syn::GenericArgument::Type(t) => Some(t),
                _ => None,
            })
            .collect(),
        _ => vec![],
    }
}

/// What a future named by these bounds answers: the `Output` of `Future<Output = ..>`.
fn future_output<'a>(
    bounds: impl IntoIterator<Item = &'a syn::TypeParamBound>,
) -> Option<&'a syn::Type> {
    bounds.into_iter().find_map(|b| {
        let syn::TypeParamBound::Trait(t) = b else {
            return None;
        };
        let syn::PathArguments::AngleBracketed(a) = &t.path.segments.last()?.arguments else {
            return None;
        };
        a.args.iter().find_map(|a| match a {
            syn::GenericArgument::AssocType(at) if at.ident == "Output" => Some(&at.ty),
            _ => None,
        })
    })
}

/// The values a signature's type hands over one at a time: through futures, `Result`'s success
/// side, `Option`, smart pointers, references and tuples. A collection hands over no one value.
/// `None` in the list stands for the unit type.
fn single_values<'a>(ty: &'a syn::Type, out: &mut Vec<Option<&'a syn::Type>>) {
    match ty {
        syn::Type::Reference(r) => single_values(&r.elem, out),
        syn::Type::Paren(p) => single_values(&p.elem, out),
        syn::Type::Tuple(t) if t.elems.is_empty() => out.push(None),
        syn::Type::Tuple(t) => t.elems.iter().for_each(|e| single_values(e, out)),
        syn::Type::ImplTrait(i) => match future_output(&i.bounds) {
            Some(output) => single_values(output, out),
            None => out.push(Some(ty)),
        },
        syn::Type::TraitObject(o) => match future_output(&o.bounds) {
            Some(output) => single_values(output, out),
            None => out.push(Some(ty)),
        },
        syn::Type::Path(p) => {
            let Some(last) = p.path.segments.last() else {
                return;
            };
            let args = type_arguments(last);
            match (last.ident.to_string().as_str(), args.first()) {
                (
                    "Result" | "Option" | "Box" | "Arc" | "Rc" | "Pin" | "BoxFuture"
                    | "ScopedBoxFuture",
                    Some(inner),
                ) => single_values(inner, out),
                _ => out.push(Some(ty)),
            }
        }
        _ => out.push(Some(ty)),
    }
}

fn success_values(m: &MethodRef<'_>) -> Vec<Option<syn::Type>> {
    let syn::ReturnType::Type(_, ty) = &m.sig.output else {
        return vec![None];
    };
    let mut out = vec![];
    single_values(ty, &mut out);
    out.into_iter().map(Option::<&syn::Type>::cloned).collect()
}

/// The value a type is, when it is one struct or enum of the project that a store could keep as a
/// state: no identity, no event, no failure.
fn state_value(ws: &Workspace, m: usize, ty: &syn::Type) -> Option<usize> {
    let syn::Type::Path(p) = ty else {
        return None;
    };
    let d = match ws.resolve_path(m, &p.path)? {
        Target::Decl(d) => d,
        _ => return None,
    };
    (matches!(ws.decls[d].kind, DeclKind::Struct | DeclKind::Enum)
        && !ws.is_building_block_decl(d)
        && !["Id", "DomainEvent", "IntegrationEvent", "PortFailure"]
            .iter()
            .any(|r| ws.has_role(d, r)))
    .then_some(d)
}

/// A failure that states a refusal of the model or the project: not the failure of a port.
fn refusing_failure(ws: &Workspace, d: usize) -> bool {
    !ws.has_role(d, "PortFailure")
        && (ws.has_role(d, "DomainFailure")
            || (ws.layer_of_decl(d) == Some(Layer::Domain) && super::errors::is_error_type(ws, d)))
}

/// An enum one of whose variants carries a value with the Refusal role.
fn carries_refusal(ws: &Workspace, d: usize) -> bool {
    matches!(ws.item(d), syn::Item::Enum(_))
        && field_targets(ws, d)
            .iter()
            .any(|(_, targets)| targets.iter().any(|t| target_has_role(ws, t, "Refusal")))
}

/// The types on the `Err` side of every `Result` a type names, a project's alias of `Result`
/// followed.
fn error_side(
    ws: &Workspace,
    m: usize,
    ty: &syn::Type,
    generics: &[&syn::Generics],
    seen: &mut BTreeSet<usize>,
) -> BTreeSet<usize> {
    struct Errors<'a>(Vec<&'a syn::Type>, Vec<&'a syn::Path>);
    impl<'ast> syn::visit::Visit<'ast> for Errors<'ast> {
        fn visit_type_path(&mut self, p: &'ast syn::TypePath) {
            if let Some(last) = p.path.segments.last() {
                if last.ident == "Result"
                    && let Some(e) = type_arguments(last).get(1)
                {
                    self.0.push(e);
                }
                self.1.push(&p.path);
            }
            syn::visit::visit_type_path(self, p);
        }
    }
    let mut found = Errors(vec![], vec![]);
    syn::visit::Visit::visit_type(&mut found, ty);
    let mut out = BTreeSet::new();
    for e in found.0 {
        out.extend(named_types(ws, m, e, generics, &mut BTreeSet::new()));
    }
    for path in found.1 {
        if let Some(Target::Decl(d)) = ws.resolve_path(m, path)
            && seen.insert(d)
            && let syn::Item::Type(alias) = ws.item(d)
        {
            let module = ws.decls[d].module;
            out.extend(error_side(ws, module, &alias.ty, &[&alias.generics], seen));
        }
    }
    out
}

/// Whether a method only asks: through `&self`, with no argument, for something other than the value
/// itself or nothing. Its failure says what is kept cannot be read, not that a change is refused.
fn is_plain_query(ws: &Workspace, m: &MethodRef<'_>, d: usize) -> bool {
    m.params().is_empty()
        && m.sig
            .receiver()
            .is_some_and(|r| r.reference.is_some() && r.mutability.is_none())
        && success_values(m).iter().all(|v| {
            v.as_ref().is_some_and(|t| {
                !matches!(t, syn::Type::Path(p) if p.path.is_ident("Self"))
                    && !named_types(ws, m.module, t, &m.generics(), &mut BTreeSet::new())
                        .contains(&d)
            })
        })
}

/// The refusal a method answers, if it answers one.
fn refusal_of(ws: &Workspace, m: &MethodRef<'_>) -> Option<usize> {
    let syn::ReturnType::Type(_, ty) = &m.sig.output else {
        return None;
    };
    let generics = m.generics();
    let errors = error_side(ws, m.module, ty, &generics, &mut BTreeSet::new());
    if let Some(d) = errors.iter().find(|d| refusing_failure(ws, **d)) {
        return Some(*d);
    }
    let named = named_types(ws, m.module, ty, &generics, &mut BTreeSet::new());
    if let Some(d) = named
        .iter()
        .find(|d| ws.has_role(**d, "Refusal") || carries_refusal(ws, **d))
    {
        return Some(*d);
    }
    // A failure answered as a value to an argument is a verdict on it; a parameterless one is a
    // failure the type keeps.
    // A borrowed failure is a kept one as well.
    if m.params().is_empty() || ty.to_token_stream().to_string().contains('&') {
        return None;
    }
    let mut values = vec![];
    single_values(ty, &mut values);
    values
        .into_iter()
        .flatten()
        .flat_map(|t| named_types(ws, m.module, t, &generics, &mut BTreeSet::new()))
        .find(|d| refusing_failure(ws, *d))
}

/// DCA-RS-011: a type a store hands out has no method that judges a change.
pub(super) fn rs_011(ws: &Workspace) -> Vec<Violation> {
    let mut handed_out: BTreeMap<usize, BTreeSet<String>> = BTreeMap::new();
    for (port, methods) in store_ports(ws) {
        for m in methods {
            let syn::ReturnType::Type(_, ty) = &m.sig.output else {
                continue;
            };
            for d in named_types(ws, m.module, ty, &m.generics(), &mut BTreeSet::new()) {
                if !ws.has_role(d, "PortFailure") {
                    handed_out
                        .entry(d)
                        .or_default()
                        .insert(format!("`{}`", ws.decl_name(port)));
                }
            }
        }
    }
    let mut out = vec![];
    for (d, ports) in handed_out {
        let ports = ports.into_iter().collect::<Vec<_>>().join(", ");
        for m in own_methods(ws, d, true) {
            if !(m.public && m.has_receiver()) || is_plain_query(ws, &m, d) {
                continue;
            }
            let Some(refusal) = refusal_of(ws, &m) else {
                continue;
            };
            let name = ws.decl_name(d);
            out.push(at_line(
                ws,
                "DCA-RS-011",
                m.module,
                &format!("{name}::{}", m.name),
                m.line,
                format!(
                    "store {ports} hands out `{name}`, whose `{}` answers `{}` - what refuses a change is an aggregate: give it a root and a repository, or leave the store data that only answers questions",
                    m.name,
                    ws.decl_name(refusal)
                ),
            ));
        }
    }
    out
}

/// DCA-RS-012: a store does not hand out one value and take it back.
pub(super) fn rs_012(ws: &Workspace) -> Vec<Violation> {
    let mut out = vec![];
    for (port, methods) in store_ports(ws) {
        let mut read: BTreeMap<usize, BTreeSet<&str>> = BTreeMap::new();
        for m in &methods {
            for ty in success_values(m).into_iter().flatten() {
                if let Some(d) = state_value(ws, m.module, &ty) {
                    read.entry(d).or_default().insert(&m.name);
                }
            }
        }
        for (d, readers) in read {
            let writers: Vec<&MethodRef<'_>> = methods
                .iter()
                .filter(|m| {
                    let takes = m.params().iter().any(|p| {
                        let mut values = vec![];
                        single_values(p, &mut values);
                        values
                            .into_iter()
                            .flatten()
                            .any(|t| state_value(ws, m.module, t) == Some(d))
                    });
                    takes
                        && success_values(m).iter().all(|v| {
                            v.as_ref()
                                .is_none_or(|t| state_value(ws, m.module, t) == Some(d))
                        })
                })
                .collect();
            let written: BTreeSet<&str> = writers.iter().map(|m| m.name.as_str()).collect();
            // A method that only takes a value and answers it is no load of what was kept.
            let loads: Vec<&str> = readers
                .iter()
                .copied()
                .filter(|r| !written.contains(r))
                .collect();
            let Some(first) = writers.first() else {
                continue;
            };
            if loads.is_empty() {
                continue;
            }
            let quoted = |names: &mut dyn Iterator<Item = &str>| {
                names
                    .map(|n| format!("`{n}`"))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            let port_name = ws.decl_name(port);
            out.push(at_line(
                ws,
                "DCA-RS-012",
                first.module,
                &format!("{port_name}::{}", first.name),
                first.line,
                format!(
                    "store `{port_name}` hands out `{}` ({}) and takes it back ({}) - a state loaded, changed and written back is an aggregate: give it a root and a repository",
                    ws.decl_name(d),
                    quoted(&mut loads.into_iter()),
                    quoted(&mut written.into_iter()),
                ),
            ));
        }
    }
    out
}
