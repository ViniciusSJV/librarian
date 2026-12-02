// Passo 4b, Parada 2: resolve.rs (the written-type patterns P1 to P6, by the scope; D8).
const rep = require('./rep.js');
const F = process.argv[2] + '/crates/librarian-ingest/src/resolve.rs';

// ---------- the facts ----------
rep(F, `    pub variables: BTreeMap<(usize, usize), BTreeSet<String>>,
}
`, `    pub variables: BTreeMap<(usize, usize), BTreeSet<String>>,
    /// Step 4b (RD-76, Rust): each method call receiver written as a path from a name whose type is
    /// written (a parameter, an annotated \`let\`, \`self\`), by the receiver's span.
    pub rust_paths: BTreeMap<(usize, usize), RustPath>,
    /// Step 4b (Rust): the structs the file declares, by name, with the written type of each named
    /// field. None for a name the file declares more than once.
    pub rust_structs: BTreeMap<String, Option<RustStruct>>,
    /// Step 4b (Rust): the spans of the written returns that name a generic parameter of their
    /// function, impl or trait.
    pub generic_returns: BTreeSet<(usize, usize)>,
    /// Step 4b (Rust; D5): the receivers written as an arithmetic or logical operator expression
    /// (\`(a + b)\`, \`-x\`), and the ones bound by an unannotated \`let x = <such an expression>\`.
    pub operator_receivers: BTreeSet<(usize, usize)>,
}

/// Step 4b (RD-76): a type name as written, with its generic arguments when each is a literal or a
/// one-segment name (\`Matrix<4>\` -> \`4\`), and where it is written: the scope there says what it names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrittenType {
    pub name: String,
    pub args: Option<String>,
    pub at: usize,
}

/// Step 4b: a step of a receiver's path: a field, an index, a method call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathStep {
    Field(String),
    Index,
    Method(String),
}

/// Step 4b: a receiver written as a path from a name whose type is written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RustPath {
    pub root: WrittenType,
    pub steps: Vec<PathStep>,
}

/// Step 4b: a struct field's written type: a name (not a generic parameter of the struct, not a
/// wrapper), an array of one, or something the rule does not read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldType {
    Named(WrittenType),
    Array(Box<FieldType>),
    Other,
}

/// Step 4b: a struct of a file and the written type of each named field.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct RustStruct {
    pub fields: BTreeMap<String, FieldType>,
}

/// Step 4b (D8): what a type name written somewhere names, by the scope there.
#[derive(Debug, Clone, PartialEq, Eq)]
enum TypeAt<'g> {
    /// A struct, enum, union, trait or type alias of the project.
    Project(&'g str),
    /// A primitive, or a name a \`use\` brings from another crate.
    Outside(String),
    /// The scope does not decide.
    Unknown,
}

/// Step 4b: the type a receiver's path ends in.
#[derive(Debug, Clone, PartialEq, Eq)]
enum PathType<'g> {
    /// A type of the project, with the generic arguments written for it, if any.
    Project(&'g str, Option<String>),
    /// A primitive or a type of another crate, by its name.
    Outside(String),
}

/// Step 4b: where a path's step stands: a type, or an array whose element type is written in a file.
enum Cursor<'g> {
    Type(TypeAt<'g>, Option<String>),
    Array(FieldType, &'g str),
}

/// Step 4b: Rust's primitive types: a name of one of them is never an item of the project.
const PRIMITIVES: [&str; 17] = ["bool", "char", "str", "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128", "usize", "f32", "f64"];
`);

// ---------- receiver_types: the path's type when nothing else gave one (P1, P2, P3, P6) ----------
rep(F, `        let Some((written, span)) = self.receiver_type_node(occurrence) else { return vec![] };
        let names: BTreeSet<String> = self.candidates(written).iter().map(|t| last_segment(self.label(&t.to))).collect();`,
`        let Some((written, span)) = self.receiver_type_node(occurrence) else { return self.path_types(occurrence) };
        let names: BTreeSet<String> = self.candidates(written).iter().map(|t| last_segment(self.label(&t.to))).collect();`);
