//! Step 2.3a: the written type of a Python method call's receiver, read from one file. Only what
//! is written: an annotated parameter or variable, `self` in a method, a constructor call, a field
//! of a class of the same file. Which class a written name means is not decided here: the resolver
//! reads it at query time from the file's imports. Never inferred as a type checker would.
use crate::resolve::{ClassDecorator, ClassFacts, ClassWrites, Field, FieldCall, MethodFacts, Rebind, Returned};
use rustpython_ast::{self as ast, text_size::TextRange, Ranged, Visitor};
use std::collections::{BTreeMap, BTreeSet};

/// A receiver whose type is written: its span, the type as written (`T` or `m.T`) and the rule.
pub(crate) struct Typed {
    pub start: usize,
    pub end: usize,
    pub written: String,
    pub rule: &'static str,
    /// Step 2.3c: the call occurrences whose result binds the receiver (`x = f(..)`, `f(..).m()`,
    /// `self.x = f(..)`), by the span the extractor records for each call.
    pub calls: Vec<(usize, usize)>,
}

/// Step 2.3c: what one file says besides the typed receivers.
pub(crate) struct Read {
    pub typed: Vec<Typed>,
    pub classes: BTreeMap<String, ClassFacts>,
    /// A receiver `a.x` whose base has a written type but whose field is not of a class of this
    /// file: the base's written type, where it starts, and the field's name.
    pub field_receivers: BTreeMap<(usize, usize), (String, usize, String)>,
    /// What each written return names, by the span of the return annotation.
    pub returns: BTreeMap<(usize, usize), crate::resolve::Returned>,
    /// Step 2.4b: the receivers that are a `classmethod`'s first parameter (`cls.m()`).
    pub cls_receivers: BTreeSet<(usize, usize)>,
    /// Step 2.4b: what each function or method is, by where its declaration ends.
    pub methods: BTreeMap<usize, MethodFacts>,
}

/// Step 2.3c: the span the extractor records for a call: the whole call when the callee is an
/// attribute (`method_call_observed`), the callee otherwise (`call_observed`).
fn call_key(c: &ast::ExprCall, offset: usize) -> (usize, usize) {
    match c.func.as_ref() {
        ast::Expr::Attribute(_) => span(c.range, offset),
        f => span(f.range(), offset),
    }
}

/// What one binding of a name, or one write of a field, gives.
#[derive(Clone, Debug, PartialEq)]
enum Val {
    /// An annotation: the written type, and whether it is a parameter's.
    Ann(String, bool),
    /// `T(..)` or `m.T(..)`: the written callee.
    Call(String),
    /// The method's own receiver: the class.
    SelfOf(String),
    /// Step 2.4b: a `classmethod`'s first parameter; not a type the extractor records.
    Cls,
    None,
    /// Another name (`self.x = p`): read through the method's parameter annotations.
    Name(String),
    Unknown,
}

fn span(range: TextRange, offset: usize) -> (usize, usize) {
    (usize::from(range.start()) + offset, usize::from(range.end()) + offset)
}

fn is_none(e: &ast::Expr) -> bool {
    matches!(e, ast::Expr::Constant(c) if matches!(c.value, ast::Constant::None)) || matches!(e, ast::Expr::Name(n) if n.id.as_str() == "None")
}

/// A dotted name as written: `T`, `m.T`, `a.b.T`. None for anything else.
fn dotted(e: &ast::Expr) -> Option<String> {
    match e {
        ast::Expr::Name(n) => Some(n.id.to_string()),
        ast::Expr::Attribute(a) => Some(format!("{}.{}", dotted(&a.value)?, a.attr)),
        _ => None,
    }
}

/// The type an annotation names: `T`, `m.T`, `"T"`, `T | None`, `Optional[T]`, `Union[T, None]`,
/// `Annotated[T, ..]`. None for `None`, a union of two types, a collection or `type[T]`.
fn annotation(e: &ast::Expr) -> Option<String> {
    match e {
        ast::Expr::Name(n) if n.id.as_str() == "None" => None,
        ast::Expr::Name(_) | ast::Expr::Attribute(_) => dotted(e),
        ast::Expr::Constant(c) => match &c.value {
            ast::Constant::Str(text) => {
                use rustpython_parser::Parse;
                annotation(&ast::Expr::parse(text, "<annotation>").ok()?)
            }
            _ => None,
        },
        ast::Expr::BinOp(b) if matches!(b.op, ast::Operator::BitOr) => match (is_none(&b.left), is_none(&b.right)) {
            (false, true) => annotation(&b.left),
            (true, false) => annotation(&b.right),
            _ => None,
        },
        ast::Expr::Subscript(s) => {
            let outer = match s.value.as_ref() {
                ast::Expr::Name(n) => n.id.to_string(),
                ast::Expr::Attribute(a) => a.attr.to_string(),
                _ => return None,
            };
            match (outer.as_str(), s.slice.as_ref()) {
                ("Optional", slice) => annotation(slice),
                ("Annotated", ast::Expr::Tuple(t)) => t.elts.first().and_then(annotation),
                ("Union", ast::Expr::Tuple(t)) => {
                    let rest: Vec<&ast::Expr> = t.elts.iter().filter(|x| !is_none(x)).collect();
                    if rest.len() == 1 { annotation(rest[0]) } else { None }
                }
                _ => None,
            }
        }
        _ => None,
    }
}

fn value(e: &ast::Expr) -> Val {
    match e {
        _ if is_none(e) => Val::None,
        ast::Expr::Name(n) => Val::Name(n.id.to_string()),
        ast::Expr::Call(c) => dotted(&c.func).map_or(Val::Unknown, Val::Call),
        _ => Val::Unknown,
    }
}

