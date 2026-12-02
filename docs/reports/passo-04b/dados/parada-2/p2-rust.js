// Passo 4b, Parada 2: extractors/rust.rs (what the patterns read, in the file facts only; the
// occurrences, and so the edition, do not change).
const rep = require('./rep.js');
const F = process.argv[2] + '/crates/librarian-ingest/src/extractors/rust.rs';

// ---------- the observer's new state, in both constructors ----------
rep(F, `            bound: vec![],
            bound_calls: None,
        };`, `            bound: vec![],
            bound_calls: None,
            paths: None,
            written_types: vec![],
            impl_written: None,
            generics: vec![],
            operators: None,
            operator_bound: vec![],
        };`);
rep(F, `        let Ok((tree, offset)) = parse(text) else { return Default::default() };
        let mut shapes = Shapes::default();
        if self.v6 {
            shapes.visit_file(&tree);
        }
        let mut observer = Occurrences {`, `        let Ok((tree, offset)) = parse(text) else { return Default::default() };
        let mut shapes = Shapes { offset, ..Default::default() };
        if self.v6 {
            shapes.visit_file(&tree);
        }
        let mut observer = Occurrences {`);
rep(F, `            bound: vec![],
            bound_calls: Some(BTreeMap::new()),
        };`, `            bound: vec![],
            bound_calls: Some(BTreeMap::new()),
            paths: Some(BTreeMap::new()),
            written_types: vec![],
            impl_written: None,
            generics: vec![],
            operators: Some(std::collections::BTreeSet::new()),
            operator_bound: vec![],
        };`);
rep(F, `        let mut returns = Returns { offset, out: BTreeMap::new() };`,
`        let mut returns = Returns { offset, out: BTreeMap::new(), generics: vec![], generic: std::collections::BTreeSet::new() };`);
rep(F, `            variables: modules.variables,
            ..Default::default()`, `            variables: modules.variables,
            rust_paths: observer.paths.unwrap_or_default(),
            rust_structs: observer.shapes.structs,
            generic_returns: returns.generic,
            operator_receivers: observer.operators.unwrap_or_default(),
            ..Default::default()`);
rep(F, `    bound_calls: Option<BTreeMap<(usize, usize), Vec<(usize, usize)>>>,
}`, `    bound_calls: Option<BTreeMap<(usize, usize), Vec<(usize, usize)>>>,
    /// Step 4b (RD-76): when Some, each method call receiver written as a path from a name whose type
    /// is written, for the rule's file facts.
    paths: Option<BTreeMap<(usize, usize), crate::resolve::RustPath>>,
    /// Step 4b: the type written for each parameter and annotated \`let\` in each enclosing function, as
    /// written (name, arguments, where); a later binding of the name takes it away.
    written_types: Vec<BTreeMap<String, crate::resolve::WrittenType>>,
    /// Step 4b: the type written in the impl being visited, for \`self\` and \`Self\`.
    impl_written: Option<crate::resolve::WrittenType>,
    /// Step 4b: the generic parameters of the enclosing impls and functions.
    generics: Vec<std::collections::BTreeSet<String>>,
    /// Step 4b (D5): when Some, the receivers written as an operator expression or bound to one.
    operators: Option<std::collections::BTreeSet<(usize, usize)>>,
    /// Step 4b (D5): the names an unannotated \`let\` binds to an operator expression, in each function.
    operator_bound: Vec<std::collections::BTreeSet<String>>,
}`);

