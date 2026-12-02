// SCRATCH (passo 4b, Parada 1): a prototype of the written-type patterns, on a copy of the crates.
// Not part of the repository. Patterns can be turned off with LIB4B_OFF=P1,P4,... at run time.
const fs = require('fs');
const ws = process.argv[2];
const rep = (file, from, to, all = false) => {
  const p = `${ws}/${file}`;
  let s = fs.readFileSync(p, 'utf8');
  if (!s.includes(from)) throw new Error(`${file}: anchor not found: ${from.slice(0, 80)}`);
  s = all ? s.split(from).join(to) : s.replace(from, to);
  fs.writeFileSync(p, s);
};
const RS = 'crates/librarian-ingest/src/extractors/rust.rs';
const RES = 'crates/librarian-ingest/src/resolve.rs';

// ---------- resolve.rs: the types and the facts ----------
rep(RES, `/// What the rule reads from one file's preserved bytes besides the graph (step 2.2).`,
`/// SCRATCH 4b: a step of a receiver's path from a written root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step { Field(String), Index, Method(String) }
/// SCRATCH 4b: a receiver written as a path from a name with a written type (a parameter, an annotated
/// \`let\`, \`self\`), with the written generic arguments of the root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RPath { pub root: String, pub args: Option<String>, pub steps: Vec<Step> }
/// SCRATCH 4b: a struct field's written type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldTy { Named(String, Option<String>), Array(Box<FieldTy>), Other }
pub fn off(p: &str) -> bool { std::env::var("LIB4B_OFF").map(|v| v.split(',').any(|x| x == p)).unwrap_or(false) }

/// What the rule reads from one file's preserved bytes besides the graph (step 2.2).`);
rep(RES, `    pub variables: BTreeMap<(usize, usize), BTreeSet<String>>,
}`, `    pub variables: BTreeMap<(usize, usize), BTreeSet<String>>,
    /// SCRATCH 4b.
    pub rust_paths: BTreeMap<(usize, usize), RPath>,
    pub struct_fields: BTreeMap<String, BTreeMap<String, FieldTy>>,
}`);

// The path's type, step by step, reading only written types.
rep(RES, `    /// SCRATCH (passo 4b, Parada 1): what the file facts hold`,
`    /// SCRATCH 4b: the type a receiver path ends in, by written types only: the root's, a struct field's
    /// (in the struct's own file), an array's element, a method's written return. None when a step is not
    /// written or not unique.
    pub fn path_type(&self, occurrence: &str) -> Option<(String, Option<String>, Vec<&'static str>)> {
        let ev = self.call_evidence.get(occurrence)?;
        let w = written_receiver(self.label(occurrence))?;
        let facts = self.file_facts(&ev.path)?;
        let p = facts.rust_paths.get(&(ev.start_byte, ev.start_byte + w.len()))?.clone();
        let mut used: Vec<&'static str> = vec![];
        let mut cur = FieldTy::Named(p.root.clone(), p.args.clone());
        for step in &p.steps {
            cur = match (step, cur) {
                (Step::Field(f), FieldTy::Named(n, _)) => {
                    if off("P2") { return None; }
                    used.push("field");
                    let structs: Vec<&'g str> = self.graph.nodes.iter().filter(|(_, x)| x.kind == "struct" && x.language == "rust" && last_segment(&x.label) == n).map(|(id, _)| id.as_str()).collect();
                    if structs.len() != 1 { return None; }
                    let file = *self.declared_in.get(structs[0])?;
                    self.file_facts(file)?.struct_fields.get(&n)?.get(f)?.clone()
                }
                (Step::Index, FieldTy::Array(e)) => { if off("P3") { return None; } used.push("index"); *e }
                (Step::Method(m), FieldTy::Named(n, _)) => {
                    if off("P6") { return None; }
                    used.push("method");
                    if !self.type_names.contains(&n) { return None; }
                    let found: Vec<&'g str> = self.methods_by_name.get(m.as_str()).map_or(vec![], |v| v.iter().copied().filter(|t| self.owner_of(t).is_some_and(|(ty, _)| ty.as_deref() == Some(n.as_str()))).collect());
                    if found.len() != 1 { return None; }
                    match self.returned_type(found[0])? {
                        ByReturn::Named(x) => FieldTy::Named(x, None),
                        ByReturn::Outside(x, _) => FieldTy::Named(x, None),
                        _ => return None,
                    }
                }
                _ => return None,
            };
        }
        match cur { FieldTy::Named(n, a) => Some((n, a, used)), _ => None }
    }

    /// SCRATCH 4b: the written generic arguments of a receiver's type, when its path gives them.
    pub fn receiver_args(&self, occurrence: &str) -> Option<String> {
        self.path_type(occurrence).and_then(|(_, a, _)| a)
    }

    /// SCRATCH (passo 4b, Parada 1): what the file facts hold`);

