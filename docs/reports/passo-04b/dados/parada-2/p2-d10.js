// Passo 4b, Parada 2: D10 (the operator condition of RECEIVER_TYPE_NOT_WRITTEN) and the reason in v2.rs.
const rep = require('./rep.js');
const R = process.argv[2] + '/crates/librarian-ingest/src/resolve.rs';
const X = process.argv[2] + '/crates/librarian-ingest/src/extractors/rust.rs';
const V = process.argv[2] + '/crates/librarian-ingest/src/graph/v2.rs';

// ---------- the facts: which operator ----------
rep(R, `    /// Step 4b (Rust; D5): the receivers written as an arithmetic or logical operator expression
    /// (\`(a + b)\`, \`-x\`), and the ones bound by an unannotated \`let x = <such an expression>\`.
    pub operator_receivers: BTreeSet<(usize, usize)>,`, `    /// Step 4b (Rust; D5, D10): the receivers written as an operator expression (\`(a % b)\`, \`-x\`), and the
    /// ones bound by an unannotated \`let x = <such an expression>\`, with the operator's trait (\`Rem\`,
    /// \`Neg\`), or \`bool\` for a comparison or \`&&\`/\`||\`, whose type is always \`bool\`.
    pub operator_receivers: BTreeMap<(usize, usize), String>,`);
rep(R, `        if facts.operator_receivers.contains(&span) {
            return true;
        }`, `        if let Some(operator) = facts.operator_receivers.get(&span) {
            return operator == "bool" || !self.implements_operator(operator);
        }`);
rep(R, `    /// Step 4b (P4): the generic arguments written for the receiver's type, when its path gives them.`,
`    /// Step 4b (D10): whether the project implements an operator's trait (\`Rem\`) for some type: an impl
    /// whose trait is written with that name, unless the scope of its file says the name is a trait of
    /// the project. In doubt, it does.
    fn implements_operator(&self, operator: &str) -> bool {
        self.graph.nodes.iter().filter(|(_, n)| n.kind == "impl" && n.language == "rust").any(|(id, n)| {
            let Some(rest) = n.label.strip_prefix("impl ") else { return false };
            let Some((written, _)) = rest.split_once(" for ") else { return false };
            let written = written.split('<').next().unwrap_or_default().trim();
            if last_segment(written) != operator {
                return false;
            }
            if written.contains("::") {
                return true;
            }
            match (self.declared_in.get(id.as_str()), self.declared_at.get(id.as_str())) {
                (Some(file), Some(at)) => !matches!(self.rust_type_at(file, *at, operator), TypeAt::Project(_)),
                _ => true,
            }
        })
    }

    /// Step 4b (P4): the generic arguments written for the receiver's type, when its path gives them.`);

// ---------- the extractor: the operator's trait ----------
rep(X, `    /// Step 4b (D5): when Some, the receivers written as an operator expression or bound to one.
    operators: Option<std::collections::BTreeSet<(usize, usize)>>,
    /// Step 4b (D5): the names an unannotated \`let\` binds to an operator expression, in each function.
    operator_bound: Vec<std::collections::BTreeSet<String>>,`, `    /// Step 4b (D5, D10): when Some, the receivers written as an operator expression or bound to one,
    /// with the operator's trait.
    operators: Option<BTreeMap<(usize, usize), String>>,
    /// Step 4b (D5): the names an unannotated \`let\` binds to an operator expression, and its trait, in
    /// each function.
    operator_bound: Vec<BTreeMap<String, String>>,`);