/// The names a function binds in its own body (nested scopes apart), and what each binding gives;
/// `outer` are the names it declares `global` or `nonlocal`.
#[derive(Default)]
struct Binds {
    vals: BTreeMap<String, Vec<Val>>,
    outer: BTreeSet<String>,
    /// Step 2.3c: the spans of the calls assigned to each name.
    calls: BTreeMap<String, Vec<(usize, usize)>>,
    offset: usize,
}

impl Binds {
    fn add(&mut self, name: &str, v: Val) {
        self.vals.entry(name.to_owned()).or_default().push(v);
    }

    fn target(&mut self, t: &ast::Expr, v: Val) {
        match t {
            ast::Expr::Name(n) => self.add(&n.id, v),
            ast::Expr::Tuple(x) => x.elts.iter().for_each(|e| self.target(e, Val::Unknown)),
            ast::Expr::List(x) => x.elts.iter().for_each(|e| self.target(e, Val::Unknown)),
            ast::Expr::Starred(s) => self.target(&s.value, Val::Unknown),
            _ => {}
        }
    }

    fn collect(&mut self, body: &[ast::Stmt]) {
        for s in body {
            match s {
                ast::Stmt::Assign(a) => {
                    a.targets.iter().for_each(|t| self.target(t, value(&a.value)));
                    if let ast::Expr::Call(c) = a.value.as_ref() {
                        for t in &a.targets {
                            if let ast::Expr::Name(n) = t {
                                self.calls.entry(n.id.to_string()).or_default().push(call_key(c, self.offset));
                            }
                        }
                    }
                }
                ast::Stmt::AnnAssign(a) => self.target(&a.target, annotation(&a.annotation).map_or(Val::Unknown, |t| Val::Ann(t, false))),
                ast::Stmt::AugAssign(a) => self.target(&a.target, Val::Unknown),
                ast::Stmt::For(f) => {
                    self.target(&f.target, Val::Unknown);
                    self.collect(&f.body);
                    self.collect(&f.orelse);
                }
                ast::Stmt::AsyncFor(f) => {
                    self.target(&f.target, Val::Unknown);
                    self.collect(&f.body);
                    self.collect(&f.orelse);
                }
                ast::Stmt::While(w) => {
                    self.collect(&w.body);
                    self.collect(&w.orelse);
                }
                ast::Stmt::If(i) => {
                    self.collect(&i.body);
                    self.collect(&i.orelse);
                }
                ast::Stmt::With(w) => {
                    w.items.iter().filter_map(|i| i.optional_vars.as_deref()).for_each(|t| self.target(t, Val::Unknown));
                    self.collect(&w.body);
                }
                ast::Stmt::AsyncWith(w) => {
                    w.items.iter().filter_map(|i| i.optional_vars.as_deref()).for_each(|t| self.target(t, Val::Unknown));
                    self.collect(&w.body);
                }
                ast::Stmt::Try(t) => self.handlers(&t.body, &t.handlers, &t.orelse, &t.finalbody),
                ast::Stmt::TryStar(t) => self.handlers(&t.body, &t.handlers, &t.orelse, &t.finalbody),
                ast::Stmt::Match(m) => {
                    // A name captured by a case is not read: every case's body is, and the names
                    // its patterns capture lose their type.
                    for case in &m.cases {
                        let mut captured = Captures::default();
                        captured.visit_pattern(case.pattern.clone());
                        captured.0.iter().for_each(|n| self.add(n, Val::Unknown));
                        self.collect(&case.body);
                    }
                }
                ast::Stmt::Import(i) => i.names.iter().for_each(|a| {
                    let bound = a.asname.as_ref().map_or_else(|| a.name.split('.').next().unwrap_or_default().to_owned(), |x| x.to_string());
                    self.add(&bound, Val::Unknown)
                }),
                ast::Stmt::ImportFrom(i) => i.names.iter().for_each(|a| self.add(a.asname.as_ref().unwrap_or(&a.name), Val::Unknown)),
                ast::Stmt::Global(g) => self.outer.extend(g.names.iter().map(|n| n.to_string())),
                ast::Stmt::Nonlocal(g) => self.outer.extend(g.names.iter().map(|n| n.to_string())),
                ast::Stmt::FunctionDef(f) => self.add(&f.name, Val::Unknown),
                ast::Stmt::AsyncFunctionDef(f) => self.add(&f.name, Val::Unknown),
                ast::Stmt::ClassDef(c) => self.add(&c.name, Val::Unknown),
                ast::Stmt::Delete(d) => d.targets.iter().for_each(|t| self.target(t, Val::Unknown)),
                _ => {}
            }
        }
    }

    fn handlers(&mut self, body: &[ast::Stmt], handlers: &[ast::ExceptHandler], orelse: &[ast::Stmt], finalbody: &[ast::Stmt]) {
        self.collect(body);
        for h in handlers {
            let ast::ExceptHandler::ExceptHandler(h) = h;
            if let Some(n) = &h.name {
                self.add(n, Val::Unknown);
            }
            self.collect(&h.body);
        }
        self.collect(orelse);
        self.collect(finalbody);
    }
}

/// Names a `case` pattern captures.
#[derive(Default)]
struct Captures(Vec<String>);

