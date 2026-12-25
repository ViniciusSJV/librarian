//! Python adapter (rustpython-parser; from profile v12, ruff_python_parser through `tradutor`). Only syntactic declarations and occurrences.
//! No import resolution, dynamic dispatch, decorator evaluation or runtime behavior.
use super::{Extraction, Extractor, Occurrence, OwnerSyntax};
use crate::resolve::{Binding, Bound as Binds, CallFacts, Import, NameScope};
use crate::{hash, Chunk, Diagnostic, Source, Symbol};
use rustpython_ast::{self as ast, text_size::TextRange, Ranged, Visitor};
use rustpython_parser::Parse;

/// `g6` adds fields, attribute accesses, and calls and bases as candidates (profile v3).
/// `v5` adds module variables, names used as values or written, keyword arguments, loops and
/// `with` blocks (profile v5). `v6` adds parameters, `x in name` comparisons and names bound to
/// a list in a function (profile v6).
/// `v9` (step 2.3a) adds the written type of a method call's receiver (`receiver_type`, with its
/// rule) and a class as a candidate of a method call (profile v9).
/// Without them, records and occurrences are exactly those of the v2 adapter.
pub(crate) struct Python {
    g6: bool,
    v5: bool,
    v6: bool,
    v9: bool,
    /// Step 3 (profile v10): each symbol's identity (RD-109, RD-110) and the lambdas, for the
    /// lambda mark of the occurrences inside them (RD-49).
    v10: bool,
    /// Step 4 (profile v11): the test mark by place, with its criterion (RD-16, RD-131), and a module
    /// symbol that owns what no declaration of the file holds (RD-113, RD-126).
    v11: bool,
    /// Step 5f2 (profile v12, RD-238 to RD-240): the file is read by ruff_python_parser and written as
    /// the old tree by `tradutor`; a construction the old tree does not hold refuses the file. An
    /// annotation written as text is still read by rustpython-parser (`python_types.rs`).
    v12: bool,
}

pub(crate) static PYTHON: Python = Python { g6: false, v5: false, v6: false, v9: false, v10: false, v11: false, v12: false };
pub(crate) static PYTHON_V3: Python = Python { g6: true, v5: false, v6: false, v9: false, v10: false, v11: false, v12: false };
pub(crate) static PYTHON_V5: Python = Python { g6: true, v5: true, v6: false, v9: false, v10: false, v11: false, v12: false };
pub(crate) static PYTHON_V6: Python = Python { g6: true, v5: true, v6: true, v9: false, v10: false, v11: false, v12: false };
pub(crate) static PYTHON_V9: Python = Python { g6: true, v5: true, v6: true, v9: true, v10: false, v11: false, v12: false };
pub(crate) static PYTHON_V10: Python = Python { g6: true, v5: true, v6: true, v9: true, v10: true, v11: false, v12: false };
pub(crate) static PYTHON_V11: Python = Python { g6: true, v5: true, v6: true, v9: true, v10: true, v11: true, v12: false };
pub(crate) static PYTHON_V12: Python = Python { g6: true, v5: true, v6: true, v9: true, v10: true, v11: true, v12: true };

impl Extractor for Python {
    fn extract(&self, source: &Source, bytes: &[u8]) -> Extraction {
        let failure = |code: &str, message: String| Extraction {
            symbols: vec![],
            chunks: vec![],
            diagnostics: vec![Diagnostic {
                source_id: source.id.clone(),
                code: code.into(),
                message,
            }],
        };
        let text = match std::str::from_utf8(bytes) {
            Ok(text) => text,
            Err(error) => return failure("invalid_utf8", error.to_string()),
        };
        let (suite, offset) = match self.parse(text) {
            Ok(parsed) => parsed,
            Err(unread) => return failure(unread.code, unread.message),
        };
        let mut walker = Walker::new(self, Some(source), bytes, offset);
        for stmt in suite {
            walker.visit_stmt(stmt);
        }
        // Step 4 (RD-126): an occurrence no declaration holds belongs to the module. A kind kept only when
        // its name matches a declaration (`matched_only`) does not make one: whether it matches depends on
        // the other files, and a module that ends up owning nothing would be left.
        if self.v11 {
            let held = |o: &Occurrence| walker.chunks.iter().any(|c| c.start_byte <= o.start && c.end_byte >= o.end);
            if self.observe(bytes).iter().any(|o| o.start < o.end && !held(o) && !self.matched_only().contains(&o.kind)) {
                walker.module_symbol();
            }
        }
        if self.v10 {
            super::number_identities(&mut walker.symbols);
        }
        if self.v11 {
            super::mark_tests(&source.path, &mut walker.symbols, &walker.chunks, "name", false);
        }
        Extraction {
            symbols: walker.symbols,
            chunks: walker.chunks,
            diagnostics: vec![],
        }
    }

    fn observe(&self, bytes: &[u8]) -> Vec<Occurrence> {
        let Ok(text) = std::str::from_utf8(bytes) else {
            return vec![];
        };
        let Ok((suite, offset)) = self.parse(text) else {
            return vec![];
        };
        let typed = self.v9.then(|| super::python_types::read(&suite, offset).typed);
        let mut walker = Walker::new(self, None, bytes, offset);
        for stmt in suite {
            walker.visit_stmt(stmt);
        }
        // Step 2.3a: a receiver with a written type, by the last segment of the type as written;
        // which class it means is read at query time from the file's imports.
        for t in typed.into_iter().flatten() {
            let name = t.written.rsplit('.').next().unwrap_or_default().to_owned();
            walker.found.push(Occurrence { kind: "receiver_type", start: t.start, end: t.end, candidate: Some(name), label_end: None, rule: Some(t.rule) });
        }
        walker.found
    }

    /// Step 4 (RD-126): the `module` symbol of the v11 profile is the file's.
    fn file_module(&self) -> bool {
        self.v11
    }

    /// Step 3: every lambda of the file, its whole range (RD-49).
    fn anonymous_spans(&self, bytes: &[u8]) -> Vec<(usize, usize)> {
        if !self.v10 {
            return vec![];
        }
        let Ok(text) = std::str::from_utf8(bytes) else { return vec![] };
        let Ok((suite, offset)) = self.parse(text) else { return vec![] };
        let mut found = Reads { offset, ..Default::default() };
        for stmt in suite {
            found.visit_stmt(stmt);
        }
        found.lambdas
    }