rep(F, `                if let Some((text, _)) = self.file_facts(path).and_then(|f| f.receiver_types.get(&span).cloned()) {
                    if let Some(named) = self.rust_alias(path, span.0, &text) {
                        return vec![named];
                    }
                }
            }
        }
        names.into_iter().collect()
    }
`, `                if let Some((text, _)) = self.file_facts(path).and_then(|f| f.receiver_types.get(&span).cloned()) {
                    if let Some(named) = self.rust_alias(path, span.0, &text) {
                        return vec![named];
                    }
                }
            }
            return self.path_types(occurrence);
        }
        names.into_iter().collect()
    }

    /// Step 4b (RD-76): the receiver's type by its written path (Rust), as \`receiver_types\` gives it: a
    /// type of the project by its name (P2, P3, P6), or a type from outside it that a trait of the project
    /// is implemented for (P1). Empty when the path gives none.
    fn path_types(&self, occurrence: &str) -> Vec<String> {
        match self.path_type(occurrence) {
            Some(PathType::Project(id, _)) => vec![last_segment(self.label(id))],
            Some(PathType::Outside(name)) if self.impl_traits.iter().any(|(t, _)| *t == name) => vec![name],
            _ => vec![],
        }
    }

    /// Step 4b (RD-76, D8): what a type name written at \`at\` in \`path\` names, by the scope there, as the
    /// step 2.4a reads a plain call's name: an item of the block or of the module, or what a \`use\` binds it
    /// to (a type of the project, or something of another crate); a primitive is from outside. Never by
    /// the name alone: what the scope does not decide is \`Unknown\`.
    fn rust_type_at(&self, path: &str, at: usize, name: &str) -> TypeAt<'g> {
        if PRIMITIVES.contains(&name) {
            return TypeAt::Outside(name.to_owned());
        }
        let (Some(file), Some(facts)) = (self.path_ref(path), self.file_facts(path)) else { return TypeAt::Unknown };
        let Some((index, module)) = facts.modules.iter().enumerate().filter(|(_, m)| m.start <= at && at < m.end).min_by_key(|(_, m)| m.end - m.start) else {
            return TypeAt::Unknown;
        };
        let node = match index {
            0 => None,
            _ => match self.declared_by_span.get(&(file, (module.start, module.end))) {
                Some(n) => Some(*n),
                None => return TypeAt::Unknown,
            },
        };
        let Some(here) = self.rust_module_segments(path, node) else { return TypeAt::Unknown };
        let one = |ids: Vec<&'g str>| match ids.as_slice() {
            [id] if self.is_type(id) => TypeAt::Project(id),
            _ => TypeAt::Unknown,
        };
        for block in rust_blocks(&facts, module, at) {
            let items: Vec<&'g str> = block.items.iter().filter_map(|span| self.declared_by_span.get(&(file, *span)).copied()).filter(|id| last_segment(self.label(id)) == name).collect();
            if !items.is_empty() {
                return one(items);
            }
            if let Some(found) = self.rust_bound(path, &here, block, name) {
                return self.type_scoped(found, name);
            }
        }
        if let Some(ids) = self.rust_items.get(&(file, node, name.to_owned())) {
            return one(ids.clone());
        }
        match self.rust_bound(path, &here, module, name) {
            Some(found) => self.type_scoped(found, name),
            None => TypeAt::Unknown,
        }
    }

    fn is_type(&self, id: &str) -> bool {
        matches!(self.kind(id), "struct" | "enum" | "union" | "trait" | "type")
    }

    /// Step 4b: what a \`use\` binding says of a type name.
    fn type_scoped(&self, found: Scoped<'g>, name: &str) -> TypeAt<'g> {
        match found {
            Scoped::Target(id, _) if self.is_type(id) => TypeAt::Project(id),
            Scoped::Outside(_) => TypeAt::Outside(name.to_owned()),
            _ => TypeAt::Unknown,
        }
    }

    /// Step 4b (RD-76): the type a Rust receiver's path ends in, read only from written types, each name
    /// by its scope (D8): the root's (a parameter, an annotated \`let\`, \`self\`), a struct field's (P2, in the
    /// struct's file), an array's element (P3), a method's written return (P6; the method found by the
    /// type, one only). None when a step is not written, the scope does not decide, or it is not one.
    fn path_type(&self, occurrence: &str) -> Option<PathType<'g>> {
        let evidence = self.call_evidence.get(occurrence)?;
        let end = evidence.start_byte + written_receiver(self.label(occurrence))?.len();
        let facts = self.file_facts(&evidence.path)?;
        let p = facts.rust_paths.get(&(evidence.start_byte, end))?;
        let mut at = Cursor::Type(self.rust_type_at(&evidence.path, p.root.at, &p.root.name), p.root.args.clone());
        for step in &p.steps {
            at = match (step, at) {
                (PathStep::Field(field), Cursor::Type(TypeAt::Project(id), _)) if self.kind(id) == "struct" => {
                    let file = *self.declared_in.get(id)?;
                    let fields = self.file_facts(file)?.rust_structs.get(&last_segment(self.label(id)))?.clone()?.fields;
                    self.cursor(fields.get(field)?, file)?
                }
                (PathStep::Index, Cursor::Array(element, file)) => self.cursor(&element, file)?,
                (PathStep::Method(name), Cursor::Type(TypeAt::Project(id), _)) => {
                    let found = self.methods_of_type(id, name);
                    let [method] = found.as_slice() else { return None };
                    match self.scoped_return(method)? {
                        (TypeAt::Unknown, _) => return None,
                        (ty, _) => Cursor::Type(ty, None),
                    }
                }
                _ => return None,
            };
        }
        match at {
            Cursor::Type(TypeAt::Project(id), args) => Some(PathType::Project(id, args)),
            Cursor::Type(TypeAt::Outside(name), _) => Some(PathType::Outside(name)),
            _ => None,
        }
    }

    /// Step 4b: where a field's written type leaves a path.
    fn cursor(&self, field: &FieldType, file: &'g str) -> Option<Cursor<'g>> {
        match field {
            FieldType::Named(w) => Some(Cursor::Type(self.rust_type_at(file, w.at, &w.name), w.args.clone())),
            FieldType::Array(element) => Some(Cursor::Array((**element).clone(), file)),
            FieldType::Other => None,
        }
    }

    /// Step 4b (P6): the methods of a name in the impls whose written type the scope of their file says
    /// is \`ty\`.
    fn methods_of_type(&self, ty: &str, name: &str) -> Vec<&'g str> {
        let Some(methods) = self.methods_by_name.get(name) else { return vec![] };
        methods.iter().copied().filter(|m| self.impl_type(m).is_some_and(|t| matches!(t, TypeAt::Project(id) if id == ty))).collect()
    }

    /// Step 4b: the written type of the impl a method is in, by the scope of the impl's file.
    fn impl_type(&self, method: &str) -> Option<TypeAt<'g>> {
        let owner = self.container(method).filter(|o| self.kind(o) == "impl")?;
        let name = impl_parts(self.label(owner)).0?;
        Some(self.rust_type_at(self.declared_in.get(owner)?, self.declared_at.get(owner).copied()?, &name))
    }

    /// Step 4b (P5, P6; D8): a Rust method's written return, by the scope of its file (\`Self\` is its impl's
    /// type), with whether it is written as a reference. None for a declaration that is not called; Unknown
    /// for no return, a wrapper, a generic parameter, or what the scope does not decide.
    fn scoped_return(&self, method: &str) -> Option<(TypeAt<'g>, bool)> {
        if !matches!(self.kind(method), "function" | "method" | "trait_method") {
            return None;
        }
        let Some(occurrence) = self.returns_of.get(method) else { return Some((TypeAt::Unknown, false)) };
        let evidence = self.call_evidence.get(occurrence)?;
        let span = (evidence.start_byte, evidence.end_byte);
        let facts = self.file_facts(&evidence.path)?;
        let Some(Returned::Type { name, by_reference }) = facts.returns.get(&span).cloned() else { return Some((TypeAt::Unknown, false)) };
        if facts.generic_returns.contains(&span) {
            return Some((TypeAt::Unknown, false));
        }
        if name == "Self" {
            return Some((self.impl_type(method).unwrap_or(TypeAt::Unknown), by_reference));
        }
        Some((self.rust_type_at(&evidence.path, evidence.start_byte, &name), by_reference))
    }

    /// Step 4b (P4): the generic arguments written for the receiver's type, when its path gives them.
    fn receiver_args(&self, occurrence: &str) -> Option<String> {
        match self.path_type(occurrence) {
            Some(PathType::Project(_, args)) => args,
            _ => None,
        }
    }

    /// Step 4b (RD-76, D5): whether the code shows that a method call's receiver, which no rule gives a
    /// type, takes it from outside what the project writes: the receiver is written as an operator
    /// expression or bound to one (Rust), or it is, or is bound to, calls the rule sends out of the
    /// project or leaves without a candidate. Then a dashed link says \`RECEIVER_TYPE_NOT_WRITTEN\`.
    pub fn receiver_type_not_written(&self, caller: &str, occurrence: &str) -> bool {
        if self.kind(occurrence) != "method_call_observed" || self.python_receiver(caller, occurrence).is_some() || !self.receiver_types(caller, occurrence).is_empty() {
            return false;
        }
        let Some(evidence) = self.call_evidence.get(occurrence) else { return false };
        let Some(receiver) = written_receiver(self.label(occurrence)) else { return false };
        let span = (evidence.start_byte, evidence.start_byte + receiver.len());
        let Some(facts) = self.file_facts(&evidence.path) else { return false };
        if facts.operator_receivers.contains(&span) {
            return true;
        }
        let path = evidence.path.as_str();
        let calls = match facts.bound_calls.get(&span) {
            Some(calls) => calls.clone(),
            None if self.call_at.contains_key(&(path, span.0, span.1)) => vec![span],
            None => return false,
        };
        let outer = self.inner.replace(true);
        let outside = !calls.is_empty()
            && calls.iter().all(|(s, e)| {
                self.call_at.get(&(path, *s, *e)).is_some_and(|&(call, observer)| matches!(self.resolve(observer, call, None), Resolution::NoCandidate | Resolution::RuledOut(_) | Resolution::OutOfChain))
            });
        self.inner.set(outer);
        outside
    }
`);