impl Visitor for Captures {
    fn visit_pattern_match_as(&mut self, node: ast::PatternMatchAs) {
        if let Some(n) = &node.name {
            self.0.push(n.to_string());
        }
        self.generic_visit_pattern_match_as(node);
    }
    fn visit_pattern_match_star(&mut self, node: ast::PatternMatchStar) {
        if let Some(n) = &node.name {
            self.0.push(n.to_string());
        }
    }
    fn visit_pattern_match_mapping(&mut self, node: ast::PatternMatchMapping) {
        if let Some(n) = &node.rest {
            self.0.push(n.to_string());
        }
        self.generic_visit_pattern_match_mapping(node);
    }
}

/// What a set of bindings gives, and by which rule: an annotation wins (a parameter's is
/// `parameter`); otherwise every binding must agree (`None` does not count).
fn settle(vals: &[Val]) -> Option<(Val, &'static str)> {
    let anns: Vec<&Val> = vals.iter().filter(|v| matches!(v, Val::Ann(..))).collect();
    if let Some(first) = anns.first() {
        let same = anns.iter().all(|a| matches!((a, first), (Val::Ann(x, _), Val::Ann(y, _)) if x == y));
        let rule = if matches!(first, Val::Ann(_, true)) { "parameter" } else { "annotation" };
        return same.then(|| ((*first).clone(), rule));
    }
    let rest: Vec<&Val> = vals.iter().filter(|v| !matches!(v, Val::None)).collect();
    let first = *rest.first()?;
    if !rest.iter().all(|v| *v == first) {
        return None;
    }
    match first {
        Val::Call(_) => Some((first.clone(), "constructor")),
        Val::SelfOf(_) => Some((first.clone(), "self")),
        _ => None,
    }
}

/// The fields of the classes of this file, by class name: what each write gives.
/// Step 2.3c: and the spans of the calls written to each field in `__init__`.
#[derive(Default)]
struct Fields(BTreeMap<String, BTreeMap<String, Vec<Val>>>, BTreeMap<String, BTreeMap<String, Vec<(usize, usize)>>>, usize);

impl Fields {
    fn read(&mut self, suite: &[ast::Stmt], classes: &mut BTreeMap<String, ClassFacts>, scope: &str) {
        for s in suite {
            let ast::Stmt::ClassDef(c) = s else { continue };
            let qualified = if scope.is_empty() { c.name.to_string() } else { format!("{scope}.{}", c.name) };
            let last = |e: &ast::Expr| match e {
                ast::Expr::Name(n) => Some(n.id.to_string()),
                ast::Expr::Attribute(a) => Some(a.attr.to_string()),
                ast::Expr::Subscript(s) => match s.value.as_ref() {
                    ast::Expr::Name(n) => Some(n.id.to_string()),
                    ast::Expr::Attribute(a) => Some(a.attr.to_string()),
                    _ => None,
                },
                _ => None,
            };
            let offset = self.2;
            let facts = classes.entry(qualified.clone()).or_default();
            // Step 2.4b: the bases as written, where the header is, and the names the class or its
            // instances bind to anything that is not a method. Two classes of one name: not read.
            facts.repeated |= facts.at.is_some();
            facts.at = Some(span(c.range, offset).0);
            for base in &c.bases {
                let inner = match base {
                    ast::Expr::Subscript(s) => s.value.as_ref(),
                    b => b,
                };
                match dotted(inner) {
                    Some(name) if name == "object" => {}
                    written => facts.bases.push(written),
                }
            }
            facts.dynamic |= !c.decorator_list.is_empty() || !c.keywords.is_empty();
            let mut names = Binds::default();
            for item in &c.body {
                if !matches!(item, ast::Stmt::FunctionDef(_) | ast::Stmt::AsyncFunctionDef(_)) {
                    names.collect(std::slice::from_ref(item));
                }
            }
            facts.names.extend(names.vals.into_keys());
            let mut stores = Stores::default();
            for item in &c.body {
                if matches!(item, ast::Stmt::FunctionDef(_) | ast::Stmt::AsyncFunctionDef(_)) {
                    stores.visit_stmt(item.clone());
                }
            }
            facts.stored.extend(stores.0);
            // Step 5i: what its body, its methods and its header do to its names.
            let mut writes = Writes { offset, out: (*facts.writes).clone(), method: false, aliases: BTreeMap::new() };
            writes.header(&c.decorator_list, &c.keywords);
            c.body.iter().for_each(|s| writes.visit_stmt(s.clone()));
            facts.writes = std::sync::Arc::new(writes.out);
            facts.based |= c.bases.iter().any(|b| last(b).as_deref() != Some("object"));
            facts.protocol |= c.bases.iter().any(|b| last(b).as_deref() == Some("Protocol"));
            let writes = self.0.entry(c.name.to_string()).or_default();
            let calls = self.1.entry(c.name.to_string()).or_default();
            for item in &c.body {
                match item {
                    ast::Stmt::AnnAssign(a) => {
                        let classvar = matches!(a.annotation.as_ref(), ast::Expr::Subscript(s) if matches!(s.value.as_ref(), ast::Expr::Name(n) if n.id.as_str() == "ClassVar"));
                        if let (ast::Expr::Name(n), Some(t), false) = (a.target.as_ref(), annotation(&a.annotation), classvar) {
                            writes.entry(n.id.to_string()).or_default().push(Val::Ann(t, false));
                        }
                    }
                    ast::Stmt::FunctionDef(f) => {
                        facts.getattr |= matches!(f.name.as_str(), "__getattr__" | "__getattribute__");
                        method_writes(&f.name, &f.args, &f.body, writes, calls, offset);
                    }
                    ast::Stmt::AsyncFunctionDef(f) => method_writes(&f.name, &f.args, &f.body, writes, calls, offset),
                    _ => {}
                }
            }
            // Step 2.3c: each field's written type, read by a receiver `a.x` of another file.
            for (field, vals) in writes.iter() {
                if let Some((Val::Ann(t, _) | Val::Call(t), _)) = settle(vals) {
                    facts.fields.insert(field.clone(), t);
                }
            }
            self.read(&c.body, classes, &qualified);
        }
    }
}