    fn candidate_kinds(&self) -> &'static [&'static str] {
        &["class"]
    }

    fn candidate_kinds_for(&self, occurrence: &str) -> &'static [&'static str] {
        match (self.v9, occurrence) {
            // Step 2.3a: `modulo.Classe(..)` builds a class of the module.
            (true, "method_call_observed") => return &["method", "function", "class"],
            (true, "receiver_type") => return &["class"],
            _ => {}
        }
        match (self.v5, occurrence) {
            // A module variable can name a type (`SessionDep = Annotated[...]`).
            (true, "type_reference") => return &["class", "variable"],
            (true, "name_reference" | "name_write") => return &["variable", "function", "class"],
            (true, "keyword_argument") => return &["field"],
            _ => {}
        }
        match (self.g6, occurrence) {
            // Calling a class constructs it, so classes are candidates of plain calls too.
            (true, "call_observed") => &["function", "method", "class"],
            (true, "method_call_observed") => &["method", "function"],
            (true, "attribute_access") => &["field"],
            (true, "base_class") => &["class"],
            _ => self.candidate_kinds(),
        }
    }

    /// A class spans all its methods, like a Rust impl; its methods are the answers.
    fn navigation_kinds(&self) -> &'static [&'static str] {
        &["class"]
    }

    fn owner_syntax(&self) -> Option<&'static OwnerSyntax> {
        self.g6.then_some(&OWNER)
    }

    fn call_kinds(&self) -> &'static [&'static str] {
        &["call_observed", "method_call_observed"]
    }

    fn matched_only(&self) -> &'static [&'static str] {
        if self.v5 {
            &["name_reference", "name_write", "keyword_argument"]
        } else {
            &[]
        }
    }

    /// A name that is not local is the module's own, when the module declares it.
    fn file_scoped(&self) -> &'static [&'static str] {
        if self.v5 {
            &["name_reference", "name_write"]
        } else {
            &[]
        }
    }

    /// Step 2.2: the file's name scopes, with what each binds to an import and otherwise.
    fn call_facts(&self, bytes: &[u8]) -> CallFacts {
        // Step 5g (RD-257): a file not read is said to be one.
        let unread = || CallFacts { unread: true, ..Default::default() };
        let Ok(text) = std::str::from_utf8(bytes) else { return unread() };
        let Ok((suite, offset)) = self.parse(text) else { return unread() };
        let suite_for_types = if self.v9 { suite.clone() } else { vec![] };
        // Step 5b (D3): the dynamic accesses, read for every profile (the call occurrence is in each).
        let mut reads = Reads { offset, ..Default::default() };
        for stmt in suite.clone() {
            reads.visit_stmt(stmt);
        }
        let mut scopes = Scopes {
            offset,
            open: vec![0],
            scopes: vec![NameScope { start: 0, end: usize::MAX, ..Default::default() }],
            globals: vec![Default::default()],
            decorators: vec![],
            conditional: vec![0],
            type_checking: 0,
            nonlocal: vec![],
            stars: vec![],
            overloads: vec![],
            line_ends: bytes.iter().enumerate().filter(|(_, b)| **b == b'\n').map(|(i, _)| i).collect(),
        };
        // Step 5g (RD-252): `name = Class(...)` written at the module's own level, where the name starts.
        let assigned: Vec<(String, String, usize)> = suite
            .iter()
            .filter_map(|stmt| match stmt {
                ast::Stmt::Assign(a) => match (a.targets.as_slice(), a.value.as_ref()) {
                    ([ast::Expr::Name(name)], ast::Expr::Call(call)) => Some((name.id.to_string(), Scopes::dotted(&call.func)?, usize::from(name.range.start()) + offset)),
                    _ => None,
                },
                _ => None,
            })
            .collect();
        for stmt in suite {
            scopes.visit_stmt(stmt);
        }
        scopes.leave();
        scopes.nonlocals();
        // The name's only binding in the module is that one, and no `import *` comes after it (RD-263); nor
        // between a binding of the class's name (the head, in `m.C`) and it, which may bind the class again
        // (RD-270).
        let module = &scopes.scopes[0];
        let singletons = assigned
            .into_iter()
            .filter(|(name, _, at)| matches!(module.bindings.get(name).map(Vec::as_slice), Some([b]) if b.at == *at && b.kind == Binds::Local && !b.conditional && !b.type_checking))
            .filter(|(_, _, at)| !scopes.stars.iter().any(|s| s > at))
            .filter(|(_, class, at)| {
                let head = class.split('.').next().unwrap_or_default();
                !module.bindings.get(head).into_iter().flatten().any(|b| scopes.stars.iter().any(|s| *s > b.at && s < at))
            })
            .map(|(name, class, at)| (name, (class, at)))
            .collect();
        let overloads = scopes.typing_overloads();
        let mut facts = CallFacts {
            scopes: scopes.scopes,
            decorators: scopes.decorators,
            dynamic: reads.dynamic,
            singletons,
            attribute_writes: reads.writes,
            overloads,
            stars: scopes.stars,
            ..Default::default()
        };
        if self.v9 {
            let read = super::python_types::read(&suite_for_types, offset);
            // Step 2.3c: the calls that bind a receiver, read with the same rules as its type.
            facts.bound_calls = read.typed.iter().filter(|t| !t.calls.is_empty()).map(|t| ((t.start, t.end), t.calls.clone())).collect();
            facts.receiver_types = read.typed.into_iter().map(|t| ((t.start, t.end), (t.written, false))).collect();
            facts.classes = read.classes;
            facts.field_receivers = read.field_receivers;
            facts.returns = read.returns;
            facts.cls_receivers = read.cls_receivers;
            facts.methods = read.methods;
        }
        facts
    }
}

/// Step 2.2: the name scopes of a file (module, class, function, lambda, comprehension), for the
/// rule of "what does it call?": the names each binds to an import, and the names it binds
/// otherwise (parameters, assignment, `for`, `with`, `except` and comprehension targets, nested
/// definitions). Decorators, defaults and bases belong to the enclosing scope.
struct Scopes {
    offset: usize,
    open: Vec<usize>,
    scopes: Vec<NameScope>,
    /// Names each open scope declares `global` or `nonlocal`: not its own.
    globals: Vec<std::collections::BTreeSet<String>>,
    /// Step 2.3b: the span of every decorator expression, in source order.
    decorators: Vec<(usize, usize)>,
    /// Step 2.4a: how many `if`, `for`, `while`, `try` or `match` of each open scope are around.
    conditional: Vec<usize>,
    /// Step 2.4a: how many `if TYPE_CHECKING:` bodies are around.
    type_checking: usize,
    /// Step 2.4a: bindings a function makes of a `nonlocal` name, with the scopes around it.
    nonlocal: Vec<(Vec<usize>, String, Vec<Binding>)>,
    /// Step 5g (RD-252): where each `from x import *` of the module's own level starts, outside
    /// `TYPE_CHECKING`.
    stars: Vec<usize>,
    /// Step 5h (RD-288): each `def` with a decorator written `overload` or `m.overload`: where it ends, its
    /// name, the decorator as written, and the scopes open around it, which say where that name comes from.
    overloads: Vec<(usize, String, String, Vec<usize>)>,
    /// Step 5h: where each line of the file ends.
    line_ends: Vec<usize>,
}

impl Scopes {
    /// Step 5h (RD-288): the `def`s whose `overload` decorator is the one of `typing` or `typing_extensions`, by
    /// where it comes from: `@overload` bound by `from typing import overload`, `@m.overload` with `m` bound by
    /// `import typing [as m]`. Every binding of the name in the innermost scope that binds it must say so (a file
    /// that also defines its own `overload` does not count), with no `import *` after it. `overload as ov` is not
    /// read (the limit of RD-288).
    fn typing_overloads(&self) -> std::collections::BTreeSet<(usize, String)> {
        let typing = |m: &str| matches!(m, "typing" | "typing_extensions");
        let from_typing = |written: &str, around: &[usize]| {
            let head = written.strip_suffix(".overload").unwrap_or(written);
            let innermost = around.last().copied();
            let seen = around.iter().rev().filter(|i| Some(**i) == innermost || !self.scopes[**i].class);
            let Some((scope, bindings)) = seen.filter_map(|i| self.scopes[*i].bindings.get(head).map(|b| (*i, b))).next() else { return false };
            bindings.iter().all(|b| match &b.kind {
                Binds::Import(Import::From(package, name)) => head == written && typing(package) && name == "overload",
                Binds::Import(Import::Module(module)) => head != written && typing(module),
                _ => false,
            }) && !(scope == 0 && bindings.iter().any(|b| self.stars.iter().any(|star| *star > b.at)))
        };
        self.overloads.iter().filter(|(_, _, written, around)| from_typing(written, around)).map(|(end, name, _, _)| (*end, name.clone())).collect()
    }

    /// Step 2.4a: a `nonlocal` binding belongs to the nearest enclosing function that binds the name.
    fn nonlocals(&mut self) {
        let found: Vec<_> = std::mem::take(&mut self.nonlocal)
            .into_iter()
            .filter_map(|(around, name, bindings)| {
                let owner = around.into_iter().rev().find(|&i| i != 0 && !self.scopes[i].class && self.scopes[i].bindings.contains_key(&name))?;
                Some((owner, name, bindings))
            })
            .collect();
        for (owner, name, bindings) in found {
            self.scopes[owner].bindings.entry(name).or_default().extend(bindings);
        }
    }

    /// Step 2.4a (DEC-42): one more binding of `name` in the open scope, in the order of the text.
    fn bind(&mut self, name: &str, kind: Binds, at: usize, end: usize) {
        let binding = Binding {
            at,
            line: self.line_ends.partition_point(|e| *e < at) + 1,
            end,
            kind,
            conditional: self.conditional.last().copied().unwrap_or(0) > 0,
            type_checking: self.type_checking > 0,
            annotation_only: false,
        };
        self.top().bindings.entry(name.to_owned()).or_default().push(binding);
    }