// ---------- P5: a Rust method call binds a type only by a full link, and its return by the scope ----------
rep(F, `        for (start, end) in calls {
            let &(call, observer) = self.call_at.get(&(evidence.path.as_str(), start, end))?;
            for target in self.binding_targets(observer, call)? {
                let returned = self.returned_type(target)?;`,
`        for (start, end) in calls {
            let &(call, observer) = self.call_at.get(&(evidence.path.as_str(), start, end))?;
            // Step 4b (P5, D8): \`let x = r.m(..)\` (Rust) by the method's return, read by the scope.
            let scoped = self.kind(call) == "method_call_observed" && self.graph.nodes[observer].language == "rust";
            for target in self.binding_targets(observer, call)? {
                let returned = match scoped {
                    true => match self.scoped_return(target)? {
                        (TypeAt::Project(id), _) => ByReturn::Named(last_segment(self.label(id))),
                        (TypeAt::Outside(name), by_reference) => ByReturn::Outside(name, by_reference),
                        (TypeAt::Unknown, _) => ByReturn::Undecided,
                    },
                    false => self.returned_type(target)?,
                };`);
rep(F, `        let targets = match self.resolve(observer, call, None) {
            Resolution::Linked(_, targets) => targets,`,
`        // Step 4b (P5, D4): a Rust method call binds a type only by a full link: one target, by the type,
        // the receiver, an import or the scope, and not production code reaching test code.
        if self.kind(call) == "method_call_observed" && self.graph.nodes[observer].language == "rust" {
            let test = |id: &str| self.graph.nodes.get(id).is_some_and(|n| n.test_criterion.is_some());
            return match self.resolve(observer, call, None) {
                Resolution::Linked(how, targets) if targets.len() == 1 && !matches!(how, How::Unique | How::Trait) && (test(observer) || !test(targets[0])) => Some(targets),
                _ => None,
            };
        }
        let targets = match self.resolve(observer, call, None) {
            Resolution::Linked(_, targets) => targets,`);