// receiver_types: the path's type when nothing else gave one.
rep(RES, `        let Some((written, span)) = self.receiver_type_node(occurrence) else { return vec![] };
        let names: BTreeSet<String> = self.candidates(written).iter().map(|t| last_segment(self.label(&t.to))).collect();`,
`        let lang_rust = self.graph.nodes[caller].language == "rust";
        let by_path = || -> Vec<String> {
            if !lang_rust { return vec![]; }
            match self.path_type(occurrence) {
                Some((n, _, _)) if self.type_names.contains(&n) => vec![n],
                Some((n, _, _)) if !off("P1") && self.impl_traits.iter().any(|(t, _)| *t == n) => vec![n],
                _ => vec![],
            }
        };
        let Some((written, span)) = self.receiver_type_node(occurrence) else { return by_path() };
        let names: BTreeSet<String> = self.candidates(written).iter().map(|t| last_segment(self.label(&t.to))).collect();`);
rep(RES, `                if let Some((text, _)) = self.file_facts(path).and_then(|f| f.receiver_types.get(&span).cloned()) {
                    if let Some(named) = self.rust_alias(path, span.0, &text) {
                        return vec![named];
                    }
                }
            }
        }
        names.into_iter().collect()`,
`                if let Some((text, _)) = self.file_facts(path).and_then(|f| f.receiver_types.get(&span).cloned()) {
                    if let Some(named) = self.rust_alias(path, span.0, &text) {
                        return vec![named];
                    }
                }
            }
            return by_path();
        }
        names.into_iter().collect()`);

// P4: the written generic arguments narrow the impls of the type.
rep(RES, `            let own: Vec<&'g str> =
                methods.iter().copied().filter(|m| self.owner_of(m).is_some_and(|(t, _)| t.is_some_and(|t| types.contains(&t)))).collect();`,
`            let args = if off("P4") { None } else { self.receiver_args(occurrence) };
            let impl_args = |m: &str| -> Option<String> {
                let owner = self.container(m)?;
                let label = self.label(owner).strip_prefix("impl ")?;
                let ty = label.rsplit(" for ").next()?;
                let a = ty.split_once('<')?.1.strip_suffix('>')?;
                Some(a.replace(' ', ""))
            };
            let literal = |a: &str| a.split(',').all(|x| !x.is_empty() && x.chars().all(|c| c.is_ascii_digit()));
            let own: Vec<&'g str> =
                methods.iter().copied().filter(|m| self.owner_of(m).is_some_and(|(t, _)| t.is_some_and(|t| types.contains(&t)))).collect();
            let own: Vec<&'g str> = match &args {
                Some(a) if literal(a) => own.into_iter().filter(|m| impl_args(m).map_or(true, |i| !literal(&i) || i == *a)).collect(),
                _ => own,
            };`);

// ---------- rust.rs: the paths, the fields, the arguments, the bindings by method call ----------
rep(RS, `            bound: vec![],
            bound_calls: None,
        };`, `            bound: vec![],
            bound_calls: None,
            paths: None,
            targs: vec![],
            impl_args: None,
        };`);
rep(RS, `            bound: vec![],
            bound_calls: Some(BTreeMap::new()),
        };`, `            bound: vec![],
            bound_calls: Some(BTreeMap::new()),
            paths: Some(BTreeMap::new()),
            targs: vec![],
            impl_args: None,
        };`);