/// The writes of `self.<field>` in one method. Only `__init__` gives a type by a constructor or
/// by a parameter; any other write in another method, except `None`, takes the type away.
fn method_writes(
    name: &str,
    args: &ast::Arguments,
    body: &[ast::Stmt],
    writes: &mut BTreeMap<String, Vec<Val>>,
    calls: &mut BTreeMap<String, Vec<(usize, usize)>>,
    offset: usize,
) {
    let params: BTreeMap<String, String> = args
        .posonlyargs
        .iter()
        .chain(&args.args)
        .chain(&args.kwonlyargs)
        .filter_map(|a| Some((a.def.arg.to_string(), annotation(a.def.annotation.as_deref()?)?)))
        .collect();
    let field = |e: &ast::Expr| match e {
        ast::Expr::Attribute(a) if matches!(a.value.as_ref(), ast::Expr::Name(n) if n.id.as_str() == "self") => Some(a.attr.to_string()),
        _ => None,
    };
    let mut stack: Vec<&ast::Stmt> = body.iter().collect();
    while let Some(s) = stack.pop() {
        match s {
            ast::Stmt::Assign(a) => {
                for t in &a.targets {
                    let Some(f) = field(t) else { continue };
                    let v = match (name, value(&a.value)) {
                        (_, Val::None) => Val::None,
                        ("__init__", Val::Name(p)) => params.get(&p).map_or(Val::Unknown, |t| Val::Ann(t.clone(), false)),
                        ("__init__", v @ Val::Call(_)) => v,
                        _ => Val::Unknown,
                    };
                    if let (Val::Call(_), ast::Expr::Call(c)) = (&v, a.value.as_ref()) {
                        calls.entry(f.clone()).or_default().push(call_key(c, offset));
                    }
                    writes.entry(f).or_default().push(v);
                }
            }
            ast::Stmt::AnnAssign(a) => {
                if let (Some(f), Some(t)) = (field(&a.target), annotation(&a.annotation)) {
                    writes.entry(f).or_default().push(Val::Ann(t, false));
                }
            }
            ast::Stmt::AugAssign(a) => {
                if let Some(f) = field(&a.target) {
                    writes.entry(f).or_default().push(Val::Unknown);
                }
            }
            ast::Stmt::If(i) => stack.extend(i.body.iter().chain(&i.orelse)),
            ast::Stmt::For(f) => stack.extend(f.body.iter().chain(&f.orelse)),
            ast::Stmt::While(f) => stack.extend(f.body.iter().chain(&f.orelse)),
            ast::Stmt::With(f) => stack.extend(f.body.iter()),
            ast::Stmt::Try(t) => {
                stack.extend(t.body.iter().chain(&t.orelse).chain(&t.finalbody));
                for h in &t.handlers {
                    let ast::ExceptHandler::ExceptHandler(h) = h;
                    stack.extend(h.body.iter());
                }
            }
            _ => {}
        }
    }
}

/// Step 2.4b: the attributes written through `self` or `cls`.
#[derive(Default)]
struct Stores(BTreeSet<String>);

impl Visitor for Stores {
    fn visit_expr_attribute(&mut self, node: ast::ExprAttribute) {
        if matches!(node.ctx, ast::ExprContext::Store) && matches!(node.value.as_ref(), ast::Expr::Name(n) if matches!(n.id.as_str(), "self" | "cls")) {
            self.0.insert(node.attr.to_string());
        }
        self.generic_visit_expr_attribute(node);
    }
}

/// Step 5i: what a class does to its own names (`ClassWrites`): in its body, and, in its methods, through
/// `self` and `cls`. The body of `if TYPE_CHECKING:` is not read: it never runs.
struct Writes {
    offset: usize,
    out: ClassWrites,
    /// Inside a method (or a function in it).
    method: bool,
    /// The names the value of each name of the body reads, also by another of them (`_orig = m`; RD-322).
    aliases: BTreeMap<String, BTreeSet<String>>,
}

/// Step 5i: the names an expression reads, by themselves (`m`) or as an attribute (`Base.m`).
#[derive(Default)]
struct Reads(BTreeSet<String>);

impl Visitor for Reads {
    fn visit_expr_name(&mut self, node: ast::ExprName) {
        self.0.insert(node.id.to_string());
    }
    fn visit_expr_attribute(&mut self, node: ast::ExprAttribute) {
        self.0.insert(node.attr.to_string());
        self.generic_visit_expr_attribute(node);
    }
    // The generic visitor stops at these.
    fn visit_keyword(&mut self, node: ast::Keyword) {
        self.visit_expr(node.value);
    }
    fn visit_comprehension(&mut self, node: ast::Comprehension) {
        self.visit_expr(node.iter);
        node.ifs.into_iter().for_each(|i| self.visit_expr(i));
    }
}

fn reads(e: &ast::Expr) -> BTreeSet<String> {
    let mut found = Reads::default();
    found.visit_expr(e.clone());
    found.0
}

/// Step 5i (RD-322): the words written in the value of `__slots__`; of a `dict`, only its keys.
struct Words<'a>(&'a mut BTreeSet<String>);

impl Visitor for Words<'_> {
    fn visit_expr_constant(&mut self, node: ast::ExprConstant) {
        if let ast::Constant::Str(text) = node.value {
            self.0.extend(text.split_whitespace().map(str::to_owned));
        }
    }
    fn visit_expr_dict(&mut self, node: ast::ExprDict) {
        node.keys.into_iter().flatten().for_each(|k| self.visit_expr(k));
    }
}