// ---------- Shapes: each struct's fields as written ----------
rep(F, `    ref_returns: std::collections::BTreeSet<String>,
}`, `    ref_returns: std::collections::BTreeSet<String>,
    /// Step 4b (RD-76): where the file's bytes start in the parsed text.
    offset: usize,
    /// Step 4b: struct -> its named fields' written types; None for a name declared twice in the file.
    structs: BTreeMap<String, Option<crate::resolve::RustStruct>>,
}`);
rep(F, `    fn visit_item_struct(&mut self, value: &'ast syn::ItemStruct) {
        let fields = self.fields.entry(value.ident.to_string()).or_default();`,
`    fn visit_item_struct(&mut self, value: &'ast syn::ItemStruct) {
        // Step 4b: the fields as written; a generic parameter of the struct is not a type to read.
        let generics = generic_names(&value.generics);
        let written: BTreeMap<String, crate::resolve::FieldType> = value.fields.iter().filter_map(|f| Some((f.ident.as_ref()?.to_string(), field_type(&f.ty, &generics, self.offset)))).collect();
        match self.structs.entry(value.ident.to_string()) {
            std::collections::btree_map::Entry::Vacant(e) => {
                e.insert(Some(crate::resolve::RustStruct { fields: written }));
            }
            std::collections::btree_map::Entry::Occupied(mut e) => {
                e.insert(None);
            }
        }
        let fields = self.fields.entry(value.ident.to_string()).or_default();`);

// ---------- Returns: the returns that name a generic parameter ----------
rep(F, `struct Returns {
    offset: usize,
    out: BTreeMap<(usize, usize), crate::resolve::Returned>,
}

impl<'ast> Visit<'ast> for Returns {
    fn visit_return_type(&mut self, value: &'ast syn::ReturnType) {
        if let syn::ReturnType::Type(_, ty) = value {
            let range = ty.span().byte_range();
            self.out.insert((range.start + self.offset, range.end + self.offset), returned(ty));
        }
        visit::visit_return_type(self, value);
    }
}`, `struct Returns {
    offset: usize,
    out: BTreeMap<(usize, usize), crate::resolve::Returned>,
    /// Step 4b: the generic parameters of the enclosing impls, traits and functions.
    generics: Vec<std::collections::BTreeSet<String>>,
    /// Step 4b: the returns that name one of them.
    generic: std::collections::BTreeSet<(usize, usize)>,
}

impl Returns {
    fn within(&mut self, generics: &syn::Generics, visit: impl FnOnce(&mut Self)) {
        self.generics.push(generic_names(generics));
        visit(self);
        self.generics.pop();
    }
}

impl<'ast> Visit<'ast> for Returns {
    fn visit_return_type(&mut self, value: &'ast syn::ReturnType) {
        if let syn::ReturnType::Type(_, ty) = value {
            let range = ty.span().byte_range();
            let span = (range.start + self.offset, range.end + self.offset);
            self.out.insert(span, returned(ty));
            if type_name(ty).is_some_and(|n| self.generics.iter().any(|g| g.contains(&n))) {
                self.generic.insert(span);
            }
        }
        visit::visit_return_type(self, value);
    }
    fn visit_item_impl(&mut self, value: &'ast syn::ItemImpl) {
        self.within(&value.generics, |s| visit::visit_item_impl(s, value));
    }
    fn visit_item_trait(&mut self, value: &'ast syn::ItemTrait) {
        self.within(&value.generics, |s| visit::visit_item_trait(s, value));
    }
    fn visit_item_fn(&mut self, value: &'ast syn::ItemFn) {
        self.within(&value.sig.generics, |s| visit::visit_item_fn(s, value));
    }
    fn visit_impl_item_fn(&mut self, value: &'ast syn::ImplItemFn) {
        self.within(&value.sig.generics, |s| visit::visit_impl_item_fn(s, value));
    }
    fn visit_trait_item_fn(&mut self, value: &'ast syn::TraitItemFn) {
        self.within(&value.sig.generics, |s| visit::visit_trait_item_fn(s, value));
    }
}

/// Step 4b: the names of a declaration's generic type and const parameters.
fn generic_names(generics: &syn::Generics) -> std::collections::BTreeSet<String> {
    generics
        .params
        .iter()
        .filter_map(|p| match p {
            syn::GenericParam::Type(t) => Some(t.ident.to_string()),
            syn::GenericParam::Const(c) => Some(c.ident.to_string()),
            _ => None,
        })
        .collect()
}

/// Step 4b (RD-76): a written type the rule reads by its scope: one segment (a longer path is not
/// read), not a generic parameter, not a wrapper; with its generic arguments and where it is written.
fn written_type(ty: &syn::Type, generics: &std::collections::BTreeSet<String>, offset: usize) -> Option<crate::resolve::WrittenType> {
    match ty {
        syn::Type::Reference(r) => written_type(&r.elem, generics, offset),
        syn::Type::Paren(p) => written_type(&p.elem, generics, offset),
        syn::Type::Group(g) => written_type(&g.elem, generics, offset),
        syn::Type::Path(p) if p.qself.is_none() && p.path.segments.len() == 1 => {
            let name = p.path.segments[0].ident.to_string();
            if generics.contains(&name) || matches!(name.as_str(), "Option" | "Result" | "Box" | "Rc" | "Arc" | "Vec") {
                return None;
            }
            Some(crate::resolve::WrittenType { name, args: type_args(ty), at: p.span().byte_range().start + offset })
        }
        _ => None,
    }
}

/// Step 4b: a struct field's written type: a type the rule reads, an array of one, or neither.
fn field_type(ty: &syn::Type, generics: &std::collections::BTreeSet<String>, offset: usize) -> crate::resolve::FieldType {
    use crate::resolve::FieldType;
    match ty {
        syn::Type::Reference(r) => field_type(&r.elem, generics, offset),
        syn::Type::Paren(p) => field_type(&p.elem, generics, offset),
        syn::Type::Group(g) => field_type(&g.elem, generics, offset),
        syn::Type::Array(a) => FieldType::Array(Box::new(field_type(&a.elem, generics, offset))),
        _ => written_type(ty, generics, offset).map_or(FieldType::Other, FieldType::Named),
    }
}

/// Step 4b (P4): the generic arguments written on a type's last segment, when each is an integer
/// literal or a one-segment name: \`Matrix<4>\` -> \`4\`.
fn type_args(ty: &syn::Type) -> Option<String> {
    match ty {
        syn::Type::Reference(r) => type_args(&r.elem),
        syn::Type::Paren(p) => type_args(&p.elem),
        syn::Type::Group(g) => type_args(&g.elem),
        syn::Type::Path(p) => {
            let syn::PathArguments::AngleBracketed(args) = &p.path.segments.last()?.arguments else { return None };
            let mut out = vec![];
            for a in &args.args {
                out.push(match a {
                    syn::GenericArgument::Const(syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Int(i), .. })) => i.base10_digits().to_owned(),
                    syn::GenericArgument::Type(syn::Type::Path(t)) if t.qself.is_none() && t.path.segments.len() == 1 && t.path.segments[0].arguments.is_none() => {
                        t.path.segments[0].ident.to_string()
                    }
                    _ => return None,
                });
            }
            Some(out.join(","))
        }
        _ => None,
    }
}

/// Step 4b (D5): an arithmetic or logical operator expression, parentheses dropped (a dereference is
/// not one: its type is the reference's).
fn operator(expr: &syn::Expr) -> bool {
    match expr {
        syn::Expr::Paren(p) => operator(&p.expr),
        syn::Expr::Binary(_) => true,
        syn::Expr::Unary(u) => matches!(u.op, syn::UnOp::Neg(_) | syn::UnOp::Not(_)),
        _ => false,
    }
}`);

