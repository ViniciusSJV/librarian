//! Step 5f2 (RD-239): the Ruff tree (ruff_python_ast 0.0.24) written as the rustpython-ast 0.4.0 tree,
//! in its conventions: a `def`/`class` starts at the word, not at the `@`; an `elif` is an `if` inside
//! the `orelse`. The extractor reads only the old tree, and does not change.
//!
//! What the old tree cannot hold refuses the whole file (RD-238, condition 5), never silently: a
//! t-string and a default of a type parameter, with or without a call. The value of a number or of
//! bytes, the conversion of an f-string field and the value of a `match` singleton are not copied:
//! the extractor does not read them.
use ruff_python_ast as r;
use ruff_text_size::Ranged;
use rustpython_ast::{self as a, text_size::{TextRange, TextSize}};
use std::cell::Cell;

/// A construction the old tree does not hold: what it is and its 1-based line.
#[derive(Debug, PartialEq)]
pub(super) struct Unsupported {
    pub construct: &'static str,
    pub line: usize,
}

/// The file's statements, or the first construction (in text order) the old tree does not hold.
pub(super) fn suite(text: &str, body: &[r::Stmt]) -> Result<Vec<a::Stmt>, Unsupported> {
    let t = T { text, unsupported: Cell::new(None) };
    let stmts = t.stmts(body);
    match t.unsupported.get() {
        None => Ok(stmts),
        Some((at, construct)) => Err(Unsupported { construct, line: line(text, at) }),
    }
}

/// Lines end at `\n`, `\r\n` or a lone `\r`, as in Python.
fn line(text: &str, at: usize) -> usize {
    let before = &text.as_bytes()[..at.min(text.len())];
    1 + before.iter().enumerate().filter(|(i, b)| **b == b'\n' || (**b == b'\r' && before.get(i + 1) != Some(&b'\n'))).count()
}

struct T<'t> {
    text: &'t str,
    /// The earliest construction found that the old tree does not hold: its offset and name.
    unsupported: Cell<Option<(usize, &'static str)>>,
}

fn range(x: ruff_text_size::TextRange) -> TextRange {
    TextRange::new(TextSize::from(u32::from(x.start())), TextSize::from(u32::from(x.end())))
}
fn id(x: &r::Identifier) -> a::Identifier {
    a::Identifier::new(x.as_str())
}
fn ctx(x: r::ExprContext) -> a::ExprContext {
    match x {
        r::ExprContext::Store => a::ExprContext::Store,
        r::ExprContext::Del => a::ExprContext::Del,
        _ => a::ExprContext::Load,
    }
}
fn op(x: r::Operator) -> a::Operator {
    use {a::Operator as A, r::Operator as R};
    match x {
        R::Add => A::Add, R::Sub => A::Sub, R::Mult => A::Mult, R::MatMult => A::MatMult, R::Div => A::Div,
        R::Mod => A::Mod, R::Pow => A::Pow, R::LShift => A::LShift, R::RShift => A::RShift, R::BitOr => A::BitOr,
        R::BitXor => A::BitXor, R::BitAnd => A::BitAnd, R::FloorDiv => A::FloorDiv,
    }
}
fn cmp(x: &r::CmpOp) -> a::CmpOp {
    use {a::CmpOp as A, r::CmpOp as R};
    match x {
        R::Eq => A::Eq, R::NotEq => A::NotEq, R::Lt => A::Lt, R::LtE => A::LtE, R::Gt => A::Gt, R::GtE => A::GtE,
        R::Is => A::Is, R::IsNot => A::IsNot, R::In => A::In, R::NotIn => A::NotIn,
    }
}
fn constant(at: ruff_text_size::TextRange, value: a::Constant) -> a::Expr {
    a::Expr::Constant(a::ExprConstant { range: range(at), value, kind: None })
}