/// Step 5i (RD-304): `f(<itself>, ..)`, or `f(<constants>)(<itself>)`: `f` as written, and whether it is called
/// first. Which function `f` is, the resolver says.
fn wrapper(value: &ast::Expr, itself: impl Fn(&ast::Expr) -> bool) -> Option<(String, bool)> {
    let ast::Expr::Call(call) = value else { return None };
    call.args.first().filter(|a| itself(a))?;
    let constant = |e: &ast::Expr| matches!(e, ast::Expr::Constant(_));
    match call.func.as_ref() {
        ast::Expr::Call(f) if f.args.iter().all(constant) && f.keywords.iter().all(|k| constant(&k.value)) => Some((dotted(&f.func)?, true)),
        f => Some((dotted(f)?, false)),
    }
}

/// Step 5i (RD-305): an annotation's outer name, as written: `ClassVar` of `ClassVar[T]`, also in a string.
fn outer_name(e: &ast::Expr) -> Option<String> {
    match e {
        ast::Expr::Constant(c) => match &c.value {
            ast::Constant::Str(text) => {
                use rustpython_parser::Parse;
                outer_name(&ast::Expr::parse(text, "<annotation>").ok()?)
            }
            _ => None,
        },
        ast::Expr::Subscript(s) => dotted(&s.value),
        e => dotted(e),
    }
}

fn is_false(e: &ast::Expr) -> bool {
    matches!(e, ast::Expr::Constant(c) if c.value == ast::Constant::Bool(false))
}

impl Writes {
    fn at(&self, range: TextRange) -> usize {
        span(range, self.offset).0
    }

    fn header(&mut self, decorators: &[ast::Expr], keywords: &[ast::Keyword]) {
        for d in decorators {
            let (written, no_init, slots) = match d {
                ast::Expr::Call(c) => {
                    let slots = c.keywords.iter().any(|k| k.arg.as_deref().is_none_or(|a| a == "slots") && !is_false(&k.value));
                    (dotted(&c.func), c.keywords.iter().any(|k| k.arg.as_deref() == Some("init") && is_false(&k.value)), slots)
                }
                d => (dotted(d), false, false),
            };
            self.out.decorators.push(ClassDecorator { written, at: self.at(d.range()), no_init, slots });
        }
        self.out.metaclass |= keywords.iter().any(|k| k.arg.as_deref().is_none_or(|a| a == "metaclass"));
    }

    /// `self.m = value` or `cls.m = value` in a method; no value for a target of anything else.
    fn store(&mut self, target: &ast::ExprAttribute, value: Option<&ast::Expr>) {
        let ast::Expr::Name(receiver) = target.value.as_ref() else { return };
        if !self.method || !matches!(receiver.id.as_str(), "self" | "cls") {
            return;
        }
        let itself = |e: &ast::Expr| matches!(e, ast::Expr::Attribute(a) if a.attr == target.attr && matches!(a.value.as_ref(), ast::Expr::Name(n) if matches!(n.id.as_str(), "self" | "cls")));
        let write = Rebind { at: self.at(target.range), through_class: receiver.id.as_str() == "cls", wraps: value.and_then(|v| wrapper(v, itself)), ..Default::default() };
        self.out.stores.entry(target.attr.to_string()).or_default().push(write);
    }

    fn assigned(&mut self, target: &ast::Expr, value: &ast::Expr) {
        match target {
            ast::Expr::Name(n) if !self.method => {
                self.slots(n, value);
                let mut read = reads(value);
                let itself = read.contains(n.id.as_str());
                read.extend(read.iter().filter_map(|name| self.aliases.get(name)).flatten().cloned().collect::<Vec<_>>());
                if read.contains(n.id.as_str()) {
                    let wraps = wrapper(value, |e| matches!(e, ast::Expr::Name(x) if x.id == n.id));
                    let at = self.at(n.range);
                    self.out.body.insert(at, Rebind { at, wraps, mentions: true, aliased: !itself, ..Default::default() });
                }
                self.aliases.entry(n.id.to_string()).or_default().extend(read);
            }
            ast::Expr::Attribute(a) => self.store(a, Some(value)),
            t => self.visit_expr(t.clone()),
        }
    }

    fn function(&mut self, name: &str, range: TextRange, decorators: &[ast::Expr], body: Vec<ast::Stmt>) {
        // `@m.setter` keeps the `m` it reads.
        if !self.method && decorators.iter().any(|d| reads(d).contains(name)) {
            let at = self.at(range);
            self.out.body.insert(at, Rebind { at, mentions: true, ..Default::default() });
        }
        let outer = std::mem::replace(&mut self.method, true);
        body.into_iter().for_each(|s| self.visit_stmt(s));
        self.method = outer;
    }

    fn field(&mut self, name: &ast::ExprName, node: &ast::StmtAnnAssign) {
        let call = match node.value.as_deref() {
            Some(ast::Expr::Call(c)) => dotted(&c.func).map(|written| {
                let has = |key: &str| c.keywords.iter().any(|k| k.arg.as_deref() == Some(key));
                let init_false = c.keywords.iter().any(|k| k.arg.as_deref() == Some("init") && is_false(&k.value));
                FieldCall { written, default: has("default"), factory: has("default_factory"), init_false, open: c.keywords.iter().any(|k| k.arg.is_none()) }
            }),
            _ => None,
        };
        let field = Field { at: self.at(name.range), annotation: outer_name(&node.annotation), call };
        self.out.annotated.entry(name.id.to_string()).or_default().push(field);
    }