// ---------- scoped(): parameters' written types, the function's generics ----------
rep(F, `            self.types.push(types);
            self.rules.push(rules);
            self.refs.push(refs);
            self.bound.push(BTreeMap::new());
        }
        visit(self);
        if self.v6 {
            self.types.pop();
            self.rules.pop();
            self.refs.pop();
            self.bound.pop();
        }`, `            self.types.push(types);
            self.rules.push(rules);
            self.refs.push(refs);
            self.bound.push(BTreeMap::new());
            // Step 4b: each parameter's type as written; \`Self\` is the impl's.
            self.generics.push(generic_names(&sig.generics));
            let mut written = BTreeMap::new();
            for input in &sig.inputs {
                if let syn::FnArg::Typed(typed) = input {
                    if let (syn::Pat::Ident(ident), Some(w)) = (typed.pat.as_ref(), self.written_type(&typed.ty)) {
                        written.insert(ident.ident.to_string(), w);
                    }
                }
            }
            self.written_types.push(written);
            self.operator_bound.push(std::collections::BTreeSet::new());
        }
        visit(self);
        if self.v6 {
            self.types.pop();
            self.rules.pop();
            self.refs.pop();
            self.bound.pop();
            self.generics.pop();
            self.written_types.pop();
            self.operator_bound.pop();
        }`);