    fn at(&self, range: TextRange) -> (usize, usize) {
        (usize::from(range.start()) + self.offset, usize::from(range.end()) + self.offset)
    }

    /// Step 2.4a: the statements of a block that may not run.
    fn conditional_block(&mut self, stmts: Vec<ast::Stmt>) {
        if let Some(c) = self.conditional.last_mut() {
            *c += 1;
        }
        for stmt in stmts {
            self.visit_stmt(stmt);
        }
        if let Some(c) = self.conditional.last_mut() {
            *c -= 1;
        }
    }

    /// Step 2.4a (N8): the name an alias's value is: `Name` or `a.b.Name`.
    fn dotted(expr: &ast::Expr) -> Option<String> {
        match expr {
            ast::Expr::Name(n) => Some(n.id.to_string()),
            ast::Expr::Attribute(a) => Some(format!("{}.{}", Self::dotted(&a.value)?, a.attr)),
            _ => None,
        }
    }

    /// Step 2.4a: the last binding of `name` in the open scope becomes an alias of `value`.
    fn alias(&mut self, name: &str, value: String) {
        if let Some(last) = self.top().bindings.get_mut(name).and_then(|b| b.last_mut()) {
            if last.kind == Binds::Local {
                last.kind = Binds::Alias(value);
            }
        }
    }
    /// Step 2.3b: a decorator runs in the enclosing scope, when the `def` or `class` runs.
    fn decorator(&mut self, decorator: ast::Expr) {
        let range = decorator.range();
        self.decorators.push((usize::from(range.start()) + self.offset, usize::from(range.end()) + self.offset));
        self.visit_expr(decorator);
    }

    fn enter(&mut self, range: TextRange, class: bool) {
        let (start, end) = (usize::from(range.start()) + self.offset, usize::from(range.end()) + self.offset);
        self.scopes.push(NameScope { start, end, class, ..Default::default() });
        self.open.push(self.scopes.len() - 1);
        self.globals.push(Default::default());
        self.conditional.push(0);
    }

    fn leave(&mut self) {
        let (Some(i), Some(globals)) = (self.open.pop(), self.globals.pop()) else { return };
        self.conditional.pop();
        self.scopes[i].locals.retain(|n| !globals.contains(n));
        // Step 2.4a: what it binds of a `global` name is the module's, of a `nonlocal` one an enclosing
        // function's; it may not have run. At the module itself, `global` changes nothing.
        if i == 0 {
            return;
        }
        for name in globals {
            let Some(mut bindings) = self.scopes[i].bindings.remove(&name) else { continue };
            for b in &mut bindings {
                b.conditional = true;
            }
            if self.scopes[i].globals.contains(&name) {
                self.scopes[0].bindings.entry(name).or_default().extend(bindings);
            } else {
                self.nonlocal.push((self.open.clone(), name, bindings));
            }
        }
    }

    /// Step 2.4a: a part of the open scope's span that runs outside it.
    fn outside(&mut self, start: usize, end: usize) {
        self.top().outside.push((start, end));
    }

    /// Step 2.4a: where a body starts (the decorators of its first declaration included).
    fn body_start(&self, body: &[ast::Stmt]) -> Option<usize> {
        let first = body.first()?;
        let decorators = match first {
            ast::Stmt::FunctionDef(f) => &f.decorator_list[..],
            ast::Stmt::AsyncFunctionDef(f) => &f.decorator_list[..],
            ast::Stmt::ClassDef(c) => &c.decorator_list[..],
            _ => &[],
        };
        let (start, _) = self.at(first.range());
        Some(decorators.iter().map(|d| self.at(d.range()).0).fold(start, usize::min))
    }

    fn top(&mut self) -> &mut NameScope {
        let i = self.open.last().copied().unwrap_or(0);
        &mut self.scopes[i]
    }

    /// A name bound as a variable at `at` (step 2.4a: also one more binding of it).
    fn local(&mut self, name: &str, at: usize) {
        self.top().locals.insert(name.to_owned());
        self.bind(name, Binds::Local, at, at);
    }

    fn parameters(&mut self, arguments: &ast::Arguments) {
        let params = arguments.posonlyargs.iter().chain(&arguments.args).chain(&arguments.kwonlyargs).map(|a| &a.def);
        for arg in params.chain(arguments.vararg.as_deref()).chain(arguments.kwarg.as_deref()) {
            let (at, _) = self.at(arg.range);
            self.local(&arg.arg, at);
        }
    }

    fn defaults(&mut self, arguments: &ast::Arguments) {
        let all = arguments.posonlyargs.iter().chain(&arguments.args).chain(&arguments.kwonlyargs);
        for default in all.filter_map(|a| a.default.clone()) {
            self.visit_expr(*default);
        }
    }

    /// A function: its name in the enclosing scope, then its own scope.
    fn function(&mut self, name: &str, range: TextRange, arguments: ast::Arguments, body: Vec<ast::Stmt>, decorators: Vec<ast::Expr>) {
        self.top().locals.insert(name.to_owned());
        let (at, end) = self.at(range);
        self.bind(name, Binds::Def, at, end);
        if let Some(written) = decorators.iter().filter_map(Self::dotted).find(|d| d.rsplit('.').next() == Some("overload")) {
            self.overloads.push((end, name.to_owned(), written, self.open.clone()));
        }
        for decorator in decorators {
            self.decorator(decorator);
        }
        self.defaults(&arguments);
        self.enter(range, false);
        if let Some(start) = self.body_start(&body) {
            self.outside(at, start);
        }
        self.parameters(&arguments);
        for stmt in body {
            self.visit_stmt(stmt);
        }
        self.leave();
    }

    /// A comprehension is a scope of its own: its targets do not leak.
    fn comprehension(&mut self, range: TextRange, generators: Vec<ast::Comprehension>, elements: Vec<ast::Expr>) {
        self.enter(range, false);
        if let Some(first) = generators.first() {
            let (start, end) = self.at(first.iter.range());
            self.outside(start, end);
        }
        for generator in generators {
            self.visit_comprehension(generator);
        }
        for element in elements {
            self.visit_expr(element);
        }
        self.leave();
    }
}

impl Visitor for Scopes {
    fn visit_stmt_function_def(&mut self, node: ast::StmtFunctionDef) {
        self.function(&node.name, node.range, *node.args, node.body, node.decorator_list);
    }

    fn visit_stmt_async_function_def(&mut self, node: ast::StmtAsyncFunctionDef) {
        self.function(&node.name, node.range, *node.args, node.body, node.decorator_list);
    }

    fn visit_stmt_class_def(&mut self, node: ast::StmtClassDef) {
        self.top().locals.insert(node.name.to_string());
        let (at, end) = self.at(node.range);
        self.bind(&node.name, Binds::Def, at, end);
        for decorator in node.decorator_list {
            self.decorator(decorator);
        }
        for base in node.bases {
            self.visit_expr(base);
        }
        for keyword in node.keywords {
            self.visit_keyword(keyword);
        }
        self.enter(node.range, true);
        if let Some(start) = self.body_start(&node.body) {
            self.outside(at, start);
        }
        for stmt in node.body {
            self.visit_stmt(stmt);
        }
        self.leave();
    }

    fn visit_expr_lambda(&mut self, node: ast::ExprLambda) {
        self.defaults(&node.args);
        self.enter(node.range, false);
        let ((start, _), (body, _)) = (self.at(node.range), self.at(node.body.range()));
        self.outside(start, body);
        self.parameters(&node.args);
        self.visit_expr(*node.body);
        self.leave();
    }

    fn visit_expr_list_comp(&mut self, node: ast::ExprListComp) {
        self.comprehension(node.range, node.generators, vec![*node.elt]);
    }

    fn visit_expr_set_comp(&mut self, node: ast::ExprSetComp) {
        self.comprehension(node.range, node.generators, vec![*node.elt]);
    }

    fn visit_expr_generator_exp(&mut self, node: ast::ExprGeneratorExp) {
        self.comprehension(node.range, node.generators, vec![*node.elt]);
    }

    fn visit_expr_dict_comp(&mut self, node: ast::ExprDictComp) {
        self.comprehension(node.range, node.generators, vec![*node.key, *node.value]);
    }