// ---------- P4: the written generic arguments narrow the impls of the type ----------
rep(F, `            let own: Vec<&'g str> =
                methods.iter().copied().filter(|m| self.owner_of(m).is_some_and(|(t, _)| t.is_some_and(|t| types.contains(&t)))).collect();`,
`            let own: Vec<&'g str> =
                methods.iter().copied().filter(|m| self.owner_of(m).is_some_and(|(t, _)| t.is_some_and(|t| types.contains(&t)))).collect();
            // Step 4b (P4): \`Matrix<4>\` written for the receiver leaves out \`impl Matrix<3>\`; only when both
            // are literals (\`impl<const D: usize> Matrix<D>\` fits any).
            let own = match self.receiver_args(occurrence) {
                Some(args) if literal(&args) => own.into_iter().filter(|m| self.container(m).and_then(|o| impl_args(self.label(o))).map_or(true, |a| !literal(&a) || a == args)).collect(),
                _ => own,
            };`);
rep(F, `/// Step 2.4a (Rust): the blocks around \`at\` that declare items, inside the module, innermost first.`,
`/// Step 4b (P4): the generic arguments written on an impl's type: \`impl Matrix<4>\` -> \`4\`.
fn impl_args(label: &str) -> Option<String> {
    let rest = label.strip_prefix("impl ")?;
    let ty = rest.rsplit(" for ").next()?;
    let (_, args) = ty.split_once('<')?;
    Some(args.strip_suffix('>')?.replace(' ', ""))
}

/// Step 4b (P4): generic arguments that are all integer literals.
fn literal(args: &str) -> bool {
    args.split(',').all(|a| !a.is_empty() && a.chars().all(|c| c.is_ascii_digit()))
}

/// Step 2.4a (Rust): the blocks around \`at\` that declare items, inside the module, innermost first.`);
console.log('resolve.rs ok');