rep(RS, `            variables: modules.variables,
            ..Default::default()`, `            variables: modules.variables,
            rust_paths: observer.paths.unwrap_or_default(),
            struct_fields: observer.shapes.full,
            ..Default::default()`);
rep(RS, `    bound_calls: Option<BTreeMap<(usize, usize), Vec<(usize, usize)>>>,
}`, `    bound_calls: Option<BTreeMap<(usize, usize), Vec<(usize, usize)>>>,
    /// SCRATCH 4b.
    paths: Option<BTreeMap<(usize, usize), crate::resolve::RPath>>,
    targs: Vec<BTreeMap<String, String>>,
    impl_args: Option<String>,
}`);
rep(RS, `    ref_returns: std::collections::BTreeSet<String>,
}`, `    ref_returns: std::collections::BTreeSet<String>,
    /// SCRATCH 4b: struct -> field -> written type.
    full: BTreeMap<String, BTreeMap<String, crate::resolve::FieldTy>>,
}`);
rep(RS, `                fields.insert(ident.to_string(), (type_name(&field.ty), element_name(&field.ty)));`,
`                fields.insert(ident.to_string(), (type_name(&field.ty), element_name(&field.ty)));
                self.full.entry(value.ident.to_string()).or_default().insert(ident.to_string(), field_ty(&field.ty));`);
rep(RS, `/// Step 2.2: whether a written type is a reference (\`&T\`, \`&mut T\`), parentheses dropped.`,
`/// SCRATCH 4b: a field's written type: a name with its generic arguments, or an array of one.
fn field_ty(ty: &syn::Type) -> crate::resolve::FieldTy {
    use crate::resolve::FieldTy;
    match ty {
        syn::Type::Reference(r) => field_ty(&r.elem),
        syn::Type::Paren(p) => field_ty(&p.elem),
        syn::Type::Group(g) => field_ty(&g.elem),
        syn::Type::Array(a) => FieldTy::Array(Box::new(field_ty(&a.elem))),
        syn::Type::Path(_) => match type_name(ty) { Some(n) if !matches!(n.as_str(), "Option" | "Result" | "Box" | "Rc" | "Arc" | "Vec") => FieldTy::Named(n, type_args(ty)), _ => FieldTy::Other },
        _ => FieldTy::Other,
    }
}

/// SCRATCH 4b: the generic arguments written on a type's last segment, when each is a literal or a
/// one-segment name: \`Matrix<4>\` -> \`4\`.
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
                    syn::GenericArgument::Const(syn::Expr::Lit(l)) => match &l.lit { syn::Lit::Int(i) => i.base10_digits().to_owned(), _ => return None },
                    syn::GenericArgument::Type(syn::Type::Path(t)) => match &t.path.segments.last()?.arguments {
                        syn::PathArguments::None => { let s = t.path.segments.last()?.ident.to_string(); if s.chars().all(|c| c.is_ascii_digit()) { s } else { s } }
                        _ => return None,
                    },
                    _ => return None,
                });
            }
            Some(out.join(","))
        }
        _ => None,
    }
}

/// Step 2.2: whether a written type is a reference (\`&T\`, \`&mut T\`), parentheses dropped.`);
// Parameters: their written arguments.
rep(RS, `            self.types.push(types);
            self.rules.push(rules);`, `            let mut targs = BTreeMap::new();
            for input in &sig.inputs {
                if let syn::FnArg::Typed(typed) = input {
                    if let (syn::Pat::Ident(ident), Some(a)) = (typed.pat.as_ref(), type_args(&typed.ty)) {
                        targs.insert(ident.ident.to_string(), a);
                    }
                }
            }
            self.targs.push(targs);
            self.types.push(types);
            self.rules.push(rules);`);
rep(RS, `            self.types.pop();
            self.rules.pop();`, `            self.targs.pop();
            self.types.pop();
            self.rules.pop();`);