    fn visit_comprehension(&mut self, node: ast::Comprehension) {
        self.visit_expr(node.target);
        self.visit_expr(node.iter);
        for condition in node.ifs {
            self.visit_expr(condition);
        }
    }

    fn visit_expr_name(&mut self, node: ast::ExprName) {
        if !matches!(node.ctx, ast::ExprContext::Load) {
            let (at, _) = self.at(node.range);
            self.local(&node.id, at);
        }
    }

    fn visit_stmt_import(&mut self, node: ast::StmtImport) {
        let (at, _) = self.at(node.range);
        for alias in node.names {
            let name = alias.name.to_string();
            match alias.asname {
                Some(bound) => {
                    self.top().imports.insert(bound.to_string(), Import::Module(name.clone()));
                    self.bind(bound.as_str(), Binds::Import(Import::Module(name)), at, at);
                }
                None => {
                    // `import a.b` binds `a`; `a.b` written whole is the module `a.b`.
                    let head = name.split('.').next().unwrap_or_default().to_owned();
                    self.top().imports.insert(head.clone(), Import::Module(head.clone()));
                    self.bind(&head, Binds::Import(Import::Module(head.clone())), at, at);
                    if name.contains('.') {
                        self.top().imports.insert(name.clone(), Import::Module(name));
                    }
                }
            }
        }
    }

    fn visit_stmt_import_from(&mut self, node: ast::StmtImportFrom) {
        let (at, _) = self.at(node.range);
        let dots = ".".repeat(node.level.map_or(0, |l| l.to_usize()));
        let package = format!("{dots}{}", node.module.as_ref().map_or("", |m| m.as_str()));
        for alias in node.names {
            if alias.name.as_str() == "*" {
                // Step 2.4a: a name not bound otherwise may come from it.
                if self.type_checking == 0 {
                    self.top().star = true;
                    // Step 5g (RD-252): where, for the singletons of the module it may rebind.
                    if self.open.len() == 1 {
                        self.stars.push(at);
                    }
                }
                continue;
            }
            let bound = alias.asname.as_ref().unwrap_or(&alias.name).to_string();
            let import = Import::From(package.clone(), alias.name.to_string());
            self.top().imports.insert(bound.clone(), import.clone());
            self.bind(&bound, Binds::Import(import), at, at);
        }
    }

    // Step 2.4a (N8): `X = Name` and `X = m.Name` are aliases; any other value makes a variable.
    fn visit_stmt_assign(&mut self, node: ast::StmtAssign) {
        let alias = match (node.targets.as_slice(), Self::dotted(&node.value)) {
            ([ast::Expr::Name(target)], Some(value)) => Some((target.id.to_string(), value)),
            _ => None,
        };
        self.generic_visit_stmt_assign(node);
        if let Some((name, value)) = alias {
            self.alias(&name, value);
        }
    }

    // Step 2.4a (N8): `X: TypeAlias = Name`; any other annotated assignment makes a variable.
    fn visit_stmt_ann_assign(&mut self, node: ast::StmtAnnAssign) {
        let type_alias = matches!(node.annotation.as_ref(), ast::Expr::Name(n) if n.id.as_str() == "TypeAlias")
            || matches!(node.annotation.as_ref(), ast::Expr::Attribute(a) if a.attr.as_str() == "TypeAlias");
        let alias = match (node.target.as_ref(), node.value.as_deref().and_then(Self::dotted)) {
            (ast::Expr::Name(target), Some(value)) if type_alias => Some((target.id.to_string(), value)),
            _ => None,
        };
        // Step 5h, P2b: `x: T` alone binds nothing when the code runs.
        let bare = match (node.target.as_ref(), &node.value) {
            (ast::Expr::Name(target), None) => Some(target.id.to_string()),
            _ => None,
        };
        self.generic_visit_stmt_ann_assign(node);
        if let Some(last) = bare.and_then(|name| self.top().bindings.get_mut(&name)).and_then(|b| b.last_mut()) {
            last.annotation_only = true;
        }
        if let Some((name, value)) = alias {
            self.alias(&name, value);
        }
    }

    // Step 2.4a: what an `if` binds may not run; under `if TYPE_CHECKING:`, it never runs.
    fn visit_stmt_if(&mut self, node: ast::StmtIf) {
        let checking = matches!(node.test.as_ref(), ast::Expr::Name(n) if n.id.as_str() == "TYPE_CHECKING")
            || matches!(node.test.as_ref(), ast::Expr::Attribute(a) if a.attr.as_str() == "TYPE_CHECKING");
        self.visit_expr(*node.test);
        if checking {
            self.type_checking += 1;
        }
        self.conditional_block(node.body);
        if checking {
            self.type_checking -= 1;
        }
        self.conditional_block(node.orelse);
    }

    fn visit_stmt_for(&mut self, node: ast::StmtFor) {
        self.visit_expr(*node.target);
        self.visit_expr(*node.iter);
        self.conditional_block(node.body);
        self.conditional_block(node.orelse);
    }

    fn visit_stmt_async_for(&mut self, node: ast::StmtAsyncFor) {
        self.visit_expr(*node.target);
        self.visit_expr(*node.iter);
        self.conditional_block(node.body);
        self.conditional_block(node.orelse);
    }

    fn visit_stmt_while(&mut self, node: ast::StmtWhile) {
        self.visit_expr(*node.test);
        self.conditional_block(node.body);
        self.conditional_block(node.orelse);
    }

    fn visit_stmt_try(&mut self, node: ast::StmtTry) {
        if let Some(c) = self.conditional.last_mut() {
            *c += 1;
        }
        self.generic_visit_stmt_try(node);
        if let Some(c) = self.conditional.last_mut() {
            *c -= 1;
        }
    }

    fn visit_stmt_try_star(&mut self, node: ast::StmtTryStar) {
        if let Some(c) = self.conditional.last_mut() {
            *c += 1;
        }
        self.generic_visit_stmt_try_star(node);
        if let Some(c) = self.conditional.last_mut() {
            *c -= 1;
        }
    }

    fn visit_stmt_match(&mut self, node: ast::StmtMatch) {
        if let Some(c) = self.conditional.last_mut() {
            *c += 1;
        }
        self.generic_visit_stmt_match(node);
        if let Some(c) = self.conditional.last_mut() {
            *c -= 1;
        }
    }

    fn visit_excepthandler_except_handler(&mut self, node: ast::ExceptHandlerExceptHandler) {
        if let Some(name) = &node.name {
            let (at, _) = self.at(node.range);
            self.local(name, at);
        }
        self.generic_visit_excepthandler_except_handler(node);
    }

    // The generic visitor stops at these: `with ... as`, `match`/`case` and keyword arguments.
    fn visit_withitem(&mut self, node: ast::WithItem) {
        self.visit_expr(node.context_expr);
        if let Some(target) = node.optional_vars {
            self.visit_expr(*target);
        }
    }

    fn visit_match_case(&mut self, node: ast::MatchCase) {
        self.visit_pattern(node.pattern);
        if let Some(guard) = node.guard {
            self.visit_expr(*guard);
        }
        for stmt in node.body {
            self.visit_stmt(stmt);
        }
    }

    fn visit_pattern_match_as(&mut self, node: ast::PatternMatchAs) {
        if let Some(name) = &node.name {
            let (at, _) = self.at(node.range);
            self.local(name, at);
        }
        self.generic_visit_pattern_match_as(node);
    }

    fn visit_pattern_match_star(&mut self, node: ast::PatternMatchStar) {
        if let Some(name) = &node.name {
            let (at, _) = self.at(node.range);
            self.local(name, at);
        }
    }

    fn visit_pattern_match_mapping(&mut self, node: ast::PatternMatchMapping) {
        if let Some(rest) = &node.rest {
            let (at, _) = self.at(node.range);
            self.local(rest, at);
        }
        self.generic_visit_pattern_match_mapping(node);
    }

    fn visit_keyword(&mut self, node: ast::Keyword) {
        self.visit_expr(node.value);
    }

    fn visit_stmt_global(&mut self, node: ast::StmtGlobal) {
        if let Some(globals) = self.globals.last_mut() {
            globals.extend(node.names.iter().map(|n| n.to_string()));
        }
        self.top().globals.extend(node.names.iter().map(|n| n.to_string()));
    }