    /// `__slots__ = …` in the body of the class.
    fn slots(&mut self, name: &ast::ExprName, value: &ast::Expr) {
        if !self.method && name.id.as_str() == "__slots__" {
            Words(&mut self.out.slots).visit_expr(value.clone());
        }
    }

    /// The names of a `for`'s target, in the body of the class.
    fn looped(&mut self, target: &ast::Expr) {
        match target {
            ast::Expr::Name(n) => {
                let at = self.at(n.range);
                self.out.body.insert(at, Rebind { at, maybe: true, ..Default::default() });
            }
            ast::Expr::Tuple(t) => t.elts.iter().for_each(|e| self.looped(e)),
            ast::Expr::List(t) => t.elts.iter().for_each(|e| self.looped(e)),
            ast::Expr::Starred(s) => self.looped(&s.value),
            _ => {}
        }
    }
}

impl Visitor for Writes {
    fn visit_stmt_function_def(&mut self, node: ast::StmtFunctionDef) {
        self.function(&node.name, node.range, &node.decorator_list, node.body);
    }
    fn visit_stmt_async_function_def(&mut self, node: ast::StmtAsyncFunctionDef) {
        self.function(&node.name, node.range, &node.decorator_list, node.body);
    }
    fn visit_stmt_class_def(&mut self, node: ast::StmtClassDef) {
        // A class of the body has its own; one in a method may write through the method's `self`.
        if self.method {
            node.body.into_iter().for_each(|s| self.visit_stmt(s));
        }
    }
    fn visit_stmt_if(&mut self, node: ast::StmtIf) {
        if dotted(&node.test).is_none_or(|t| t.rsplit('.').next() != Some("TYPE_CHECKING")) {
            node.body.into_iter().for_each(|s| self.visit_stmt(s));
        }
        node.orelse.into_iter().for_each(|s| self.visit_stmt(s));
    }
    fn visit_stmt_assign(&mut self, node: ast::StmtAssign) {
        node.targets.iter().for_each(|t| self.assigned(t, &node.value));
    }
    fn visit_stmt_ann_assign(&mut self, node: ast::StmtAnnAssign) {
        if let (ast::Expr::Name(name), false) = (node.target.as_ref(), self.method) {
            self.field(name, &node);
        }
        // `self.m: T` alone writes nothing.
        if let Some(value) = &node.value {
            self.assigned(&node.target, value);
        }
    }
    fn visit_stmt_for(&mut self, node: ast::StmtFor) {
        if !self.method {
            self.looped(&node.target);
        }
        self.generic_visit_stmt_for(node);
    }
    fn visit_stmt_aug_assign(&mut self, node: ast::StmtAugAssign) {
        self.assigned(&node.target, &node.target);
        if let ast::Expr::Name(n) = node.target.as_ref() {
            self.slots(n, &node.value);
        }
    }
    fn visit_stmt_delete(&mut self, node: ast::StmtDelete) {
        for target in &node.targets {
            if let (ast::Expr::Name(name), false) = (target, self.method) {
                let at = self.at(name.range);
                self.out.body.insert(at, Rebind { at, deletes: true, ..Default::default() });
            }
        }
    }
    /// A target of a `for`, a `with` or a tuple.
    fn visit_expr_attribute(&mut self, node: ast::ExprAttribute) {
        if matches!(node.ctx, ast::ExprContext::Store) {
            self.store(&node, None);
        }
        self.generic_visit_expr_attribute(node);
    }
    // The generic visitor stops at these.
    fn visit_withitem(&mut self, node: ast::WithItem) {
        if let Some(target) = node.optional_vars {
            self.visit_expr(*target);
        }
    }
    fn visit_match_case(&mut self, node: ast::MatchCase) {
        node.body.into_iter().for_each(|s| self.visit_stmt(s));
    }
}

/// One function's bindings (a lambda's or a comprehension's: its parameters or targets, unknown).
struct Scope(Binds);

struct Walk<'a> {
    offset: usize,
    module: Binds,
    scopes: Vec<Scope>,
    /// Enclosing classes, and how many function scopes were open when each was entered.
    classes: Vec<(String, usize)>,
    fields: &'a Fields,
    out: Vec<Typed>,
    field_receivers: BTreeMap<(usize, usize), (String, usize, String)>,
    cls_receivers: BTreeSet<(usize, usize)>,
}