impl T<'_> {
    /// Keeps the earliest construction the old tree does not hold.
    fn refuse(&self, at: ruff_text_size::TextRange, construct: &'static str) {
        let at = usize::from(at.start());
        if self.unsupported.get().is_none_or(|(first, _)| at < first) {
            self.unsupported.set(Some((at, construct)));
        }
    }
    fn stmts(&self, body: &[r::Stmt]) -> Vec<a::Stmt> {
        body.iter().filter_map(|s| self.stmt(s)).collect()
    }
    fn exprs<'e>(&self, xs: impl IntoIterator<Item = &'e r::Expr>) -> Vec<a::Expr> {
        xs.into_iter().map(|e| self.expr(e)).collect()
    }
    fn boxed(&self, e: &r::Expr) -> Box<a::Expr> {
        Box::new(self.expr(e))
    }
    fn maybe(&self, e: &Option<Box<r::Expr>>) -> Option<Box<a::Expr>> {
        e.as_deref().map(|e| self.boxed(e))
    }

    /// The range from the `def`, `async` or `class` word: after the last decorator, blanks and comments.
    fn headed(&self, whole: ruff_text_size::TextRange, decorators: &[r::Decorator]) -> TextRange {
        let Some(last) = decorators.last() else { return range(whole) };
        let bytes = self.text.as_bytes();
        let mut at = usize::from(last.end());
        loop {
            match bytes.get(at) {
                Some(b'#') => while bytes.get(at).is_some_and(|b| *b != b'\n') { at += 1 },
                // `@(x)`: the parenthesis that closes the decorator is not in the expression.
                Some(b' ' | b'\t' | b'\r' | b'\n' | b'\\' | 0x0c | b')') => at += 1,
                _ => break,
            }
        }
        TextRange::new(TextSize::from(at as u32), TextSize::from(u32::from(whole.end())))
    }
    fn decorators(&self, xs: &[r::Decorator]) -> Vec<a::Expr> {
        xs.iter().map(|d| self.expr(&d.expression)).collect()
    }
    fn arg(&self, p: &r::Parameter) -> a::Arg {
        // `*args` starts at the name, not at the star.
        let at = TextRange::new(range(p.name.range).start(), range(p.range).end());
        a::Arg { range: at, arg: id(&p.name), annotation: self.maybe(&p.annotation), type_comment: None }
    }
    fn parameters(&self, p: Option<&r::Parameters>) -> Box<a::Arguments> {
        let with = |xs: &[r::ParameterWithDefault]| xs.iter().map(|x| a::ArgWithDefault {
            range: Default::default(), def: self.arg(&x.parameter), default: self.maybe(&x.default) }).collect();
        Box::new(match p {
            None => a::Arguments { range: Default::default(), posonlyargs: vec![], args: vec![], vararg: None, kwonlyargs: vec![], kwarg: None },
            Some(p) => a::Arguments {
                range: Default::default(), posonlyargs: with(&p.posonlyargs), args: with(&p.args), kwonlyargs: with(&p.kwonlyargs),
                vararg: p.vararg.as_deref().map(|x| Box::new(self.arg(x))), kwarg: p.kwarg.as_deref().map(|x| Box::new(self.arg(x))),
            },
        })
    }
    fn type_params(&self, p: &Option<Box<r::TypeParams>>) -> Vec<a::TypeParam> {
        p.iter().flat_map(|p| p.type_params.iter()).map(|p| {
            // The old tree has no default (PEP 696): with a call or without, the file is refused.
            let default = match p {
                r::TypeParam::TypeVar(x) => &x.default,
                r::TypeParam::ParamSpec(x) => &x.default,
                r::TypeParam::TypeVarTuple(x) => &x.default,
            };
            if let Some(d) = default {
                self.refuse(d.range(), "type parameter default");
            }
            p
        }).map(|p| match p {
            r::TypeParam::TypeVar(x) => a::TypeParam::TypeVar(a::TypeParamTypeVar { range: range(x.range), name: id(&x.name), bound: self.maybe(&x.bound) }),
            r::TypeParam::ParamSpec(x) => a::TypeParam::ParamSpec(a::TypeParamParamSpec { range: range(x.range), name: id(&x.name) }),
            r::TypeParam::TypeVarTuple(x) => a::TypeParam::TypeVarTuple(a::TypeParamTypeVarTuple { range: range(x.range), name: id(&x.name) }),
        }).collect()
    }
    fn keywords(&self, xs: &[r::Keyword]) -> Vec<a::Keyword> {
        xs.iter().map(|k| a::Keyword { range: range(k.range), arg: k.arg.as_ref().map(id), value: self.expr(&k.value) }).collect()
    }
    fn aliases(&self, xs: &[r::Alias]) -> Vec<a::Alias> {
        xs.iter().map(|x| a::Alias { range: range(x.range), name: id(&x.name), asname: x.asname.as_ref().map(id) }).collect()
    }
    fn generators(&self, xs: &[r::Comprehension]) -> Vec<a::Comprehension> {
        xs.iter().map(|g| a::Comprehension { range: Default::default(), target: self.expr(&g.target), iter: self.expr(&g.iter), ifs: self.exprs(&g.ifs), is_async: g.is_async }).collect()
    }
    fn orelse(&self, clauses: &[r::ElifElseClause]) -> Vec<a::Stmt> {
        let Some((first, rest)) = clauses.split_first() else { return vec![] };
        let Some(test) = &first.test else { return self.stmts(&first.body) };
        let end = clauses.last().map_or(first.range.end(), |c| c.range.end());
        vec![a::Stmt::If(a::StmtIf { range: range(ruff_text_size::TextRange::new(first.range.start(), end)), test: self.boxed(test), body: self.stmts(&first.body), orelse: self.orelse(rest) })]
    }

    fn stmt(&self, s: &r::Stmt) -> Option<a::Stmt> {
        use {a::Stmt as A, r::Stmt as R};
        Some(match s {
            R::FunctionDef(f) => {
                let (at, name, args, body) = (self.headed(f.range, &f.decorator_list), id(&f.name), self.parameters(Some(&f.parameters)), self.stmts(&f.body));
                let (decorator_list, returns, type_params) = (self.decorators(&f.decorator_list), self.maybe(&f.returns), self.type_params(&f.type_params));
                if f.is_async {
                    A::AsyncFunctionDef(a::StmtAsyncFunctionDef { range: at, name, args, body, decorator_list, returns, type_comment: None, type_params })
                } else {
                    A::FunctionDef(a::StmtFunctionDef { range: at, name, args, body, decorator_list, returns, type_comment: None, type_params })
                }
            }
            R::ClassDef(c) => A::ClassDef(a::StmtClassDef {
                range: self.headed(c.range, &c.decorator_list), name: id(&c.name),
                bases: c.arguments.as_ref().map_or(vec![], |x| self.exprs(&x.args)),
                keywords: c.arguments.as_ref().map_or(vec![], |x| self.keywords(&x.keywords)),
                body: self.stmts(&c.body), decorator_list: self.decorators(&c.decorator_list), type_params: self.type_params(&c.type_params),
            }),
            R::Return(x) => A::Return(a::StmtReturn { range: range(x.range), value: self.maybe(&x.value) }),
            R::Delete(x) => A::Delete(a::StmtDelete { range: range(x.range), targets: self.exprs(&x.targets) }),
            R::TypeAlias(x) => A::TypeAlias(a::StmtTypeAlias { range: range(x.range), name: self.boxed(&x.name), type_params: self.type_params(&x.type_params), value: self.boxed(&x.value) }),
            R::Assign(x) => A::Assign(a::StmtAssign { range: range(x.range), targets: self.exprs(&x.targets), value: self.boxed(&x.value), type_comment: None }),
            R::AugAssign(x) => A::AugAssign(a::StmtAugAssign { range: range(x.range), target: self.boxed(&x.target), op: op(x.op), value: self.boxed(&x.value) }),
            R::AnnAssign(x) => A::AnnAssign(a::StmtAnnAssign { range: range(x.range), target: self.boxed(&x.target), annotation: self.boxed(&x.annotation), value: self.maybe(&x.value), simple: x.simple }),
            R::For(x) => {
                let (at, target, iter, body, orelse) = (range(x.range), self.boxed(&x.target), self.boxed(&x.iter), self.stmts(&x.body), self.stmts(&x.orelse));
                if x.is_async {
                    A::AsyncFor(a::StmtAsyncFor { range: at, target, iter, body, orelse, type_comment: None })
                } else {
                    A::For(a::StmtFor { range: at, target, iter, body, orelse, type_comment: None })
                }
            }
            R::While(x) => A::While(a::StmtWhile { range: range(x.range), test: self.boxed(&x.test), body: self.stmts(&x.body), orelse: self.stmts(&x.orelse) }),
            R::If(x) => A::If(a::StmtIf { range: range(x.range), test: self.boxed(&x.test), body: self.stmts(&x.body), orelse: self.orelse(&x.elif_else_clauses) }),
            R::With(x) => {
                let items = x.items.iter().map(|i| a::WithItem { range: Default::default(), context_expr: self.expr(&i.context_expr), optional_vars: self.maybe(&i.optional_vars) }).collect();
                let (at, body) = (range(x.range), self.stmts(&x.body));
                if x.is_async {
                    A::AsyncWith(a::StmtAsyncWith { range: at, items, body, type_comment: None })
                } else {
                    A::With(a::StmtWith { range: at, items, body, type_comment: None })
                }
            }
            R::Match(x) => A::Match(a::StmtMatch {
                range: range(x.range), subject: self.boxed(&x.subject),
                cases: x.cases.iter().map(|c| a::MatchCase { range: Default::default(), pattern: self.pattern(&c.pattern), guard: self.maybe(&c.guard), body: self.stmts(&c.body) }).collect(),
            }),
            R::Raise(x) => A::Raise(a::StmtRaise { range: range(x.range), exc: self.maybe(&x.exc), cause: self.maybe(&x.cause) }),
            R::Try(x) => {
                let handlers = x.handlers.iter().map(|r::ExceptHandler::ExceptHandler(h)| a::ExceptHandler::ExceptHandler(a::ExceptHandlerExceptHandler {
                    range: range(h.range), type_: self.maybe(&h.type_), name: h.name.as_ref().map(id), body: self.stmts(&h.body) })).collect();
                let (at, body, orelse, finalbody) = (range(x.range), self.stmts(&x.body), self.stmts(&x.orelse), self.stmts(&x.finalbody));
                if x.is_star {
                    A::TryStar(a::StmtTryStar { range: at, body, handlers, orelse, finalbody })
                } else {
                    A::Try(a::StmtTry { range: at, body, handlers, orelse, finalbody })
                }
            }
            R::Assert(x) => A::Assert(a::StmtAssert { range: range(x.range), test: self.boxed(&x.test), msg: self.maybe(&x.msg) }),
            R::Import(x) => A::Import(a::StmtImport { range: range(x.range), names: self.aliases(&x.names) }),
            R::ImportFrom(x) => A::ImportFrom(a::StmtImportFrom { range: range(x.range), module: x.module.as_ref().map(id), names: self.aliases(&x.names), level: Some(a::Int::new(x.level)) }),
            R::Global(x) => A::Global(a::StmtGlobal { range: range(x.range), names: x.names.iter().map(id).collect() }),
            R::Nonlocal(x) => A::Nonlocal(a::StmtNonlocal { range: range(x.range), names: x.names.iter().map(id).collect() }),
            R::Expr(x) => A::Expr(a::StmtExpr { range: range(x.range), value: self.boxed(&x.value) }),
            R::Pass(x) => A::Pass(a::StmtPass { range: range(x.range) }),
            R::Break(x) => A::Break(a::StmtBreak { range: range(x.range) }),
            R::Continue(x) => A::Continue(a::StmtContinue { range: range(x.range) }),
            R::IpyEscapeCommand(_) => return None,
        })
    }

    fn expr(&self, e: &r::Expr) -> a::Expr {
        use {a::Expr as A, r::Expr as R};
        let at = range(e.range());
        match e {
            R::BoolOp(x) => A::BoolOp(a::ExprBoolOp { range: at, op: if matches!(x.op, r::BoolOp::And) { a::BoolOp::And } else { a::BoolOp::Or }, values: self.exprs(&x.values) }),
            R::Named(x) => A::NamedExpr(a::ExprNamedExpr { range: at, target: self.boxed(&x.target), value: self.boxed(&x.value) }),
            R::BinOp(x) => A::BinOp(a::ExprBinOp { range: at, left: self.boxed(&x.left), op: op(x.op), right: self.boxed(&x.right) }),
            R::UnaryOp(x) => A::UnaryOp(a::ExprUnaryOp {
                range: at, operand: self.boxed(&x.operand),
                op: match x.op { r::UnaryOp::Invert => a::UnaryOp::Invert, r::UnaryOp::Not => a::UnaryOp::Not, r::UnaryOp::UAdd => a::UnaryOp::UAdd, r::UnaryOp::USub => a::UnaryOp::USub },
            }),
            R::Lambda(x) => A::Lambda(a::ExprLambda { range: at, args: self.parameters(x.parameters.as_deref()), body: self.boxed(&x.body) }),
            R::If(x) => A::IfExp(a::ExprIfExp { range: at, test: self.boxed(&x.test), body: self.boxed(&x.body), orelse: self.boxed(&x.orelse) }),
            R::Dict(x) => A::Dict(a::ExprDict { range: at, keys: x.items.iter().map(|i| i.key.as_ref().map(|k| self.expr(k))).collect(), values: x.items.iter().map(|i| self.expr(&i.value)).collect() }),
            R::Set(x) => A::Set(a::ExprSet { range: at, elts: self.exprs(&x.elts) }),
            R::ListComp(x) => A::ListComp(a::ExprListComp { range: at, elt: self.boxed(&x.elt), generators: self.generators(&x.generators) }),
            R::SetComp(x) => A::SetComp(a::ExprSetComp { range: at, elt: self.boxed(&x.elt), generators: self.generators(&x.generators) }),
            R::DictComp(x) => A::DictComp(a::ExprDictComp {
                range: at, key: x.key.as_deref().map_or_else(|| Box::new(constant(x.range, a::Constant::None)), |k| self.boxed(k)), value: self.boxed(&x.value), generators: self.generators(&x.generators) }),
            R::Generator(x) => A::GeneratorExp(a::ExprGeneratorExp { range: at, elt: self.boxed(&x.elt), generators: self.generators(&x.generators) }),
            R::Await(x) => A::Await(a::ExprAwait { range: at, value: self.boxed(&x.value) }),
            R::Yield(x) => A::Yield(a::ExprYield { range: at, value: self.maybe(&x.value) }),
            R::YieldFrom(x) => A::YieldFrom(a::ExprYieldFrom { range: at, value: self.boxed(&x.value) }),
            R::Compare(x) => A::Compare(a::ExprCompare { range: at, left: self.boxed(&x.operands[0]), ops: x.ops.iter().map(cmp).collect(), comparators: self.exprs(&x.operands[1..]) }),
            R::Call(x) => A::Call(a::ExprCall { range: at, func: self.boxed(&x.func), args: self.exprs(&x.arguments.args), keywords: self.keywords(&x.arguments.keywords) }),
            R::FString(x) => A::JoinedStr(a::ExprJoinedStr { range: at, values: self.elements(at, x.value.elements()) }),
            // The old tree has no t-string (PEP 750): the file is refused, the f-string shape only fills the slot.
            R::TString(x) => {
                self.refuse(x.range, "t-string");
                A::JoinedStr(a::ExprJoinedStr { range: at, values: self.elements(at, x.value.elements()) })
            }
            R::StringLiteral(x) => constant(x.range, a::Constant::Str(x.value.to_str().to_owned())),
            R::BytesLiteral(x) => constant(x.range, a::Constant::Bytes(vec![])),
            R::NumberLiteral(x) => constant(x.range, a::Constant::Float(0.0)),
            R::BooleanLiteral(x) => constant(x.range, a::Constant::Bool(x.value)),
            R::NoneLiteral(x) => constant(x.range, a::Constant::None),
            R::EllipsisLiteral(x) => constant(x.range, a::Constant::Ellipsis),
            R::Attribute(x) => A::Attribute(a::ExprAttribute { range: at, value: self.boxed(&x.value), attr: id(&x.attr), ctx: ctx(x.ctx) }),
            R::Subscript(x) => A::Subscript(a::ExprSubscript { range: at, value: self.boxed(&x.value), slice: self.boxed(&x.slice), ctx: ctx(x.ctx) }),
            R::Starred(x) => A::Starred(a::ExprStarred { range: at, value: self.boxed(&x.value), ctx: ctx(x.ctx) }),
            R::Name(x) => A::Name(a::ExprName { range: at, id: a::Identifier::new(x.id.as_str()), ctx: ctx(x.ctx) }),
            R::List(x) => A::List(a::ExprList { range: at, elts: self.exprs(&x.elts), ctx: ctx(x.ctx) }),
            R::Tuple(x) => A::Tuple(a::ExprTuple { range: at, elts: self.exprs(&x.elts), ctx: ctx(x.ctx) }),
            R::Slice(x) => A::Slice(a::ExprSlice { range: at, lower: self.maybe(&x.lower), upper: self.maybe(&x.upper), step: self.maybe(&x.step) }),
            R::IpyEscapeCommand(x) => constant(x.range, a::Constant::None),
        }
    }

    fn elements<'e>(&self, at: TextRange, xs: impl Iterator<Item = &'e r::InterpolatedStringElement>) -> Vec<a::Expr> {
        xs.filter_map(|x| match x {
            r::InterpolatedStringElement::Literal(_) => None,
            r::InterpolatedStringElement::Interpolation(i) => Some(a::Expr::FormattedValue(a::ExprFormattedValue {
                range: at, value: self.boxed(&i.expression), conversion: a::ConversionFlag::None,
                format_spec: i.format_spec.as_ref().map(|f| Box::new(a::Expr::JoinedStr(a::ExprJoinedStr { range: at, values: self.elements(at, f.elements.iter()) }))),
            })),
        }).collect()
    }

    fn pattern(&self, p: &r::Pattern) -> a::Pattern {
        use {a::Pattern as A, r::Pattern as R};
        let many = |xs: &[r::Pattern]| xs.iter().map(|p| self.pattern(p)).collect::<Vec<_>>();
        match p {
            R::MatchValue(x) => A::MatchValue(a::PatternMatchValue { range: range(x.range), value: self.boxed(&x.value) }),
            R::MatchSingleton(x) => A::MatchSingleton(a::PatternMatchSingleton { range: range(x.range), value: a::Constant::None }),
            R::MatchSequence(x) => A::MatchSequence(a::PatternMatchSequence { range: range(x.range), patterns: many(&x.patterns) }),
            R::MatchMapping(x) => A::MatchMapping(a::PatternMatchMapping { range: range(x.range), keys: self.exprs(&x.keys), patterns: many(&x.patterns), rest: x.rest.as_ref().map(id) }),
            R::MatchClass(x) => A::MatchClass(a::PatternMatchClass {
                range: range(x.range), cls: self.boxed(&x.cls), patterns: many(&x.arguments.patterns),
                kwd_attrs: x.arguments.keywords.iter().map(|k| id(&k.attr)).collect(), kwd_patterns: x.arguments.keywords.iter().map(|k| self.pattern(&k.pattern)).collect(),
            }),
            R::MatchStar(x) => A::MatchStar(a::PatternMatchStar { range: range(x.range), name: x.name.as_ref().map(id) }),
            R::MatchAs(x) => A::MatchAs(a::PatternMatchAs { range: range(x.range), pattern: x.pattern.as_deref().map(|p| Box::new(self.pattern(p))), name: x.name.as_ref().map(id) }),
            R::MatchOr(x) => A::MatchOr(a::PatternMatchOr { range: range(x.range), patterns: many(&x.patterns) }),
        }
    }
}

#[cfg(test)]
mod tests;