    fn visit_stmt_nonlocal(&mut self, node: ast::StmtNonlocal) {
        if let Some(globals) = self.globals.last_mut() {
            globals.extend(node.names.iter().map(|n| n.to_string()));
        }
    }
}

/// A method's owner is the class that contains it. The class spans its methods, so the writes
/// inside it are already in its declaration; writes are not a separate occurrence kind.
static OWNER: OwnerSyntax = OwnerSyntax {
    method_kinds: &["method"],
    owner_containers: &["class"],
    naming_container: None,
    owner_kinds: &[],
    receiver: "self",
    read: "attribute_access",
    write: None,
    literal: None,
};

/// Step 3 (RD-49): every lambda of a file, its whole range. Step 5b (RD-148, D3): every call of
/// `getattr`, `setattr`, `hasattr` or `delattr` written by name, with the fixed string of its second
/// argument when it is one, by the span of the name (the span of its `call_observed`).
#[derive(Default)]
struct Reads {
    offset: usize,
    lambdas: Vec<(usize, usize)>,
    dynamic: std::collections::BTreeMap<(usize, usize), (String, Option<String>)>,
    /// Step 5g (RD-253): the writes to an attribute of a dotted name (`CallFacts::attribute_writes`).
    writes: Vec<(String, String, usize)>,
}

impl Reads {
    /// Step 5g: a target that writes `a.n`, also inside a tuple, a list or a starred target.
    fn written(&mut self, target: &ast::Expr) {
        match target {
            ast::Expr::Attribute(a) => {
                if let Some(base) = Scopes::dotted(&a.value) {
                    self.writes.push((base, a.attr.to_string(), usize::from(a.range.start()) + self.offset));
                }
            }
            ast::Expr::Tuple(t) => t.elts.iter().for_each(|e| self.written(e)),
            ast::Expr::List(l) => l.elts.iter().for_each(|e| self.written(e)),
            ast::Expr::Starred(s) => self.written(&s.value),
            _ => {}
        }
    }
}

impl Visitor for Reads {
    fn visit_expr_lambda(&mut self, node: ast::ExprLambda) {
        self.lambdas.push((usize::from(node.range.start()) + self.offset, usize::from(node.range.end()) + self.offset));
        self.generic_visit_expr_lambda(node);
    }
    fn visit_expr_call(&mut self, node: ast::ExprCall) {
        if let ast::Expr::Name(name) = node.func.as_ref() {
            if crate::resolve::DYNAMIC_FUNCTIONS.contains(&name.id.as_str()) {
                let written = match node.args.get(1) {
                    Some(ast::Expr::Constant(c)) => match &c.value {
                        ast::Constant::Str(text) => Some(text.to_string()),
                        _ => None,
                    },
                    _ => None,
                };
                let span = (usize::from(name.range.start()) + self.offset, usize::from(name.range.end()) + self.offset);
                // Step 5g (RD-253): `setattr(a, "n", …)` and `delattr(a, "n")` write `a.n`.
                if let (true, Some(attr), Some(base)) = (matches!(name.id.as_str(), "setattr" | "delattr"), &written, node.args.first().and_then(Scopes::dotted)) {
                    self.writes.push((base, attr.clone(), span.0));
                }
                self.dynamic.insert(span, (name.id.to_string(), written));
            }
        }
        self.generic_visit_expr_call(node);
    }
    // Step 5g (RD-253): the writes to an attribute of a dotted name.
    fn visit_stmt_assign(&mut self, node: ast::StmtAssign) {
        for target in &node.targets {
            self.written(target);
        }
        self.generic_visit_stmt_assign(node);
    }
    fn visit_stmt_aug_assign(&mut self, node: ast::StmtAugAssign) {
        self.written(&node.target);
        self.generic_visit_stmt_aug_assign(node);
    }
    fn visit_stmt_ann_assign(&mut self, node: ast::StmtAnnAssign) {
        if node.value.is_some() {
            self.written(&node.target);
        }
        self.generic_visit_stmt_ann_assign(node);
    }
    fn visit_stmt_delete(&mut self, node: ast::StmtDelete) {
        for target in &node.targets {
            self.written(target);
        }
        self.generic_visit_stmt_delete(node);
    }
    // The default visitor stops at these; a lambda or a call can be inside any of them.
    fn visit_keyword(&mut self, node: ast::Keyword) {
        self.visit_expr(node.value);
    }
    fn visit_arguments(&mut self, node: ast::Arguments) {
        for arg in node.posonlyargs.into_iter().chain(node.args).chain(node.kwonlyargs) {
            if let Some(default) = arg.default {
                self.visit_expr(*default);
            }
        }
    }
    fn visit_comprehension(&mut self, node: ast::Comprehension) {
        self.visit_expr(node.iter);
        for condition in node.ifs {
            self.visit_expr(condition);
        }
    }
    fn visit_withitem(&mut self, node: ast::WithItem) {
        self.visit_expr(node.context_expr);
    }
    fn visit_match_case(&mut self, node: ast::MatchCase) {
        if let Some(guard) = node.guard {
            self.visit_expr(*guard);
        }
        for stmt in node.body {
            self.visit_stmt(stmt);
        }
    }
}

/// Why a file was not read: the code and the message of its diagnostic.
struct Unread {
    code: &'static str,
    message: String,
}

impl Python {
    /// The parser does not skip a UTF-8 BOM; the offset restores original bytes. The profile picks
    /// the reader (RD-240): rustpython-parser up to v11, ruff_python_parser through `tradutor` in v12.
    /// In v12, a construction the old tree does not hold is `python_construct_not_supported`, with the
    /// construction and its line in the message (RD-238, condition 5).
    fn parse(&self, text: &str) -> Result<(ast::Suite, usize), Unread> {
        let offset = if text.starts_with('\u{feff}') { 3 } else { 0 };
        let text = &text[offset..];
        let failed = |error: String| Unread { code: "python_parse_error", message: error };
        if !self.v12 {
            return ast::Suite::parse(text, "<source>").map(|suite| (suite, offset)).map_err(|e| failed(e.to_string()));
        }
        let read = ruff_python_parser::parse_module(text).map_err(|e| failed(e.to_string()))?;
        super::tradutor::suite(text, read.suite()).map(|suite| (suite, offset)).map_err(|u| Unread {
            code: "python_construct_not_supported",
            message: format!("{} at line {}", u.construct, u.line),
        })
    }
}

/// One pass collects declarations (when a source is given) and occurrences.
struct Walker<'a> {
    g6: bool,
    v5: bool,
    v6: bool,
    /// Step 3: whether symbols get an identity.
    ids: bool,
    source: Option<&'a Source>,
    bytes: &'a [u8],
    offset: usize,
    /// Enclosing declarations: name and whether it is a class.
    scope: Vec<(String, bool)>,
    symbols: Vec<Symbol>,
    chunks: Vec<Chunk>,
    found: Vec<Occurrence>,
    /// Fields already declared, by qualified name: a field is declared once per class.
    fields: std::collections::BTreeSet<String>,
    /// v5: names bound in each enclosing function (and lambda), and those it declares `global`
    /// or `nonlocal`. A local name is never a use of a module declaration.
    locals: Vec<Bound>,
}

/// Names a function binds anywhere in its body, Python's rule for what is local to it.
#[derive(Default)]
struct Bound {
    local: std::collections::BTreeSet<String>,
    global: std::collections::BTreeSet<String>,
}

impl<'a> Walker<'a> {
    fn new(python: &Python, source: Option<&'a Source>, bytes: &'a [u8], offset: usize) -> Self {
        Self { g6: python.g6, v5: python.v5, v6: python.v6, ids: python.v10, source, bytes, offset, scope: vec![], symbols: vec![], chunks: vec![], found: vec![],
            fields: Default::default(), locals: vec![] }
    }

    fn is_local(&self, name: &str) -> bool {
        self.locals.iter().any(|b| b.local.contains(name))
    }

    /// v5: a name read as a value (`Depends(get_db)`, `with _lock:`), unless it is local.
    fn reference(&mut self, name: &ast::ExprName) {
        if !self.is_local(&name.id) {
            self.push("name_reference", name.range, Some(name.id.to_string()));
        }
    }