impl Walk<'_> {
    /// The binding of a name, by the rule, with the spans of the calls that bind it (step 2.3c).
    fn name_type(&self, name: &str) -> Option<(Val, &'static str, Vec<(usize, usize)>)> {
        let found = |b: &Binds| {
            let (v, rule) = settle(b.vals.get(name)?)?;
            let calls = if matches!(v, Val::Call(_)) { b.calls.get(name).cloned().unwrap_or_default() } else { vec![] };
            Some((v, rule, calls))
        };
        for s in self.scopes.iter().rev() {
            if s.0.outer.contains(name) {
                break;
            }
            if s.0.vals.contains_key(name) {
                return found(&s.0);
            }
        }
        found(&self.module)
    }

    /// Step 2.4b: the name is a `classmethod`'s first parameter, and nothing else binds it.
    fn is_cls(&self, name: &str) -> bool {
        self.scopes.iter().rev().find_map(|s| s.0.vals.get(name)).is_some_and(|v| v.iter().all(|v| *v == Val::Cls))
    }

    /// The type a receiver is read as: the class name or written type, and the rule; with the
    /// spans of the calls whose result binds it (step 2.3c).
    fn type_of(&self, e: &ast::Expr) -> Option<(String, &'static str, Vec<(usize, usize)>)> {
        let typed = |v: Val, rule, calls: Vec<(usize, usize)>| match v {
            Val::Ann(t, _) => Some((t, rule, vec![])),
            Val::Call(t) => Some((t, rule, calls)),
            Val::SelfOf(c) => Some((c, "self", vec![])),
            _ => None,
        };
        match e {
            ast::Expr::Name(n) => {
                let (v, rule, calls) = self.name_type(n.id.as_str())?;
                typed(v, rule, calls)
            }
            // A field of a class of this file: `self.x`, or `a.x` with `a` of such a class.
            ast::Expr::Attribute(a) => {
                let (base, _, _) = self.type_of(&a.value)?;
                if base.contains('.') {
                    return None;
                }
                let (v, _) = settle(self.fields.0.get(&base)?.get(a.attr.as_str())?)?;
                let calls = self.fields.1.get(&base).and_then(|f| f.get(a.attr.as_str())).cloned().unwrap_or_default();
                typed(v, "field", calls)
            }
            ast::Expr::Call(c) => typed(Val::Call(dotted(&c.func)?), "constructor", vec![call_key(c, self.offset)]),
            _ => None,
        }
    }

    fn function(&mut self, args: &ast::Arguments, body: &[ast::Stmt], decorators: &[ast::Expr]) {
        for d in decorators {
            self.visit_expr(d.clone());
        }
        let params: Vec<&ast::ArgWithDefault> = args.posonlyargs.iter().chain(&args.args).chain(&args.kwonlyargs).collect();
        for p in &params {
            if let Some(d) = &p.default {
                self.visit_expr(*d.clone());
            }
        }
        let method = self.classes.last().is_some_and(|(_, depth)| *depth == self.scopes.len());
        let bound_first = !decorators.iter().any(|d| matches!(d, ast::Expr::Name(n) if matches!(n.id.as_str(), "staticmethod" | "classmethod")));
        let mut binds = Binds { offset: self.offset, ..Default::default() };
        for (i, p) in params.iter().enumerate() {
            let v = match p.def.annotation.as_deref().and_then(annotation) {
                Some(t) => Val::Ann(t, true),
                None if i == 0 && method && decorators.iter().any(|d| matches!(d, ast::Expr::Name(n) if n.id.as_str() == "classmethod")) => Val::Cls,
                None if i == 0 && method && bound_first => Val::SelfOf(self.classes.last().map(|(c, _)| c.clone()).unwrap_or_default()),
                None => Val::Unknown,
            };
            binds.add(&p.def.arg, v);
        }
        for a in args.vararg.iter().chain(&args.kwarg) {
            binds.add(&a.arg, Val::Unknown);
        }
        binds.collect(body);
        self.scopes.push(Scope(binds));
        for s in body {
            self.visit_stmt(s.clone());
        }
        self.scopes.pop();
    }

    /// A lambda or a comprehension: its names are its own, with no type.
    fn opaque(&mut self, names: Vec<String>, visit: impl FnOnce(&mut Self)) {
        let mut binds = Binds::default();
        names.iter().for_each(|n| binds.add(n, Val::Unknown));
        self.scopes.push(Scope(binds));
        visit(self);
        self.scopes.pop();
    }

    fn comprehension(&mut self, generators: Vec<ast::Comprehension>, elements: Vec<ast::Expr>) {
        let mut names = Binds::default();
        for g in &generators {
            names.target(&g.target, Val::Unknown);
        }
        self.opaque(names.vals.into_keys().collect(), |w| {
            for g in generators {
                w.visit_expr(g.iter);
                g.ifs.into_iter().for_each(|i| w.visit_expr(i));
            }
            elements.into_iter().for_each(|e| w.visit_expr(e));
        });
    }
}

impl Visitor for Walk<'_> {
    fn visit_stmt_function_def(&mut self, node: ast::StmtFunctionDef) {
        self.function(&node.args, &node.body, &node.decorator_list);
    }
    fn visit_stmt_async_function_def(&mut self, node: ast::StmtAsyncFunctionDef) {
        self.function(&node.args, &node.body, &node.decorator_list);
    }
    fn visit_stmt_class_def(&mut self, node: ast::StmtClassDef) {
        for e in node.decorator_list.into_iter().chain(node.bases) {
            self.visit_expr(e);
        }
        self.classes.push((node.name.to_string(), self.scopes.len()));
        for s in node.body {
            self.visit_stmt(s);
        }
        self.classes.pop();
    }
    fn visit_expr_call(&mut self, node: ast::ExprCall) {
        if let ast::Expr::Attribute(a) = node.func.as_ref() {
            let (start, end) = span(a.value.range(), self.offset);
            if matches!(a.value.as_ref(), ast::Expr::Name(n) if self.is_cls(n.id.as_str())) {
                self.cls_receivers.insert((start, end));
            }
            if let Some((written, rule, calls)) = self.type_of(&a.value) {
                self.out.push(Typed { start, end, written, rule, calls });
            } else if let ast::Expr::Attribute(field) = a.value.as_ref() {
                // Step 2.3c: `a.x` with `a` of a written type whose field this file does not
                // declare: read at query time in the file of `a`'s class.
                if let Some((base, _, _)) = self.type_of(&field.value) {
                    let at = usize::from(field.value.range().start()) + self.offset;
                    self.field_receivers.insert((start, end), (base, at, field.attr.to_string()));
                }
            }
        }
        self.generic_visit_expr_call(node);
    }
    fn visit_arguments(&mut self, node: ast::Arguments) {
        for a in node.posonlyargs.into_iter().chain(node.args).chain(node.kwonlyargs) {
            if let Some(d) = a.default {
                self.visit_expr(*d);
            }
        }
    }
    fn visit_expr_lambda(&mut self, node: ast::ExprLambda) {
        let names = node.args.posonlyargs.iter().chain(&node.args.args).chain(&node.args.kwonlyargs).map(|a| a.def.arg.to_string()).collect();
        self.opaque(names, |w| w.visit_expr(*node.body));
    }
    fn visit_expr_list_comp(&mut self, node: ast::ExprListComp) {
        self.comprehension(node.generators, vec![*node.elt]);
    }
    fn visit_expr_set_comp(&mut self, node: ast::ExprSetComp) {
        self.comprehension(node.generators, vec![*node.elt]);
    }
    fn visit_expr_generator_exp(&mut self, node: ast::ExprGeneratorExp) {
        self.comprehension(node.generators, vec![*node.elt]);
    }
    fn visit_expr_dict_comp(&mut self, node: ast::ExprDictComp) {
        self.comprehension(node.generators, vec![*node.key, *node.value]);
    }
    fn visit_withitem(&mut self, node: ast::WithItem) {
        self.visit_expr(node.context_expr);
        if let Some(t) = node.optional_vars {
            self.visit_expr(*t);
        }
    }
    fn visit_match_case(&mut self, node: ast::MatchCase) {
        if let Some(g) = node.guard {
            self.visit_expr(*g);
        }
        for s in node.body {
            self.visit_stmt(s);
        }
    }
    fn visit_keyword(&mut self, node: ast::Keyword) {
        self.visit_expr(node.value);
    }
}