// The impl's arguments, for \`self\`.
rep(RS, `        let outer = self.impl_name.take();
        if self.v6 {
            self.impl_name = type_name(&value.self_ty);
        }
        visit::visit_item_impl(self, value);
        self.impl_type = None;
        self.impl_name = outer;`, `        let outer = self.impl_name.take();
        let outer_args = self.impl_args.take();
        if self.v6 {
            self.impl_name = type_name(&value.self_ty);
            self.impl_args = type_args(&value.self_ty);
        }
        visit::visit_item_impl(self, value);
        self.impl_type = None;
        self.impl_name = outer;
        self.impl_args = outer_args;`);
// The receiver's path.
rep(RS, `            // Step 2.3c: a receiver bound by \`let x = T::f(..)\` or \`let x = f(..)\`.`,
`            if self.paths.is_some() {
                if let Some(p) = self.path_of(&value.receiver) {
                    let range = value.receiver.span().byte_range();
                    let key = (range.start + self.offset, range.end + self.offset);
                    self.paths.as_mut().unwrap().insert(key, p);
                }
            }
            // Step 2.3c: a receiver bound by \`let x = T::f(..)\` or \`let x = f(..)\`.`);
rep(RS, `    /// Step 2.3a: the rule by which \`type_of\` reads an expression's type, branch by branch.`,
`    /// SCRATCH 4b: a receiver as a path from a name with a written type.
    fn path_of(&self, expr: &syn::Expr) -> Option<crate::resolve::RPath> {
        use crate::resolve::{RPath, Step};
        match expr {
            syn::Expr::Paren(p) => self.path_of(&p.expr),
            syn::Expr::Reference(r) => self.path_of(&r.expr),
            syn::Expr::Path(p) if p.path.is_ident("self") => Some(RPath { root: self.impl_name.clone()?, args: self.impl_args.clone(), steps: vec![] }),
            syn::Expr::Path(p) => {
                let name = p.path.get_ident()?.to_string();
                let root = self.types.last()?.get(&name)?.clone();
                Some(RPath { root, args: self.targs.last().and_then(|t| t.get(&name).cloned()), steps: vec![] })
            }
            syn::Expr::Field(f) => {
                let syn::Member::Named(ident) = &f.member else { return None };
                let mut p = self.path_of(&f.base)?;
                p.steps.push(Step::Field(ident.to_string()));
                Some(p)
            }
            syn::Expr::Index(i) => { let mut p = self.path_of(&i.expr)?; p.steps.push(Step::Index); Some(p) }
            syn::Expr::MethodCall(m) => { let mut p = self.path_of(&m.receiver)?; p.steps.push(Step::Method(m.method.to_string())); Some(p) }
            _ => None,
        }
    }

    /// Step 2.3a: the rule by which \`type_of\` reads an expression's type, branch by branch.`);
// Annotated lets: their arguments. Unannotated: removed.
rep(RS, `            if let (syn::Pat::Ident(ident), Some(ty)) = (pat, written) {
                self.bind(ident.ident.to_string(), ty, by_reference, rule);
            }`, `            if let (syn::Pat::Ident(ident), Some(ty)) = (pat, written) {
                self.bind(ident.ident.to_string(), ty, by_reference, rule);
            }
            if let syn::Pat::Ident(ident) = pat {
                let a = if let syn::Pat::Type(typed) = &value.pat { type_args(&typed.ty) } else { None };
                if let Some(t) = self.targs.last_mut() {
                    match a { Some(a) => { t.insert(ident.ident.to_string(), a); } None => { t.remove(&ident.ident.to_string()); } }
                }
            }`);
// P5: \`let x = r.m(..)\` binds x to the method call.
rep(RS, `                    syn::Expr::Call(call) if matches!(call.func.as_ref(), syn::Expr::Path(_)) => {
                        let range = call.func.span().byte_range();
                        Some((range.start + self.offset, range.end + self.offset))
                    }`, `                    syn::Expr::Call(call) if matches!(call.func.as_ref(), syn::Expr::Path(_)) => {
                        let range = call.func.span().byte_range();
                        Some((range.start + self.offset, range.end + self.offset))
                    }
                    syn::Expr::MethodCall(m) if !crate::resolve::off("P5") => {
                        let range = m.span().byte_range();
                        Some((range.start + self.offset, range.end + self.offset))
                    }`);
console.log('ok');