    /// v5: an assignment target that writes a module name: the name itself when the function
    /// declares it `global`, or the container it indexes (`_cache[key] = v`). Returns whether
    /// the target was handled; otherwise it is visited as before.
    fn write(&mut self, target: &ast::Expr) -> bool {
        match target {
            ast::Expr::Name(n) if self.locals.last().is_some_and(|b| b.global.contains(n.id.as_str())) => {
                self.push("name_write", n.range, Some(n.id.to_string()));
                true
            }
            ast::Expr::Subscript(s) => match s.value.as_ref() {
                ast::Expr::Name(n) if !self.is_local(&n.id) => {
                    self.push("name_write", n.range, Some(n.id.to_string()));
                    self.visit_expr(*s.slice.clone());
                    true
                }
                _ => false,
            },
            _ => false,
        }
    }

    /// v5: a name assigned at module level is a module variable, declared by its first
    /// assignment. Returns whether the target declares one.
    fn module_variable(&mut self, target: &ast::Expr, statement: TextRange) -> bool {
        let ast::Expr::Name(n) = target else { return false };
        if !self.v5 || !self.scope.is_empty() {
            return false;
        }
        if self.fields.insert(n.id.to_string()) {
            self.declare_in(&[], "variable", &n.id, statement, &[]);
            return true;
        }
        false
    }

    /// v5: the iterable of a comprehension's first `for`.
    fn iterable(&mut self, generators: &[ast::Comprehension]) {
        if let Some(first) = generators.first() {
            self.push("loop_iterable", first.iter.range(), None);
        }
    }

    /// v5: a loop or `with` block, labelled by its head and spanning its body.
    fn block(&mut self, kind: &'static str, range: TextRange, head_end: TextRange) {
        let (start, end) = self.span(range);
        let (_, label_end) = self.span(head_end);
        self.found.push(Occurrence { kind, start, end, candidate: None, label_end: Some(label_end), rule: None });
    }

    /// The names a function body binds: parameters, assignment and loop targets, `with ... as`,
    /// `except ... as`, imports and nested definitions. Nested bodies are their own scopes.
    fn bound(arguments: &ast::Arguments, body: &[ast::Stmt]) -> Bound {
        let mut binder = Binder::default();
        let params = arguments.posonlyargs.iter().chain(&arguments.args).chain(&arguments.kwonlyargs).map(|a| &a.def);
        for arg in params.chain(arguments.vararg.as_deref()).chain(arguments.kwarg.as_deref()) {
            binder.0.local.insert(arg.arg.to_string());
        }
        for stmt in body {
            binder.visit_stmt(stmt.clone());
        }
        let Binder(mut bound) = binder;
        bound.local.retain(|n| !bound.global.contains(n));
        bound
    }

    fn span(&self, range: TextRange) -> (usize, usize) {
        (usize::from(range.start()) + self.offset, usize::from(range.end()) + self.offset)
    }

    /// The parsed range starts at `def`/`class`; decorators belong to the declaration too.
    fn declare(&mut self, kind: &str, name: &str, range: TextRange, decorators: &[ast::Expr]) {
        let scope: Vec<String> = self.scope.iter().map(|(n, _)| n.clone()).collect();
        self.declare_in(&scope, kind, name, range, decorators);
    }

    fn declare_in(&mut self, scope: &[String], kind: &str, name: &str, range: TextRange, decorators: &[ast::Expr]) {
        let Some(source) = self.source else { return };
        let (mut start, end) = self.span(range);
        if let Some(first) = decorators.first() {
            let (at, _) = self.span(first.range());
            start = self.bytes[..at].iter().rposition(|&b| b == b'@').unwrap_or(start).min(start);
        }
        let id = format!("{}:{}:{}:{}", source.id, kind, start, end);
        // Step 3 (RD-109, RD-110): the module between backticks, each enclosing class `C#` and
        // function `f().`; a property's setter and deleter by their role.
        let identity = self.ids.then(|| {
            use crate::identity::escape;
            let mut d = crate::identity::python_file(&source.path);
            for (i, name) in scope.iter().enumerate() {
                let class = self.scope.get(i).is_some_and(|(n, class)| n == name && *class);
                d += &format!("{}{}", escape(name), if class { "#" } else { "()." });
            }
            let role = decorators.iter().find_map(|x| match x {
                ast::Expr::Attribute(a) if matches!(a.attr.as_str(), "setter" | "deleter") => Some(a.attr.to_string()),
                _ => None,
            });
            d + &match (kind, role) {
                ("class", _) => format!("{}#", escape(name)),
                ("function" | "method", Some(role)) => format!("{}({role}).", escape(name)),
                ("function" | "method", None) => format!("{}().", escape(name)),
                _ => format!("{}.", escape(name)),
            }
        });
        let mut qualified: Vec<&str> = scope.iter().map(String::as_str).collect();
        qualified.push(name);
        // A naming convention observed (pytest), not evidence that a test ran.
        let is_test = name.starts_with("test") || name.starts_with("Test")
            || self.scope.iter().any(|(n, class)| *class && n.starts_with("Test"));
        self.symbols.push(Symbol {
            id: id.clone(),
            source_id: source.id.clone(),
            name: name.into(),
            qualified_name: qualified.join("."),
            kind: kind.into(),
            is_test,
            chunk_id: id.clone(),
            identity,
            order_dependent: false,
            test_criterion: None,
        });
        self.chunks.push(Chunk {
            id,
            source_id: source.id.clone(),
            start_byte: start,
            end_byte: end,
            start_line: crate::line_at(self.bytes, start),
            end_line: crate::line_at(self.bytes, end.saturating_sub(1)),
            sha256: hash(&self.bytes[start..end]),
        });
    }

    /// Step 4 (profile v11; RD-113, RD-126): the module as a symbol, spanning the whole file, with the
    /// identity of RD-113 (`` `hc.api.urls`/ ``). It owns only what no other declaration holds: the graph
    /// does not make it the container of the declarations of the file.
    fn module_symbol(&mut self) {
        let Some(source) = self.source else { return };
        let (start, end) = (0, self.bytes.len());
        let id = format!("{}:module:{start}:{end}", source.id);
        let stem = source.path.strip_suffix(".py").unwrap_or(&source.path);
        let mut parts: Vec<&str> = stem.split('/').collect();
        if parts.len() > 1 && parts.last() == Some(&"__init__") {
            parts.pop();
        }
        let name = parts.join(".");
        self.symbols.push(Symbol {
            id: id.clone(),
            source_id: source.id.clone(),
            name: name.clone(),
            qualified_name: name,
            kind: "module".into(),
            is_test: false,
            chunk_id: id.clone(),
            identity: self.ids.then(|| crate::identity::python_file(&source.path)),
            order_dependent: false,
            test_criterion: None,
        });
        self.chunks.push(Chunk {
            id,
            source_id: source.id.clone(),
            start_byte: start,
            end_byte: end,
            start_line: crate::line_at(self.bytes, start),
            end_line: crate::line_at(self.bytes, end.saturating_sub(1)),
            sha256: hash(&self.bytes[start..end]),
        });
    }

    fn function(&mut self, name: &str, range: TextRange, decorators: &[ast::Expr], returns: Option<&ast::Expr>) {
        let kind = if self.scope.last().is_some_and(|(_, class)| *class) { "method" } else { "function" };
        self.declare(kind, name, range, decorators);
        if let Some(returns) = returns {
            self.push("declared_return", returns.range(), None);
            self.annotation(returns);
        }
    }

    /// G6 fields: names assigned in a class body, and `self.<name>` assigned in its `__init__`.
    /// Returns whether the target declares a field, so it is not observed as an access of itself.
    fn field(&mut self, target: &ast::Expr, statement: TextRange) -> bool {
        if !self.g6 {
            return false;
        }
        let depth = self.scope.len();
        let in_class_body = self.scope.last().is_some_and(|(_, class)| *class);
        let in_init = depth >= 2 && self.scope[depth - 1].0 == "__init__" && !self.scope[depth - 1].1 && self.scope[depth - 2].1;
        let name = match target {
            ast::Expr::Name(n) if in_class_body => n.id.to_string(),
            ast::Expr::Attribute(a) if in_init && matches!(a.value.as_ref(), ast::Expr::Name(n) if n.id.as_str() == "self") => {
                a.attr.to_string()
            }
            _ => return false,
        };
        let class: Vec<String> = self.scope[..if in_init { depth - 1 } else { depth }].iter().map(|(n, _)| n.clone()).collect();
        // A later assignment of the same field is a write to it, not a second declaration.
        if self.fields.insert(format!("{}.{}", class.join("."), name)) {
            self.declare_in(&class, "field", &name, statement, &[]);
            return true;
        }
        false
    }