// ---------- helpers on the observer ----------
rep(F, `    /// v6: a written type by its last segment, \`Self\` read as the impl's type.`,
`    /// Step 4b (RD-76): a type as written, for a parameter or an annotated \`let\`: \`Self\` is the impl's.
    fn written_type(&self, ty: &syn::Type) -> Option<crate::resolve::WrittenType> {
        if type_name(ty).as_deref() == Some("Self") {
            return self.impl_written.clone();
        }
        let generics: std::collections::BTreeSet<String> = self.generics.iter().flatten().cloned().collect();
        written_type(ty, &generics, self.offset)
    }

    /// Step 4b: a pattern binds its names anew: their written types and operator bindings go away.
    fn unbind(&mut self, pat: &syn::Pat) {
        let mut names = Bindings::default();
        names.visit_pat(pat);
        for name in names.0 {
            if let Some(w) = self.written_types.last_mut() {
                w.remove(&name);
            }
            if let Some(o) = self.operator_bound.last_mut() {
                o.remove(&name);
            }
        }
    }

    /// Step 4b (RD-76): a receiver as a path from a name whose type is written: \`self\`, a parameter or
    /// an annotated \`let\`; then fields, indexes and method calls.
    fn path_of(&self, expr: &syn::Expr) -> Option<crate::resolve::RustPath> {
        use crate::resolve::{PathStep, RustPath};
        match expr {
            syn::Expr::Paren(p) => self.path_of(&p.expr),
            syn::Expr::Reference(r) => self.path_of(&r.expr),
            syn::Expr::Path(p) if p.path.is_ident("self") => Some(RustPath { root: self.impl_written.clone()?, steps: vec![] }),
            syn::Expr::Path(p) => {
                let name = p.path.get_ident()?.to_string();
                Some(RustPath { root: self.written_types.last()?.get(&name)?.clone(), steps: vec![] })
            }
            syn::Expr::Field(f) => {
                let syn::Member::Named(ident) = &f.member else { return None };
                let mut p = self.path_of(&f.base)?;
                p.steps.push(PathStep::Field(ident.to_string()));
                Some(p)
            }
            syn::Expr::Index(i) => {
                let mut p = self.path_of(&i.expr)?;
                p.steps.push(PathStep::Index);
                Some(p)
            }
            syn::Expr::MethodCall(m) => {
                let mut p = self.path_of(&m.receiver)?;
                p.steps.push(PathStep::Method(m.method.to_string()));
                Some(p)
            }
            _ => None,
        }
    }

    /// v6: a written type by its last segment, \`Self\` read as the impl's type.`);

// ---------- the impl's written type and generics ----------
rep(F, `        let outer = self.impl_name.take();
        if self.v6 {
            self.impl_name = type_name(&value.self_ty);
        }
        visit::visit_item_impl(self, value);
        self.impl_type = None;
        self.impl_name = outer;`, `        let outer = self.impl_name.take();
        let outer_written = self.impl_written.take();
        if self.v6 {
            self.impl_name = type_name(&value.self_ty);
            self.generics.push(generic_names(&value.generics));
            self.impl_written = self.written_type(&value.self_ty);
        }
        visit::visit_item_impl(self, value);
        if self.v6 {
            self.generics.pop();
        }
        self.impl_type = None;
        self.impl_name = outer;
        self.impl_written = outer_written;`);
rep(F, `        // A trait's default method has no written type for \`self\`.
        let outer = self.impl_name.take();
        visit::visit_item_trait(self, value);
        self.impl_name = outer;`, `        // A trait's default method has no written type for \`self\`.
        let outer = self.impl_name.take();
        let outer_written = self.impl_written.take();
        visit::visit_item_trait(self, value);
        self.impl_name = outer;
        self.impl_written = outer_written;`);