/// Step 2.3c: what each written return names, by the span of the annotation (the span of the
/// `declared_return` occurrence).
struct Returns {
    offset: usize,
    out: BTreeMap<(usize, usize), Returned>,
    methods: BTreeMap<usize, MethodFacts>,
}

impl Returns {
    fn add(&mut self, returns: Option<&ast::Expr>) {
        if let Some(r) = returns {
            let named = annotation(r).map_or(Returned::Undecided, |name| Returned::Type { name, by_reference: false });
            self.out.insert(span(r.range(), self.offset), named);
        }
    }
}

/// Step 2.4b: what a function's decorators and body say: a `@property`; an abstract method
/// (`@abstractmethod`, or a body that, without its docstring, is only `raise NotImplementedError`,
/// `pass` or `...`); a `@staticmethod`.
fn method_facts(decorators: &[ast::Expr], body: &[ast::Stmt], is_async: bool) -> MethodFacts {
    let named = |name: &str| decorators.iter().any(|d| dotted(d).is_some_and(|d| d.rsplit('.').next() == Some(name)));
    let constant = |s: &ast::Stmt| match s {
        ast::Stmt::Expr(e) => match e.value.as_ref() {
            ast::Expr::Constant(c) => Some(c.value.clone()),
            _ => None,
        },
        _ => None,
    };
    let docstring = body.first().and_then(constant).is_some_and(|c| matches!(c, ast::Constant::Str(_)));
    let rest = &body[usize::from(docstring)..];
    let only = match rest {
        [ast::Stmt::Pass(_)] => true,
        [ast::Stmt::Raise(r)] => {
            let raised = match r.exc.as_deref() {
                Some(ast::Expr::Call(c)) => dotted(&c.func),
                Some(e) => dotted(e),
                None => None,
            };
            raised.as_deref() == Some("NotImplementedError")
        }
        [s] => constant(s) == Some(ast::Constant::Ellipsis),
        _ => false,
    };
    MethodFacts {
        property: decorators.iter().any(|d| matches!(d, ast::Expr::Name(n) if n.id.as_str() == "property")),
        is_static: named("staticmethod"),
        only_classmethod: matches!(decorators, [ast::Expr::Name(n)] if n.id.as_str() == "classmethod"),
        is_abstract: named("abstractmethod"),
        is_empty: only,
        is_async,
    }
}

impl Visitor for Returns {
    fn visit_stmt_function_def(&mut self, node: ast::StmtFunctionDef) {
        self.methods.insert(span(node.range, self.offset).1, method_facts(&node.decorator_list, &node.body, false));
        self.add(node.returns.as_deref());
        self.generic_visit_stmt_function_def(node);
    }
    fn visit_stmt_async_function_def(&mut self, node: ast::StmtAsyncFunctionDef) {
        self.methods.insert(span(node.range, self.offset).1, method_facts(&node.decorator_list, &node.body, true));
        self.add(node.returns.as_deref());
        self.generic_visit_stmt_async_function_def(node);
    }
}

/// The typed receivers of one file and the facts of its classes; step 2.3c: and the receivers of
/// a field of another file's class, and the written returns.
pub(crate) fn read(suite: &[ast::Stmt], offset: usize) -> Read {
    let mut classes = BTreeMap::new();
    let mut fields = Fields(BTreeMap::new(), BTreeMap::new(), offset);
    fields.read(suite, &mut classes, "");
    let mut module = Binds { offset, ..Default::default() };
    module.collect(suite);
    let mut walk = Walk { offset, module, scopes: vec![], classes: vec![], fields: &fields, out: vec![], field_receivers: BTreeMap::new(), cls_receivers: BTreeSet::new() };
    for s in suite {
        walk.visit_stmt(s.clone());
    }
    let mut returns = Returns { offset, out: BTreeMap::new(), methods: BTreeMap::new() };
    for s in suite {
        returns.visit_stmt(s.clone());
    }
    Read { typed: walk.out, classes, field_receivers: walk.field_receivers, returns: returns.out, cls_receivers: walk.cls_receivers, methods: returns.methods }
}