    fn push(&mut self, kind: &'static str, range: TextRange, candidate: Option<String>) {
        let (start, end) = self.span(range);
        self.found.push(Occurrence { kind, start, end, candidate, label_end: None, rule: None });
    }

    /// Names written in an annotation or base list; candidates, never resolved types.
    fn annotation(&mut self, expr: &ast::Expr) {
        match expr {
            ast::Expr::Name(n) => self.push("type_reference", n.range, Some(n.id.to_string())),
            ast::Expr::Attribute(a) => self.push("type_reference", a.range, Some(a.attr.to_string())),
            ast::Expr::Subscript(s) => {
                self.annotation(&s.value);
                self.annotation(&s.slice);
            }
            ast::Expr::Tuple(t) => t.elts.iter().for_each(|e| self.annotation(e)),
            ast::Expr::List(l) => l.elts.iter().for_each(|e| self.annotation(e)),
            ast::Expr::BinOp(b) => {
                self.annotation(&b.left);
                self.annotation(&b.right);
            }
            // Forward reference written as a string, e.g. "Node".
            ast::Expr::Constant(c) => {
                if let ast::Constant::Str(text) = &c.value {
                    if !text.is_empty() && text.chars().all(|ch| ch.is_alphanumeric() || ch == '_') {
                        self.push("type_reference", c.range, Some(text.clone()));
                    }
                }
            }
            _ => {}
        }
    }

    /// Names bound by assignment targets; attributes and subscripts are not local bindings.
    fn binding(&mut self, target: &ast::Expr) {
        match target {
            ast::Expr::Name(n) => self.push("local_binding", n.range, None),
            ast::Expr::Tuple(t) => t.elts.iter().for_each(|e| self.binding(e)),
            ast::Expr::List(l) => l.elts.iter().for_each(|e| self.binding(e)),
            ast::Expr::Starred(s) => self.binding(&s.value),
            _ => {}
        }
    }

    /// v6: a function's parameters in order, labelled by the name: `parameter` when a call may
    /// fill it by position, `keyword_parameter` after `*` or `*args`. `*args` and `**kwargs`
    /// themselves are not recorded.
    fn parameters(&mut self, arguments: &ast::Arguments) {
        let positional = arguments.posonlyargs.iter().chain(&arguments.args).map(|a| ("parameter", &a.def));
        let keyword = arguments.kwonlyargs.iter().map(|a| ("keyword_parameter", &a.def));
        for (kind, arg) in positional.chain(keyword) {
            let (start, end) = self.span(arg.range);
            self.found.push(Occurrence { kind, start, end, candidate: None, label_end: Some(start + arg.arg.len()), rule: None });
        }
    }

    /// v6: a plain name bound to a list inside a function (`x = [...]`, a list comprehension,
    /// `list(...)` or `sorted(...)`). Searching it with `in` walks the list.
    fn list_binding(&mut self, target: &ast::Expr, value: &ast::Expr) {
        let ast::Expr::Name(n) = target else { return };
        let is_list = match value {
            ast::Expr::List(_) | ast::Expr::ListComp(_) => true,
            ast::Expr::Call(c) => matches!(c.func.as_ref(), ast::Expr::Name(f) if matches!(f.id.as_str(), "list" | "sorted")),
            _ => false,
        };
        if self.v6 && is_list && !self.locals.is_empty() {
            self.push("list_binding", n.range, None);
        }
    }
}