// ---------- patterns that bind anew: for, closures, match arms, if let / while let ----------
rep(F, `        if self.v6 {
            if let Some((ty, enumerated)) = self.element_of(&value.expr) {`, `        if self.v6 {
            self.unbind(&value.pat);
            if let Some((ty, enumerated)) = self.element_of(&value.expr) {`);
rep(F, `    fn visit_expr_while(&mut self, value: &'ast syn::ExprWhile) {`, `    fn visit_expr_closure(&mut self, value: &'ast syn::ExprClosure) {
        if self.v6 {
            for input in &value.inputs {
                self.unbind(input);
            }
        }
        visit::visit_expr_closure(self, value);
    }
    fn visit_arm(&mut self, value: &'ast syn::Arm) {
        if self.v6 {
            self.unbind(&value.pat);
        }
        visit::visit_arm(self, value);
    }
    fn visit_expr_let(&mut self, value: &'ast syn::ExprLet) {
        if self.v6 {
            self.unbind(&value.pat);
        }
        visit::visit_expr_let(self, value);
    }
    fn visit_expr_while(&mut self, value: &'ast syn::ExprWhile) {`);

// ---------- the receiver's path and the operator receivers ----------
rep(F, `            // Step 2.3c: a receiver bound by \`let x = T::f(..)\` or \`let x = f(..)\`.
            if let syn::Expr::Path(p) = value.receiver.as_ref() {`, `            // Step 4b (RD-76): the receiver's path; and (D5) a receiver written as an operator
            // expression or bound to one.
            let range = value.receiver.span().byte_range();
            let span = (range.start + self.offset, range.end + self.offset);
            if self.paths.is_some() {
                if let Some(p) = self.path_of(&value.receiver) {
                    self.paths.as_mut().unwrap().insert(span, p);
                }
            }
            let bound_to_operator = matches!(value.receiver.as_ref(), syn::Expr::Path(p) if p.path.get_ident().is_some_and(|i| self.operator_bound.last().is_some_and(|o| o.contains(&i.to_string()))));
            if operator(&value.receiver) || bound_to_operator {
                if let Some(o) = self.operators.as_mut() {
                    o.insert(span);
                }
            }
            // Step 2.3c: a receiver bound by \`let x = T::f(..)\` or \`let x = f(..)\`.
            if let syn::Expr::Path(p) = value.receiver.as_ref() {`);

// ---------- let: the written type, the operator binding, the binding by a method call (P5) ----------
rep(F, `            if let (syn::Pat::Ident(ident), Some(ty)) = (pat, written) {
                self.bind(ident.ident.to_string(), ty, by_reference, rule);
            }`, `            if let (syn::Pat::Ident(ident), Some(ty)) = (pat, written) {
                self.bind(ident.ident.to_string(), ty, by_reference, rule);
            }
            // Step 4b: an annotated \`let\` writes the type; any other binding takes it away. An
            // unannotated \`let x = <operator expression>\` binds \`x\` to one (D5).
            self.unbind(&value.pat);
            if let syn::Pat::Ident(ident) = pat {
                let name = ident.ident.to_string();
                if let syn::Pat::Type(typed) = &value.pat {
                    if let (Some(w), Some(map)) = (self.written_type(&typed.ty), self.written_types.len().checked_sub(1)) {
                        self.written_types[map].insert(name, w);
                    }
                } else if value.init.as_ref().is_some_and(|i| operator(&i.expr)) {
                    if let Some(o) = self.operator_bound.last_mut() {
                        o.insert(name);
                    }
                }
            }`);
rep(F, `                    syn::Expr::Call(call) if matches!(call.func.as_ref(), syn::Expr::Path(_)) => {
                        let range = call.func.span().byte_range();
                        Some((range.start + self.offset, range.end + self.offset))
                    }`, `                    syn::Expr::Call(call) if matches!(call.func.as_ref(), syn::Expr::Path(_)) => {
                        let range = call.func.span().byte_range();
                        Some((range.start + self.offset, range.end + self.offset))
                    }
                    // Step 4b (P5): \`let x = r.m(..)\`, by the method's written return.
                    syn::Expr::MethodCall(call) => {
                        let range = call.span().byte_range();
                        Some((range.start + self.offset, range.end + self.offset))
                    }`);
console.log('rust.rs ok');