rep(X, `            operators: Some(std::collections::BTreeSet::new()),`, `            operators: Some(BTreeMap::new()),`);
rep(X, `/// Step 4b (D5): an arithmetic or logical operator expression, parentheses dropped (a dereference is
/// not one: its type is the reference's).
fn operator(expr: &syn::Expr) -> bool {
    match expr {
        syn::Expr::Paren(p) => operator(&p.expr),
        syn::Expr::Binary(_) => true,
        syn::Expr::Unary(u) => matches!(u.op, syn::UnOp::Neg(_) | syn::UnOp::Not(_)),
        _ => false,
    }
}`, `/// Step 4b (D5, D10): the trait of the operator an expression is written with, parentheses dropped: \`Rem\`
/// for \`a % b\`, \`Neg\` for \`-x\`; \`bool\` for a comparison or \`&&\`/\`||\`, whose type is always \`bool\`. None
/// for anything else (a dereference's type is the reference's; an assignment is \`()\`).
fn operator(expr: &syn::Expr) -> Option<&'static str> {
    use syn::BinOp as B;
    match expr {
        syn::Expr::Paren(p) => operator(&p.expr),
        syn::Expr::Binary(b) => match b.op {
            B::Add(_) => Some("Add"),
            B::Sub(_) => Some("Sub"),
            B::Mul(_) => Some("Mul"),
            B::Div(_) => Some("Div"),
            B::Rem(_) => Some("Rem"),
            B::BitXor(_) => Some("BitXor"),
            B::BitAnd(_) => Some("BitAnd"),
            B::BitOr(_) => Some("BitOr"),
            B::Shl(_) => Some("Shl"),
            B::Shr(_) => Some("Shr"),
            B::And(_) | B::Or(_) | B::Eq(_) | B::Lt(_) | B::Le(_) | B::Ne(_) | B::Ge(_) | B::Gt(_) => Some("bool"),
            _ => None,
        },
        syn::Expr::Unary(u) => match u.op {
            syn::UnOp::Neg(_) => Some("Neg"),
            syn::UnOp::Not(_) => Some("Not"),
            _ => None,
        },
        _ => None,
    }
}`);
rep(X, `            self.operator_bound.push(std::collections::BTreeSet::new());`, `            self.operator_bound.push(BTreeMap::new());`);
rep(X, `            let bound_to_operator = matches!(value.receiver.as_ref(), syn::Expr::Path(p) if p.path.get_ident().is_some_and(|i| self.operator_bound.last().is_some_and(|o| o.contains(&i.to_string()))));
            if operator(&value.receiver) || bound_to_operator {
                if let Some(o) = self.operators.as_mut() {
                    o.insert(span);
                }
            }`, `            let bound = match value.receiver.as_ref() {
                syn::Expr::Path(p) => p.path.get_ident().and_then(|i| self.operator_bound.last()?.get(&i.to_string()).cloned()),
                _ => None,
            };
            if let Some(trait_name) = operator(&value.receiver).map(str::to_owned).or(bound) {
                if let Some(o) = self.operators.as_mut() {
                    o.insert(span, trait_name);
                }
            }`);
rep(X, `                } else if value.init.as_ref().is_some_and(|i| operator(&i.expr)) {
                    if let Some(o) = self.operator_bound.last_mut() {
                        o.insert(name);
                    }
                }`, `                } else if let Some(trait_name) = value.init.as_ref().and_then(|i| operator(&i.expr)) {
                    if let Some(o) = self.operator_bound.last_mut() {
                        o.insert(name, trait_name.to_owned());
                    }
                }`);

// ---------- v2.rs: the reason ----------
rep(V, `    let (certainty, reason) = if resolution == "homonym" {
        ("dashed", (!targets.is_empty()).then_some(if overrides { Id::DispatchBodies } else { Id::SameNameCandidates }))`,
`    // Step 4b (RD-76, D5, D10): several candidates and a receiver whose type the code shows comes from
    // outside what the project writes: \`RECEIVER_TYPE_NOT_WRITTEN\`.
    let (certainty, reason) = if resolution == "homonym" {
        let why = if overrides {
            Id::DispatchBodies
        } else if resolver.receiver_type_not_written(observer, occurrence) {
            Id::ReceiverTypeNotWritten
        } else {
            Id::SameNameCandidates
        };
        ("dashed", (!targets.is_empty()).then_some(why))`);
console.log('d10 ok');