impl Visitor for Walker<'_> {
    fn visit_stmt_function_def(&mut self, node: ast::StmtFunctionDef) {
        self.function(&node.name, node.range, &node.decorator_list, node.returns.as_deref());
        self.scope.push((node.name.to_string(), false));
        if self.v5 {
            self.locals.push(Self::bound(&node.args, &node.body));
        }
        if self.v6 {
            self.parameters(&node.args);
        }
        self.generic_visit_stmt_function_def(node);
        if self.v5 {
            self.locals.pop();
        }
        self.scope.pop();
    }

    fn visit_stmt_async_function_def(&mut self, node: ast::StmtAsyncFunctionDef) {
        self.function(&node.name, node.range, &node.decorator_list, node.returns.as_deref());
        self.scope.push((node.name.to_string(), false));
        if self.v5 {
            self.locals.push(Self::bound(&node.args, &node.body));
        }
        if self.v6 {
            self.parameters(&node.args);
        }
        self.generic_visit_stmt_async_function_def(node);
        if self.v5 {
            self.locals.pop();
        }
        self.scope.pop();
    }

    fn visit_expr_lambda(&mut self, node: ast::ExprLambda) {
        if !self.v5 {
            return self.generic_visit_expr_lambda(node);
        }
        self.locals.push(Self::bound(&node.args, &[]));
        self.visit_expr(*node.body);
        self.locals.pop();
    }

    fn visit_expr_name(&mut self, node: ast::ExprName) {
        // Stores are bindings or `write`s, seen from their statement.
        if self.v5 && matches!(node.ctx, ast::ExprContext::Load) {
            self.reference(&node);
        }
    }

    fn visit_stmt_aug_assign(&mut self, node: ast::StmtAugAssign) {
        if !self.v5 || !self.write(&node.target) {
            self.visit_expr(*node.target);
        }
        self.visit_expr(*node.value);
    }

    // The iterable of a `for` runs once, before the loop: it is its own occurrence.
    fn visit_stmt_for(&mut self, node: ast::StmtFor) {
        self.binding(&node.target);
        if self.v5 {
            self.block("loop", node.range, node.iter.range());
            self.push("loop_iterable", node.iter.range(), None);
        }
        self.generic_visit_stmt_for(node);
    }

    fn visit_stmt_async_for(&mut self, node: ast::StmtAsyncFor) {
        self.binding(&node.target);
        if self.v5 {
            self.block("loop", node.range, node.iter.range());
            self.push("loop_iterable", node.iter.range(), None);
        }
        self.generic_visit_stmt_async_for(node);
    }

    fn visit_stmt_while(&mut self, node: ast::StmtWhile) {
        if self.v5 {
            self.block("loop", node.range, node.test.range());
        }
        self.generic_visit_stmt_while(node);
    }

    fn visit_stmt_with(&mut self, node: ast::StmtWith) {
        if let (true, Some(last)) = (self.v5, node.items.last()) {
            self.block("with_block", node.range, last.optional_vars.as_deref().unwrap_or(&last.context_expr).range());
        }
        self.generic_visit_stmt_with(node);
    }

    fn visit_stmt_async_with(&mut self, node: ast::StmtAsyncWith) {
        if let (true, Some(last)) = (self.v5, node.items.last()) {
            self.block("with_block", node.range, last.optional_vars.as_deref().unwrap_or(&last.context_expr).range());
        }
        self.generic_visit_stmt_async_with(node);
    }

    // A comprehension is a loop written as an expression; its whole text is its label. The
    // iterable of its first `for` runs once, outside the loop.
    fn visit_expr_list_comp(&mut self, node: ast::ExprListComp) {
        if self.v5 {
            self.block("loop", node.range, node.range);
            self.iterable(&node.generators);
        }
        self.generic_visit_expr_list_comp(node);
    }

    fn visit_expr_set_comp(&mut self, node: ast::ExprSetComp) {
        if self.v5 {
            self.block("loop", node.range, node.range);
            self.iterable(&node.generators);
        }
        self.generic_visit_expr_set_comp(node);
    }

    fn visit_expr_dict_comp(&mut self, node: ast::ExprDictComp) {
        if self.v5 {
            self.block("loop", node.range, node.range);
            self.iterable(&node.generators);
        }
        self.generic_visit_expr_dict_comp(node);
    }

    fn visit_expr_generator_exp(&mut self, node: ast::ExprGeneratorExp) {
        if self.v5 {
            self.block("loop", node.range, node.range);
            self.iterable(&node.generators);
        }
        self.generic_visit_expr_generator_exp(node);
    }

    fn visit_stmt_class_def(&mut self, node: ast::StmtClassDef) {
        self.declare("class", &node.name, node.range, &node.decorator_list);
        // G6: bases are their own occurrence kind, so inheritance is told apart from annotations.
        for base in &node.bases {
            match (self.g6, base) {
                (true, ast::Expr::Name(n)) => self.push("base_class", n.range, Some(n.id.to_string())),
                (true, ast::Expr::Attribute(a)) => self.push("base_class", a.range, Some(a.attr.to_string())),
                _ => self.annotation(base),
            }
        }
        self.scope.push((node.name.to_string(), true));
        self.generic_visit_stmt_class_def(node);
        self.scope.pop();
    }

    fn visit_stmt_assign(&mut self, node: ast::StmtAssign) {
        node.targets.iter().for_each(|t| self.binding(t));
        node.targets.iter().for_each(|t| self.list_binding(t, &node.value));
        if !self.g6 {
            return self.generic_visit_stmt_assign(node);
        }
        // A target that declares a field is not also an access to that field. With several
        // targets (`x = y = 0`) each field spans its own name, so their records stay distinct.
        let several = node.targets.len() > 1;
        for target in node.targets {
            let range = if several { target.range() } else { node.range };
            if !self.field(&target, range) && !self.module_variable(&target, range) && !(self.v5 && self.write(&target)) {
                self.visit_expr(target);
            }
        }
        self.visit_expr(*node.value);
    }

    fn visit_stmt_ann_assign(&mut self, node: ast::StmtAnnAssign) {
        self.binding(&node.target);
        if let Some(value) = &node.value {
            self.list_binding(&node.target, value);
        }
        self.annotation(&node.annotation);
        if !self.g6 {
            return self.generic_visit_stmt_ann_assign(node);
        }
        // The annotation is already a type reference; only target and value are visited.
        if !self.field(&node.target, node.range) && !self.module_variable(&node.target, node.range) && !(self.v5 && self.write(&node.target)) {
            self.visit_expr(*node.target);
        }
        if let Some(value) = node.value {
            self.visit_expr(*value);
        }
    }

    // v6: `x in name` and `x not in name`, a membership test on a plain name. Whether that walks
    // a list is the inventory's question, from how the name is bound.
    fn visit_expr_compare(&mut self, node: ast::ExprCompare) {
        let membership = matches!(node.ops.as_slice(), [ast::CmpOp::In | ast::CmpOp::NotIn])
            && matches!(node.comparators.as_slice(), [ast::Expr::Name(_)]);
        if self.v6 && membership {
            self.push("membership", node.range, None);
        }
        self.generic_visit_expr_compare(node);
    }

    fn visit_expr_attribute(&mut self, node: ast::ExprAttribute) {
        if self.g6 {
            self.push("attribute_access", node.range, Some(node.attr.to_string()));
        }
        self.generic_visit_expr_attribute(node);
    }

    fn visit_expr_call(&mut self, node: ast::ExprCall) {
        // Keep receiver and arguments; no receiver type or target is inferred.
        if !self.g6 {
            match node.func.as_ref() {
                ast::Expr::Attribute(_) => self.push("method_call_observed", node.range, None),
                func => self.push("call_observed", func.range(), None),
            }
            return self.generic_visit_expr_call(node);
        }
        // G6: the written callee name is a candidate. A called attribute is a call, not also an
        // attribute access, so only its receiver is visited.
        match *node.func {
            ast::Expr::Attribute(a) => {
                self.push("method_call_observed", node.range, Some(a.attr.to_string()));
                self.visit_expr(*a.value);
            }
            func => {
                let name = match &func {
                    ast::Expr::Name(n) => Some(n.id.to_string()),
                    _ => None,
                };
                self.push("call_observed", func.range(), name);
                // v5: a called name is the call; it is not also a name used as a value.
                if !(self.v5 && matches!(func, ast::Expr::Name(_))) {
                    self.visit_expr(func);
                }
            }
        }
        node.args.into_iter().for_each(|a| self.visit_expr(a));
        node.keywords.into_iter().for_each(|k| self.visit_keyword(k));
    }

    // The generated visitor leaves these empty; without them nested calls and defs are missed.
    fn visit_arguments(&mut self, node: ast::Arguments) {
        let with_defaults = node.posonlyargs.into_iter().chain(node.args).chain(node.kwonlyargs);
        for arg in with_defaults {
            self.visit_arg(arg.def);
            if let Some(default) = arg.default {
                self.visit_expr(*default);
            }
        }
        for arg in node.vararg.into_iter().chain(node.kwarg) {
            self.visit_arg(*arg);
        }
    }

    fn visit_arg(&mut self, node: ast::Arg) {
        if let Some(annotation) = &node.annotation {
            self.annotation(annotation);
        }
    }

    fn visit_keyword(&mut self, node: ast::Keyword) {
        // v5: `User(email=...)` fills a field named `email`, by the written name.
        if let (true, Some(arg)) = (self.v5, &node.arg) {
            self.push("keyword_argument", node.range, Some(arg.to_string()));
        }
        self.visit_expr(node.value);
    }

    fn visit_withitem(&mut self, node: ast::WithItem) {
        if let Some(target) = &node.optional_vars {
            self.binding(target);
        }
        self.visit_expr(node.context_expr);
    }

    fn visit_match_case(&mut self, node: ast::MatchCase) {
        if let Some(guard) = node.guard {
            self.visit_expr(*guard);
        }
        for stmt in node.body {
            self.visit_stmt(stmt);
        }
    }

    fn visit_comprehension(&mut self, node: ast::Comprehension) {
        self.binding(&node.target);
        self.visit_expr(node.iter);
        for condition in node.ifs {
            self.visit_expr(condition);
        }
    }
}

/// Collects what a function body binds (see `Walker::bound`). Nested functions, classes and
/// lambdas bind only their own name here; their bodies are scopes of their own.
#[derive(Default)]
struct Binder(Bound);

impl Visitor for Binder {
    fn visit_stmt_function_def(&mut self, node: ast::StmtFunctionDef) {
        self.0.local.insert(node.name.to_string());
    }

    fn visit_stmt_async_function_def(&mut self, node: ast::StmtAsyncFunctionDef) {
        self.0.local.insert(node.name.to_string());
    }

    fn visit_stmt_class_def(&mut self, node: ast::StmtClassDef) {
        self.0.local.insert(node.name.to_string());
    }

    fn visit_stmt_global(&mut self, node: ast::StmtGlobal) {
        self.0.global.extend(node.names.iter().map(|n| n.to_string()));
    }

    fn visit_stmt_nonlocal(&mut self, node: ast::StmtNonlocal) {
        self.0.global.extend(node.names.iter().map(|n| n.to_string()));
    }

    fn visit_expr_lambda(&mut self, _node: ast::ExprLambda) {}

    fn visit_expr_name(&mut self, node: ast::ExprName) {
        if !matches!(node.ctx, ast::ExprContext::Load) {
            self.0.local.insert(node.id.to_string());
        }
    }

    fn visit_alias(&mut self, node: ast::Alias) {
        // `import a.b` binds `a`; `import a.b as c` and `from a import b as c` bind `c`.
        let name = node.asname.as_ref().map_or_else(|| node.name.split('.').next().unwrap_or_default().to_owned(), |a| a.to_string());
        self.0.local.insert(name);
    }

    fn visit_excepthandler_except_handler(&mut self, node: ast::ExceptHandlerExceptHandler) {
        if let Some(name) = &node.name {
            self.0.local.insert(name.to_string());
        }
        self.generic_visit_excepthandler_except_handler(node);
    }

    fn visit_withitem(&mut self, node: ast::WithItem) {
        if let Some(target) = node.optional_vars {
            self.visit_expr(*target);
        }
    }

    fn visit_comprehension(&mut self, node: ast::Comprehension) {
        self.visit_expr(node.target);
    }

    fn visit_match_case(&mut self, node: ast::MatchCase) {
        for stmt in node.body {
            self.visit_stmt(stmt);
        }
    }
}
