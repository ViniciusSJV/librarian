//! Rust adapter (syn). Only syntactic declarations and occurrences.
//! No macro expansion, cfg evaluation or name resolution.
use super::{Extraction, Extractor, Occurrence, OwnerSyntax};
use crate::{hash, Chunk, Diagnostic, Source, Symbol};
use proc_macro2::Span;
use syn::{
    spanned::Spanned,
    visit::{self, Visit},
};

/// `g6` adds named struct fields, field accesses and call candidates (profile v3).
/// `g6d` adds struct literals, field writes and the type written in an impl (profile v4).
/// `v5` adds enum variants, names used as values, struct patterns and loops (profile v5).
/// `v6` adds closures of iterator chains as loops and the written type of a method call's
/// receiver (profile v7).
/// `v7` adds the written type of a field access's or write's base (`group.transform = ..`) (profile v8).
/// Without them, records and occurrences are exactly those of the frozen v1 adapter.
pub(crate) struct Rust {
    g6: bool,
    g6d: bool,
    v5: bool,
    v6: bool,
    v7: bool,
    /// Step 2.3a: each receiver_type records the rule that gave the type.
    v8: bool,
    /// Step 3 (profile v10): each symbol's identity (RD-106 to RD-108) and the closures, for the
    /// lambda mark of the occurrences inside them (RD-49).
    v9: bool,
    /// Step 4 (profile v11; RD-16, RD-131): `#[cfg(test)]` marks test code too, and each mark records
    /// its criterion, with what a marked item holds and the `tests/` folder (`mark_tests`).
    v10: bool,
}

pub(crate) static RUST: Rust = Rust { g6: false, g6d: false, v5: false, v6: false, v7: false, v8: false, v9: false, v10: false };
pub(crate) static RUST_V3: Rust = Rust { g6: true, g6d: false, v5: false, v6: false, v7: false, v8: false, v9: false, v10: false };
pub(crate) static RUST_V4: Rust = Rust { g6: true, g6d: true, v5: false, v6: false, v7: false, v8: false, v9: false, v10: false };
pub(crate) static RUST_V5: Rust = Rust { g6: true, g6d: true, v5: true, v6: false, v7: false, v8: false, v9: false, v10: false };
pub(crate) static RUST_V6: Rust = Rust { g6: true, g6d: true, v5: true, v6: true, v7: false, v8: false, v9: false, v10: false };
pub(crate) static RUST_V7: Rust = Rust { g6: true, g6d: true, v5: true, v6: true, v7: true, v8: false, v9: false, v10: false };
pub(crate) static RUST_V8: Rust = Rust { g6: true, g6d: true, v5: true, v6: true, v7: true, v8: true, v9: false, v10: false };
pub(crate) static RUST_V9: Rust = Rust { g6: true, g6d: true, v5: true, v6: true, v7: true, v8: true, v9: true, v10: false };
pub(crate) static RUST_V10: Rust = Rust { g6: true, g6d: true, v5: true, v6: true, v7: true, v8: true, v9: true, v10: true };

impl Extractor for Rust {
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
        let (tree, offset) = match parse(text) {
            Ok(parsed) => parsed,
            Err(error) => return failure("rust_parse_error", error.to_string()),
        };
        let mut visitor = Declarations {
            g6: self.g6,
            v5: self.v5,
            source,
            bytes,
            offset,
            scope: vec![],
            symbols: vec![],
            chunks: vec![],
            ids: self.v9,
            tests: self.v10,
            descriptors: vec![],
            impl_segment: None,
        };
        visitor.visit_file(&tree);
        if self.v9 {
            super::number_identities(&mut visitor.symbols);
        }
        if self.v10 {
            super::mark_tests(&source.path, &mut visitor.symbols, &visitor.chunks, "attribute", true);
        }
        Extraction {
            symbols: visitor.symbols,
            chunks: visitor.chunks,
            diagnostics: vec![],
        }
    }

    fn observe(&self, bytes: &[u8]) -> Vec<Occurrence> {
        let Ok(text) = std::str::from_utf8(bytes) else {
            return vec![];
        };
        let Ok((tree, offset)) = parse(text) else {
            return vec![];
        };
        let mut shapes = Shapes::default();
        if self.v6 {
            shapes.visit_file(&tree);
        }
        let mut observer = Occurrences {
            g6: self.g6,
            g6d: self.g6d,
            v5: self.v5,
            v6: self.v6,
            v7: self.v7,
            v8: self.v8,
            offset,
            found: vec![],
            impl_type: None,
            locals: vec![],
            shapes,
            impl_name: None,
            types: vec![],
            rules: vec![],
            refs: vec![],
            written: None,
            bound: vec![],
            bound_calls: None,
            paths: None,
            written_types: vec![],
            impl_written: None,
            generics: vec![],
            operators: None,
            operator_bound: vec![],
        };
        observer.visit_file(&tree);
        observer.found
    }

    /// Step 2.2: each method call receiver's written type, and whether it is a reference.
    fn call_facts(&self, bytes: &[u8]) -> crate::resolve::CallFacts {
        let Ok(text) = std::str::from_utf8(bytes) else { return Default::default() };
        let Ok((tree, offset)) = parse(text) else { return Default::default() };
        let mut shapes = Shapes { offset, ..Default::default() };
        if self.v6 {
            shapes.visit_file(&tree);
        }
        let mut observer = Occurrences {
            g6: self.g6,
            g6d: self.g6d,
            v5: self.v5,
            v6: self.v6,
            v7: self.v7,
            v8: self.v8,
            offset,
            found: vec![],
            impl_type: None,
            locals: vec![],
            shapes,
            impl_name: None,
            types: vec![],
            rules: vec![],
            refs: vec![],
            written: Some(BTreeMap::new()),
            bound: vec![],
            bound_calls: Some(BTreeMap::new()),
            paths: Some(BTreeMap::new()),
            written_types: vec![],
            impl_written: None,
            generics: vec![],
            operators: Some(BTreeMap::new()),
            operator_bound: vec![],
        };
        observer.visit_file(&tree);
        let mut returns = Returns { offset, out: BTreeMap::new(), generics: vec![], generic: std::collections::BTreeSet::new() };
        returns.visit_file(&tree);
        // Step 2.4a (DEC-42): the file's modules, their `use` items and type aliases, and the
        // variables of each function.
        let mut modules = Modules { offset, modules: vec![crate::resolve::RustModule { start: 0, end: usize::MAX, ..Default::default() }], blocks: vec![], open: vec![(false, 0)], variables: BTreeMap::new() };
        modules.visit_file(&tree);
        // Step 5b (D2): the macro invocations and definitions, tokens read and never expanded.
        let mut macros = Macros { offset, calls: vec![], defined: Default::default() };
        macros.visit_file(&tree);
        crate::resolve::CallFacts {
            macros: macros.calls,
            macro_definitions: macros.defined,
            receiver_types: observer.written.unwrap_or_default(),
            bound_calls: observer.bound_calls.unwrap_or_default(),
            returns: returns.out,
            modules: modules.modules,
            blocks: modules.blocks,
            variables: modules.variables,
            rust_paths: observer.paths.unwrap_or_default(),
            rust_structs: observer.shapes.structs,
            generic_returns: returns.generic,
            operator_receivers: observer.operators.unwrap_or_default(),
            ..Default::default()
        }
    }

    fn candidate_kinds(&self) -> &'static [&'static str] {
        &["struct", "enum", "trait", "type", "union"]
    }

    fn candidate_kinds_for(&self, occurrence: &str) -> &'static [&'static str] {
        if self.v6 && occurrence == "receiver_type" {
            return &["struct", "enum", "union", "type", "trait"];
        }
        match (self.v5, occurrence) {
            // A tuple variant or tuple struct is built by a call (`Shape::Sphere(r)`).
            (true, "call_observed") => return &["function", "method", "trait_method", "variant", "struct"],
            (true, "name_reference") => return &["const", "static", "variant", "function", "method", "struct"],
            (true, "struct_literal") => return &["struct", "enum", "union", "type", "variant"],
            (true, "struct_pattern") => return &["struct", "union", "variant"],
            (true, "field_pattern") => return &["field"],
            _ => {}
        }
        match (self.g6, occurrence) {
            (true, "call_observed" | "method_call_observed") => &["function", "method", "trait_method"],
            (true, "attribute_access" | "field_assign" | "field_init") => &["field"],
            (true, "impl_self_type" | "struct_literal") => &["struct", "enum", "union", "type"],
            _ => self.candidate_kinds(),
        }
    }

    fn navigation_kinds(&self) -> &'static [&'static str] {
        &["module", "impl"]
    }

    fn owner_syntax(&self) -> Option<&'static OwnerSyntax> {
        self.g6d.then_some(&OWNER)
    }

    fn call_kinds(&self) -> &'static [&'static str] {
        &["call_observed", "method_call_observed"]
    }

    /// Step 3: every closure of the file, its whole range (RD-49).
    fn anonymous_spans(&self, bytes: &[u8]) -> Vec<(usize, usize)> {
        if !self.v9 {
            return vec![];
        }
        let Ok(text) = std::str::from_utf8(bytes) else { return vec![] };
        let Ok((tree, offset)) = parse(text) else { return vec![] };
        struct Closures(usize, Vec<(usize, usize)>);
        impl<'ast> Visit<'ast> for Closures {
            fn visit_expr_closure(&mut self, c: &'ast syn::ExprClosure) {
                let r = c.span().byte_range();
                self.1.push((r.start + self.0, r.end + self.0));
                visit::visit_expr_closure(self, c);
            }
        }
        let mut found = Closures(offset, vec![]);
        found.visit_file(&tree);
        found.1
    }

    fn matched_only(&self) -> &'static [&'static str] {
        if self.v5 {
            &["name_reference", "struct_pattern", "field_pattern"]
        } else {
            &[]
        }
    }
}

/// A method's owner is the type its impl names; fields are written by assignment or literal.
static OWNER: OwnerSyntax = OwnerSyntax {
    method_kinds: &["method"],
    owner_containers: &[],
    naming_container: Some(("impl", "impl_self_type")),
    owner_kinds: &["struct", "enum", "union"],
    receiver: "self",
    read: "attribute_access",
    write: Some("field_assign"),
    literal: Some(("struct_literal", "field_init", "Self")),
};

/// Step 4 (RD-131): `#[cfg(test)]`, or `#[cfg(all(..))]` with `test` among its arguments: the item
/// exists only when testing. A `cfg` that only admits a test build (`any(test, ..)`, `not(test)`)
/// does not mark.
fn cfg_test(attribute: &syn::Attribute) -> bool {
    let syn::Meta::List(list) = &attribute.meta else { return false };
    if !list.path.is_ident("cfg") {
        return false;
    }
    let tokens: String = list.tokens.to_string().chars().filter(|c| !c.is_whitespace()).collect();
    if tokens == "test" {
        return true;
    }
    let Some(inner) = tokens.strip_prefix("all(").and_then(|t| t.strip_suffix(')')) else { return false };
    let mut depth = 0;
    let mut start = 0;
    let mut parts = vec![];
    for (i, c) in inner.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(&inner[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&inner[start..]);
    parts.contains(&"test")
}

/// parse_file strips a UTF-8 BOM and shebang before parsing; the offset restores original bytes.
fn parse(text: &str) -> syn::Result<(syn::File, usize)> {
    let tree = syn::parse_file(text)?;
    let offset = if text.starts_with('\u{feff}') { 3 } else { 0 }
        + tree.shebang.as_ref().map_or(0, String::len);
    Ok((tree, offset))
}

struct Declarations<'a> {
    g6: bool,
    v5: bool,
    source: &'a Source,
    bytes: &'a [u8],
    offset: usize,
    scope: Vec<String>,
    symbols: Vec<Symbol>,
    chunks: Vec<Chunk>,
    /// Step 3: whether symbols get an identity.
    ids: bool,
    /// Step 4: whether `#[cfg(test)]` marks test code (profile v11).
    tests: bool,
    /// Step 3: the descriptor of each enclosing declaration, and whether it is a function (an
    /// item inside a function body belongs to the enclosing module, as in rust-analyzer; RD-108).
    descriptors: Vec<(String, bool)>,
    /// Step 3: the descriptor of the impl about to be added (RD-107).
    impl_segment: Option<String>,
}

impl Declarations<'_> {
    /// Adds a declaration and returns its own descriptor (empty before profile v10).
    fn add(&mut self, kind: &str, name: String, span: Span, attrs: &[syn::Attribute]) -> String {
        use crate::identity::escape;
        let segment = if !self.ids {
            String::new()
        } else {
            match kind {
                "impl" => self.impl_segment.take().unwrap_or_default(),
                "module" => format!("{}/", escape(&name)),
                "function" | "method" | "trait_method" => format!("{}().", escape(&name)),
                "field" | "const" | "static" => format!("{}.", escape(&name)),
                _ => format!("{}#", escape(&name)),
            }
        };
        let identity = self.ids.then(|| {
            let mut d = crate::identity::rust_file(&self.source.path);
            for (s, function) in &self.descriptors {
                if !function {
                    d.push_str(s);
                }
            }
            d + &segment
        });
        let parsed_range = span.byte_range();
        let range = (parsed_range.start + self.offset)..(parsed_range.end + self.offset);
        let id = format!("{}:{}:{}:{}", self.source.id, kind, range.start, range.end);
        let mut qualified = self.scope.clone();
        qualified.push(name.clone());
        self.symbols.push(Symbol {
            id: id.clone(),
            source_id: self.source.id.clone(),
            name,
            qualified_name: qualified.join("::"),
            kind: kind.into(),
            // This is an attribute observation, not evidence that a test ran.
            is_test: attrs.iter().any(|a| a.path().is_ident("test")) || (self.tests && attrs.iter().any(cfg_test)),
            chunk_id: id.clone(),
            identity,
            order_dependent: false,
            test_criterion: None,
        });
        self.chunks.push(Chunk {
            id,
            source_id: self.source.id.clone(),
            start_byte: range.start,
            end_byte: range.end,
            start_line: crate::line_at(self.bytes, range.start),
            end_line: crate::line_at(self.bytes, range.end.saturating_sub(1)),
            sha256: hash(&self.bytes[range]),
        });
        segment
    }

    fn span_text(&self, span: Span) -> String {
        let range = span.byte_range();
        String::from_utf8_lossy(&self.bytes[range.start + self.offset..range.end + self.offset])
            .into_owned()
    }
}

impl<'ast> Visit<'ast> for Declarations<'_> {
    fn visit_item(&mut self, item: &'ast syn::Item) {
        let declaration = match item {
            syn::Item::Fn(i) => Some(("function", i.sig.ident.to_string(), &i.attrs)),
            syn::Item::Struct(i) => Some(("struct", i.ident.to_string(), &i.attrs)),
            syn::Item::Enum(i) => Some(("enum", i.ident.to_string(), &i.attrs)),
            syn::Item::Union(i) => Some(("union", i.ident.to_string(), &i.attrs)),
            syn::Item::Trait(i) => Some(("trait", i.ident.to_string(), &i.attrs)),
            syn::Item::Type(i) => Some(("type", i.ident.to_string(), &i.attrs)),
            syn::Item::Mod(i) => Some(("module", i.ident.to_string(), &i.attrs)),
            syn::Item::Const(i) => Some(("const", i.ident.to_string(), &i.attrs)),
            syn::Item::Static(i) => Some(("static", i.ident.to_string(), &i.attrs)),
            syn::Item::Impl(i) => {
                let target = self.span_text(i.self_ty.span());
                if self.ids {
                    // RD-107: the trait as rust-analyzer writes it.
                    use crate::identity::{escape, rust_trait};
                    let mut segment = format!("impl#[{}]", escape(&target));
                    if let Some((path, _)) = &i.trait_ {
                        if let Some(last) = path.segments.last() {
                            let arguments: Option<Vec<String>> = match &last.arguments {
                                syn::PathArguments::AngleBracketed(a) => Some(a.args.iter().map(|x| self.span_text(x.span())).collect()),
                                _ => None,
                            };
                            segment += &format!("[{}]", escape(&rust_trait(&last.ident.to_string(), arguments.as_deref(), &target)));
                        }
                    }
                    self.impl_segment = Some(segment);
                }
                let name = match &i.trait_ {
                    Some((path, _)) => {
                        format!("impl {} for {}", self.span_text(path.span()), target)
                    }
                    None => format!("impl {}", target),
                };
                Some(("impl", name, &i.attrs))
            }
            _ => None,
        };
        if let Some((kind, name, attrs)) = declaration {
            let segment = self.add(kind, name.clone(), item.span(), attrs);
            self.scope.push(name);
            self.descriptors.push((segment, kind == "function"));
            // Named fields are declarations of their struct; tuple fields have no name to match.
            if let (true, syn::Item::Struct(s)) = (self.g6, item) {
                for field in &s.fields {
                    if let Some(ident) = &field.ident {
                        self.add("field", ident.to_string(), field.span(), &field.attrs);
                    }
                }
            }
            // v5: each variant is a declaration of its enum (`Shape::Sphere`).
            if let (true, syn::Item::Enum(e)) = (self.v5, item) {
                for variant in &e.variants {
                    self.add("variant", variant.ident.to_string(), variant.span(), &variant.attrs);
                }
            }
            visit::visit_item(self, item);
            self.scope.pop();
            self.descriptors.pop();
        } else {
            visit::visit_item(self, item);
        }
    }

    fn visit_impl_item_fn(&mut self, item: &'ast syn::ImplItemFn) {
        let name = item.sig.ident.to_string();
        let segment = self.add("method", name.clone(), item.span(), &item.attrs);
        self.scope.push(name);
        self.descriptors.push((segment, true));
        visit::visit_impl_item_fn(self, item);
        self.scope.pop();
        self.descriptors.pop();
    }

    fn visit_trait_item_fn(&mut self, item: &'ast syn::TraitItemFn) {
        let name = item.sig.ident.to_string();
        let segment = self.add("trait_method", name.clone(), item.span(), &item.attrs);
        self.scope.push(name);
        self.descriptors.push((segment, true));
        visit::visit_trait_item_fn(self, item);
        self.scope.pop();
        self.descriptors.pop();
    }
}

/// Written types, returns, calls and bindings. Calls are never linked to presumed targets.
struct Occurrences {
    g6: bool,
    g6d: bool,
    v5: bool,
    v6: bool,
    v7: bool,
    v8: bool,
    offset: usize,
    found: Vec<Occurrence>,
    /// Span of the type written in the impl being visited: it is `impl_self_type`, not also a
    /// type reference.
    impl_type: Option<std::ops::Range<usize>>,
    /// v5: names bound in each enclosing function (parameters, `let`, patterns, closures). A
    /// one-segment path with one of these names is a local, not a use of a declaration.
    locals: Vec<std::collections::BTreeSet<String>>,
    /// v6: field and variant types declared in this file.
    shapes: Shapes,
    /// v6: the type written in the impl being visited, by its last segment.
    impl_name: Option<String>,
    /// v6: names with a written type in each enclosing function. A later binding of the same
    /// name replaces the earlier one; blocks are not scopes.
    types: Vec<BTreeMap<String, String>>,
    /// Step 2.3a: the rule that gave each of those types (parametro, anotacao, self, construtor,
    /// caminho, retorno, campo, item, variante).
    rules: Vec<BTreeMap<String, &'static str>>,
    /// Step 2.2: names whose written type is a reference, in each enclosing function.
    refs: Vec<std::collections::BTreeSet<String>>,
    /// Step 2.2: when Some, each receiver_type's span, type and whether it is a reference, for
    /// the rule's file facts; the occurrences themselves do not change.
    written: Option<BTreeMap<(usize, usize), (String, bool)>>,
    /// Step 2.3c: names bound by `let x = T::f(..)` or `let x = f(..)` in each enclosing function,
    /// with the span of the call (as the call occurrence records it).
    bound: Vec<BTreeMap<String, (usize, usize)>>,
    /// Step 2.3c: when Some, each receiver bound so, for the rule's file facts.
    bound_calls: Option<BTreeMap<(usize, usize), Vec<(usize, usize)>>>,
    /// Step 4b (RD-76): when Some, each method call receiver written as a path from a name whose type
    /// is written, for the rule's file facts.
    paths: Option<BTreeMap<(usize, usize), crate::resolve::RustPath>>,
    /// Step 4b: the type written for each parameter and annotated `let` in each enclosing function, as
    /// written (name, arguments, where); a later binding of the name takes it away.
    written_types: Vec<BTreeMap<String, crate::resolve::WrittenType>>,
    /// Step 4b: the type written in the impl being visited, for `self` and `Self`.
    impl_written: Option<crate::resolve::WrittenType>,
    /// Step 4b: the generic parameters of the enclosing impls and functions.
    generics: Vec<std::collections::BTreeSet<String>>,
    /// Step 4b (D5, D10): when Some, the receivers written as an operator expression or bound to one,
    /// with the operator's trait.
    operators: Option<BTreeMap<(usize, usize), String>>,
    /// Step 4b (D5): the names an unannotated `let` binds to an operator expression, and its trait, in
    /// each function.
    operator_bound: Vec<BTreeMap<String, String>>,
}

use std::collections::BTreeMap;

/// v6: the types a file declares for struct fields and tuple variants, read before the
/// occurrences. Only this file: a struct declared elsewhere has no known fields.
#[derive(Default)]
struct Shapes {
    /// struct -> field -> (type, element type of a collection).
    fields: BTreeMap<String, BTreeMap<String, (Option<String>, Option<String>)>>,
    /// (enum, variant) -> the type of its only field.
    variants: BTreeMap<(String, String), String>,
    /// v7: free function -> the type its signature returns.
    returns: BTreeMap<String, String>,
    /// Step 2.2: (struct, field) and free functions whose written type is a reference.
    ref_fields: std::collections::BTreeSet<(String, String)>,
    ref_returns: std::collections::BTreeSet<String>,
    /// Step 4b (RD-76): where the file's bytes start in the parsed text.
    offset: usize,
    /// Step 4b: struct -> its named fields' written types; None for a name declared twice in the file.
    structs: BTreeMap<String, Option<crate::resolve::RustStruct>>,
}

impl<'ast> Visit<'ast> for Shapes {
    fn visit_item_struct(&mut self, value: &'ast syn::ItemStruct) {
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
        let fields = self.fields.entry(value.ident.to_string()).or_default();
        for field in &value.fields {
            if let Some(ident) = &field.ident {
                fields.insert(ident.to_string(), (type_name(&field.ty), element_name(&field.ty)));
                if is_reference(&field.ty) {
                    self.ref_fields.insert((value.ident.to_string(), ident.to_string()));
                }
            }
        }
    }
    fn visit_item_fn(&mut self, value: &'ast syn::ItemFn) {
        if let syn::ReturnType::Type(_, ty) = &value.sig.output {
            if let Some(name) = type_name(ty) {
                self.returns.insert(value.sig.ident.to_string(), name);
            }
            if is_reference(ty) {
                self.ref_returns.insert(value.sig.ident.to_string());
            }
        }
        visit::visit_item_fn(self, value);
    }
    fn visit_item_enum(&mut self, value: &'ast syn::ItemEnum) {
        for variant in &value.variants {
            if let syn::Fields::Unnamed(fields) = &variant.fields {
                if let (1, Some(ty)) = (fields.unnamed.len(), fields.unnamed.first().and_then(|f| type_name(&f.ty))) {
                    self.variants.insert((value.ident.to_string(), variant.ident.to_string()), ty);
                }
            }
        }
    }
}

/// Step 5b (RD-148, D2): every macro invocation of a file, with the names its tokens write as calls,
/// and the names of the macros the file defines. The tokens are read as written; nothing is expanded.
struct Macros {
    offset: usize,
    calls: Vec<crate::resolve::MacroCall>,
    defined: std::collections::BTreeSet<String>,
}

impl<'ast> Visit<'ast> for Macros {
    fn visit_item_macro(&mut self, item: &'ast syn::ItemMacro) {
        if item.mac.path.is_ident("macro_rules") {
            if let Some(name) = &item.ident {
                self.defined.insert(name.to_string());
            }
            return;
        }
        visit::visit_item_macro(self, item);
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        let Some(last) = mac.path.segments.last() else { return };
        let close = match &mac.delimiter {
            syn::MacroDelimiter::Paren(p) => p.span,
            syn::MacroDelimiter::Brace(b) => b.span,
            syn::MacroDelimiter::Bracket(b) => b.span,
        };
        let mut calls = vec![];
        written_calls(mac.tokens.clone(), &mut calls);
        self.calls.push(crate::resolve::MacroCall {
            name: last.ident.to_string(),
            start: mac.path.span().byte_range().start + self.offset,
            end: close.close().byte_range().end + self.offset,
            line: mac.path.span().start().line,
            calls,
        });
    }
}

/// Step 5b (D2): the names a token stream writes as calls: a name right before a parenthesized group
/// (`f(..)`, `x.m(..)`, `T::f(..)`), or before a turbofish and then one (`f::<T>(..)`); nested groups too.
/// A macro call inside (`m!(..)`) is not a call by this, and a keyword before parentheses is not one.
fn written_calls(tokens: proc_macro2::TokenStream, out: &mut Vec<String>) {
    use proc_macro2::{Delimiter, TokenTree};
    const KEYWORDS: [&str; 12] = ["if", "while", "match", "return", "for", "in", "fn", "loop", "let", "mut", "as", "move"];
    let trees: Vec<TokenTree> = tokens.into_iter().collect();
    for (i, tree) in trees.iter().enumerate() {
        let TokenTree::Group(group) = tree else { continue };
        if group.delimiter() == Delimiter::Parenthesis {
            // Back over a turbofish: `f :: < .. >`.
            let mut at = i;
            if matches!(trees.get(at.wrapping_sub(1)), Some(TokenTree::Punct(p)) if p.as_char() == '>') {
                let mut depth = 0usize;
                while at > 0 {
                    at -= 1;
                    match &trees[at] {
                        TokenTree::Punct(p) if p.as_char() == '>' => depth += 1,
                        TokenTree::Punct(p) if p.as_char() == '<' => {
                            depth -= 1;
                            if depth == 0 {
                                break;
                            }
                        }
                        _ => {}
                    }
                }
                // `::` before the `<`.
                at = at.saturating_sub(2);
            }
            if let Some(TokenTree::Ident(name)) = at.checked_sub(1).and_then(|j| trees.get(j)) {
                let name = name.to_string();
                if !KEYWORDS.contains(&name.as_str()) {
                    out.push(name.trim_start_matches("r#").to_owned());
                }
            }
        }
        written_calls(group.stream(), out);
    }
}

/// Step 2.3c: what each written return type names, by its span (the `declared_return` span).
struct Returns {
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
/// literal or a one-segment name: `Matrix<4>` -> `4`.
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

/// Step 4b (D5, D10): the trait of the operator an expression is written with, parentheses dropped: `Rem`
/// for `a % b`, `Neg` for `-x`; `bool` for a comparison or `&&`/`||`, whose type is always `bool`. None
/// for anything else (a dereference's type is the reference's; an assignment is `()`).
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
}

/// Step 2.3c: a written return by its last segment, through references (`&Self` is `Self`). A
/// wrapper (`Option`, `Result`, `Box`, `Rc`, `Arc`, `Vec`), a tuple, a slice, `impl Trait` or
/// `dyn Trait` decides nothing (the line of DEC-38).
fn returned(ty: &syn::Type) -> crate::resolve::Returned {
    use crate::resolve::Returned;
    match type_name(ty) {
        Some(name) if !matches!(name.as_str(), "Option" | "Result" | "Box" | "Rc" | "Arc" | "Vec") => Returned::Type { name, by_reference: is_reference(ty) },
        _ => Returned::Undecided,
    }
}

/// Step 2.2: whether a written type is a reference (`&T`, `&mut T`), parentheses dropped.
fn is_reference(ty: &syn::Type) -> bool {
    match ty {
        syn::Type::Reference(_) => true,
        syn::Type::Paren(p) => is_reference(&p.elem),
        syn::Type::Group(g) => is_reference(&g.elem),
        _ => false,
    }
}

/// The written type by its last segment, references and parentheses dropped: `&mut
/// Matrix<4>` -> `Matrix`. None for tuples, slices, functions and the like.
fn type_name(ty: &syn::Type) -> Option<String> {
    match ty {
        syn::Type::Reference(r) => type_name(&r.elem),
        syn::Type::Paren(p) => type_name(&p.elem),
        syn::Type::Group(g) => type_name(&g.elem),
        syn::Type::Path(p) => p.path.segments.last().map(|s| s.ident.to_string()),
        _ => None,
    }
}

/// The element type of a written collection: `Vec<Object>`, `[Object; 4]`, `&[Object]` ->
/// `Object`.
fn element_name(ty: &syn::Type) -> Option<String> {
    match ty {
        syn::Type::Reference(r) => element_name(&r.elem),
        syn::Type::Paren(p) => element_name(&p.elem),
        syn::Type::Array(a) => type_name(&a.elem),
        syn::Type::Slice(s) => type_name(&s.elem),
        syn::Type::Path(p) => {
            let last = p.path.segments.last()?;
            if !matches!(last.ident.to_string().as_str(), "Vec" | "VecDeque" | "LinkedList" | "BTreeSet" | "HashSet" | "BinaryHeap") {
                return None;
            }
            let syn::PathArguments::AngleBracketed(args) = &last.arguments else { return None };
            match args.args.first()? {
                syn::GenericArgument::Type(t) => type_name(t),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Methods that start or adapt an iterator; a chain of them, down to one of these or a range,
/// is an iterator.
const ITERATOR_SOURCES: &[&str] = &[
    "iter", "iter_mut", "into_iter", "par_iter", "par_iter_mut", "into_par_iter", "par_bridge", "chars", "bytes",
    "char_indices", "lines", "split_whitespace", "windows", "chunks", "chunks_exact", "keys", "values", "values_mut", "drain",
];
const ITERATOR_ADAPTERS: &[&str] = &[
    "enumerate", "zip", "rev", "step_by", "skip", "take", "chain", "cycle", "flatten", "peekable", "copied", "cloned",
    "map", "filter", "filter_map", "flat_map", "inspect", "take_while", "skip_while", "scan", "cartesian_product",
];
/// Methods whose closure runs once per element of the iterator they are called on.
const ITERATOR_BODIES: &[&str] = &[
    "for_each", "map", "filter", "filter_map", "flat_map", "fold", "any", "all", "find", "find_map", "position",
    "try_for_each", "for_each_with", "for_each_init", "map_with", "map_init", "inspect", "take_while", "skip_while",
    "max_by_key", "min_by_key", "max_by", "min_by", "partition", "scan", "reduce",
];

/// Whether an expression is, as written, an iterator: a chain of sources and adapters that
/// ends in a source or a range. `opt.map(..)` is not; `(0..n).map(..)` and `v.iter().map(..)` are.
fn is_iterator(expr: &syn::Expr) -> bool {
    match expr {
        syn::Expr::Range(_) => true,
        syn::Expr::Paren(p) => is_iterator(&p.expr),
        syn::Expr::MethodCall(m) => {
            let name = m.method.to_string();
            ITERATOR_SOURCES.contains(&name.as_str()) || (ITERATOR_ADAPTERS.contains(&name.as_str()) && is_iterator(&m.receiver))
        }
        _ => false,
    }
}

/// Step 2.4a (DEC-42): a file's modules (the file, and each `mod x { .. }` by the span of its
/// declaration, as `Declarations` records it), what their `use` items and `type` aliases bind, and
/// the names each function binds as variables. A block that declares items (a `use` too) is a place
/// of its own: what it binds is seen only inside it.
struct Modules {
    offset: usize,
    modules: Vec<crate::resolve::RustModule>,
    blocks: Vec<crate::resolve::RustModule>,
    /// The open places: whether a block, and its index.
    open: Vec<(bool, usize)>,
    variables: BTreeMap<(usize, usize), std::collections::BTreeSet<String>>,
}

impl Modules {
    fn top(&mut self) -> &mut crate::resolve::RustModule {
        match self.open.last().copied().unwrap_or((false, 0)) {
            (true, i) => &mut self.blocks[i],
            (false, i) => &mut self.modules[i],
        }
    }

    fn span(&self, span: Span) -> (usize, usize) {
        let range = span.byte_range();
        (range.start + self.offset, range.end + self.offset)
    }

    /// `use a::{b, c::d as e, f::*}`: each name bound, with the path it names.
    fn tree(&mut self, prefix: &mut Vec<String>, tree: &syn::UseTree) {
        match tree {
            syn::UseTree::Path(p) => {
                prefix.push(p.ident.to_string());
                self.tree(prefix, &p.tree);
                prefix.pop();
            }
            syn::UseTree::Name(n) if n.ident == "self" => {
                if let Some(last) = prefix.last().cloned() {
                    self.top().uses.insert(last, prefix.clone());
                }
            }
            syn::UseTree::Name(n) => {
                let mut path = prefix.clone();
                path.push(n.ident.to_string());
                self.top().uses.insert(n.ident.to_string(), path);
            }
            syn::UseTree::Rename(r) => {
                let mut path = prefix.clone();
                if r.ident != "self" {
                    path.push(r.ident.to_string());
                }
                self.top().uses.insert(r.rename.to_string(), path);
            }
            syn::UseTree::Glob(_) => {
                let path = prefix.clone();
                self.top().globs.push(path);
            }
            syn::UseTree::Group(g) => {
                for item in &g.items {
                    self.tree(prefix, item);
                }
            }
        }
    }

    fn function(&mut self, span: Span, sig: &syn::Signature, block: &syn::Block) {
        let mut names = Bindings::default();
        for input in &sig.inputs {
            names.visit_fn_arg(input);
        }
        names.visit_block(block);
        let at = self.span(span);
        self.variables.insert(at, names.0);
    }
}

impl<'ast> Visit<'ast> for Modules {
    fn visit_item_mod(&mut self, value: &'ast syn::ItemMod) {
        if value.content.is_none() {
            return;
        }
        let (start, end) = self.span(value.span());
        self.modules.push(crate::resolve::RustModule { start, end, ..Default::default() });
        self.open.push((false, self.modules.len() - 1));
        visit::visit_item_mod(self, value);
        self.open.pop();
    }

    fn visit_block(&mut self, value: &'ast syn::Block) {
        let declared: Vec<&syn::Item> = value.stmts.iter().filter_map(|s| if let syn::Stmt::Item(i) = s { Some(i) } else { None }).collect();
        if declared.is_empty() {
            return visit::visit_block(self, value);
        }
        let (start, end) = self.span(value.span());
        let items = declared.iter().map(|i| self.span(i.span())).collect();
        self.blocks.push(crate::resolve::RustModule { start, end, items, ..Default::default() });
        self.open.push((true, self.blocks.len() - 1));
        visit::visit_block(self, value);
        self.open.pop();
    }

    fn visit_item_use(&mut self, value: &'ast syn::ItemUse) {
        let mut prefix = vec![];
        if value.leading_colon.is_some() {
            prefix.push(String::new());
        }
        self.tree(&mut prefix, &value.tree);
    }

    fn visit_item_type(&mut self, value: &'ast syn::ItemType) {
        if let Some(name) = type_name(&value.ty) {
            self.top().aliases.insert(value.ident.to_string(), name);
        }
        visit::visit_item_type(self, value);
    }

    fn visit_item_fn(&mut self, value: &'ast syn::ItemFn) {
        self.function(value.span(), &value.sig, &value.block);
        visit::visit_item_fn(self, value);
    }

    fn visit_impl_item_fn(&mut self, value: &'ast syn::ImplItemFn) {
        self.function(value.span(), &value.sig, &value.block);
        visit::visit_impl_item_fn(self, value);
    }
}

/// Every name a pattern binds inside a function, closures included.
#[derive(Default)]
struct Bindings(std::collections::BTreeSet<String>);

impl<'ast> Visit<'ast> for Bindings {
    fn visit_pat_ident(&mut self, value: &'ast syn::PatIdent) {
        self.0.insert(value.ident.to_string());
        visit::visit_pat_ident(self, value);
    }
    // A nested item is its own scope.
    fn visit_item(&mut self, _value: &'ast syn::Item) {}
}

impl Occurrences {
    /// G6d: `x.field = ...` (or `+=` and the like) writes the field: a `field_assign`, not also an
    /// access, and only the receiver is visited. False when the target is not a named field.
    fn write(&mut self, target: &syn::Expr) -> bool {
        let syn::Expr::Field(field) = target else { return false };
        let syn::Member::Named(ident) = &field.member else { return false };
        self.push("field_assign", field.span(), Some(ident.to_string()));
        self.base_type(&field.base);
        self.visit_expr(&field.base);
        true
    }

    /// v7: the written type of the base of a field access or write (`group` in
    /// `group.transform = ..`), as a receiver_type spanning the base.
    fn base_type(&mut self, base: &syn::Expr) {
        if self.v7 {
            if let Some(ty) = self.type_of(base) {
                self.note(base, base.span(), &ty);
                self.push_type(base, base.span(), ty);
            }
        }
    }

    fn push(&mut self, kind: &'static str, span: Span, candidate: Option<String>) {
        let range = span.byte_range();
        self.found.push(Occurrence {
            kind,
            start: range.start + self.offset,
            end: range.end + self.offset,
            candidate,
            label_end: None,
            rule: None,
        });
    }

    /// v5: a loop spans its body; its label is its head, up to `head`.
    fn block(&mut self, kind: &'static str, span: Span, head: Span) {
        let range = span.byte_range();
        self.found.push(Occurrence {
            kind,
            start: range.start + self.offset,
            end: range.end + self.offset,
            candidate: None,
            label_end: Some(head.byte_range().end + self.offset),
            rule: None,
        });
    }

    /// v5: visits a function with the names it binds as its locals. v6: and with the types
    /// written for its parameters.
    fn scoped(&mut self, bindings: Bindings, sig: &syn::Signature, visit: impl FnOnce(&mut Self)) {
        if !self.v5 {
            return visit(self);
        }
        self.locals.push(bindings.0);
        if self.v6 {
            let mut types = BTreeMap::new();
            let mut rules = BTreeMap::new();
            let mut refs = std::collections::BTreeSet::new();
            for input in &sig.inputs {
                if let syn::FnArg::Typed(typed) = input {
                    if let (syn::Pat::Ident(ident), Some(ty)) = (typed.pat.as_ref(), self.written(&typed.ty)) {
                        types.insert(ident.ident.to_string(), ty);
                        rules.insert(ident.ident.to_string(), "parameter");
                        if is_reference(&typed.ty) {
                            refs.insert(ident.ident.to_string());
                        }
                    }
                }
            }
            self.types.push(types);
            self.rules.push(rules);
            self.refs.push(refs);
            self.bound.push(BTreeMap::new());
            // Step 4b: each parameter's type as written; `Self` is the impl's.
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
            self.operator_bound.push(BTreeMap::new());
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
        }
        self.locals.pop();
    }

    /// Step 4b (RD-76): a type as written, for a parameter or an annotated `let`: `Self` is the impl's.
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

    /// Step 4b (RD-76): a receiver as a path from a name whose type is written: `self`, a parameter or
    /// an annotated `let`; then fields, indexes and method calls.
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

    /// v6: a written type by its last segment, `Self` read as the impl's type.
    fn written(&self, ty: &syn::Type) -> Option<String> {
        type_name(ty).and_then(|t| if t == "Self" { self.impl_name.clone() } else { Some(t) })
    }

    fn bind(&mut self, name: String, ty: String, by_reference: bool, rule: &'static str) {
        if let Some(rules) = self.rules.last_mut() {
            rules.insert(name.clone(), rule);
        }
        if let Some(refs) = self.refs.last_mut() {
            if by_reference {
                refs.insert(name.clone());
            } else {
                refs.remove(&name);
            }
        }
        if let Some(types) = self.types.last_mut() {
            types.insert(name, ty);
        }
    }

    /// Step 2.2: records a receiver's written type for the rule's file facts.
    fn note(&mut self, expr: &syn::Expr, span: Span, ty: &str) {
        let by_reference = self.by_reference(expr);
        let range = span.byte_range();
        if let Some(written) = self.written.as_mut() {
            written.insert((range.start + self.offset, range.end + self.offset), (ty.to_owned(), by_reference));
        }
    }

    /// Step 2.2: whether an expression's written type, as `type_of` reads it, is a reference.
    fn by_reference(&self, expr: &syn::Expr) -> bool {
        match expr {
            syn::Expr::Paren(p) => self.by_reference(&p.expr),
            syn::Expr::Reference(_) => true,
            syn::Expr::Path(p) if p.path.is_ident("self") => false,
            syn::Expr::Path(p) => p.path.get_ident().is_some_and(|i| self.refs.last().is_some_and(|r| r.contains(&i.to_string()))),
            syn::Expr::Field(field) => match (field.base.as_ref(), &field.member, self.impl_name.as_ref()) {
                (syn::Expr::Path(base), syn::Member::Named(ident), Some(owner)) if base.path.is_ident("self") => {
                    self.shapes.ref_fields.contains(&(owner.clone(), ident.to_string()))
                }
                _ => false,
            },
            syn::Expr::Call(call) => match call.func.as_ref() {
                syn::Expr::Path(p) if self.v7 && p.path.segments.len() == 1 => self.shapes.ref_returns.contains(&p.path.segments[0].ident.to_string()),
                _ => false,
            },
            _ => false,
        }
    }

    /// v6: the field of the impl's type that `self.f` names, as declared in this file.
    fn own_field(&self, expr: &syn::Expr) -> Option<&(Option<String>, Option<String>)> {
        let syn::Expr::Field(field) = expr else { return None };
        let (syn::Expr::Path(base), syn::Member::Named(ident)) = (field.base.as_ref(), &field.member) else { return None };
        if !base.path.is_ident("self") {
            return None;
        }
        self.shapes.fields.get(self.impl_name.as_ref()?)?.get(&ident.to_string())
    }

    /// v6: the type of an expression when it is written where the expression is: `self` in
    /// an impl, a name with a written type, `self.f` with a field declared in this file,
    /// `T::f(..)` and `T { .. }`.
    fn type_of(&self, expr: &syn::Expr) -> Option<String> {
        match expr {
            syn::Expr::Paren(p) => self.type_of(&p.expr),
            syn::Expr::Reference(r) => self.type_of(&r.expr),
            syn::Expr::Path(p) if p.path.is_ident("self") => self.impl_name.clone(),
            syn::Expr::Path(p) => {
                let name = p.path.get_ident()?.to_string();
                self.types.last()?.get(&name).cloned()
            }
            syn::Expr::Field(_) => self.own_field(expr)?.0.clone(),
            syn::Expr::Call(call) => {
                let syn::Expr::Path(p) = call.func.as_ref() else { return None };
                let segments = &p.path.segments;
                // v7: `f(..)` of a free function of this file, by the type its signature returns.
                if let (true, 1) = (self.v7, segments.len()) {
                    return self.shapes.returns.get(&segments[0].ident.to_string()).cloned();
                }
                let owner = segments.iter().rev().nth(1)?.ident.to_string();
                if owner == "Self" {
                    return self.impl_name.clone();
                }
                owner.starts_with(|c: char| c.is_uppercase()).then_some(owner)
            }
            syn::Expr::Struct(s) => {
                let name = s.path.segments.last()?.ident.to_string();
                if name == "Self" { self.impl_name.clone() } else { Some(name) }
            }
            _ => None,
        }
    }

    /// Step 2.3a: the rule by which `type_of` reads an expression's type, branch by branch.
    fn rule_of(&self, expr: &syn::Expr) -> &'static str {
        match expr {
            syn::Expr::Paren(p) => self.rule_of(&p.expr),
            syn::Expr::Reference(r) => self.rule_of(&r.expr),
            syn::Expr::Path(p) if p.path.is_ident("self") => "self",
            syn::Expr::Path(p) => p.path.get_ident().and_then(|i| self.rules.last()?.get(&i.to_string()).copied()).unwrap_or("annotation"),
            syn::Expr::Field(_) => "field",
            syn::Expr::Call(call) => match call.func.as_ref() {
                syn::Expr::Path(p) if self.v7 && p.path.segments.len() == 1 => "return",
                _ => "path",
            },
            syn::Expr::Struct(_) => "constructor",
            _ => "annotation",
        }
    }

    /// Step 2.3a: a receiver_type with the rule that gave it (v8 of the adapter; none before).
    fn push_type(&mut self, expr: &syn::Expr, span: Span, ty: String) {
        let rule = self.v8.then(|| self.rule_of(expr));
        let range = span.byte_range();
        self.found.push(Occurrence { kind: "receiver_type", start: range.start + self.offset, end: range.end + self.offset, candidate: Some(ty), label_end: None, rule });
    }

    /// v6: the element type of what a `for` walks, when it is a field of the impl's type
    /// declared in this file as a collection: `&self.objects`, `self.objects.iter()`,
    /// `self.objects.iter().enumerate()` (then the second name of the pattern).
    fn element_of(&self, expr: &syn::Expr) -> Option<(String, bool)> {
        match expr {
            syn::Expr::Paren(p) => self.element_of(&p.expr),
            syn::Expr::Reference(r) => self.element_of(&r.expr),
            syn::Expr::MethodCall(m) => match m.method.to_string().as_str() {
                "iter" | "iter_mut" | "into_iter" => self.element_of(&m.receiver),
                "enumerate" => self.element_of(&m.receiver).filter(|(_, e)| !e).map(|(t, _)| (t, true)),
                _ => None,
            },
            syn::Expr::Field(_) => self.own_field(expr)?.1.clone().map(|t| (t, false)),
            _ => None,
        }
    }
}

impl<'ast> Visit<'ast> for Occurrences {
    fn visit_type_path(&mut self, value: &'ast syn::TypePath) {
        if self.impl_type.as_ref() == Some(&value.span().byte_range()) {
            self.impl_type = None;
        } else {
            let name = value.path.segments.last().map(|s| s.ident.to_string());
            self.push("type_reference", value.span(), name);
        }
        visit::visit_type_path(self, value);
    }
    fn visit_item_impl(&mut self, value: &'ast syn::ItemImpl) {
        // G6d: the type an impl is for, by its written name (`impl<T> Shape for Sphere<T>` ->
        // `Sphere`). Trait and generic arguments stay type references.
        if let (true, syn::Type::Path(path)) = (self.g6d, value.self_ty.as_ref()) {
            if let Some(last) = path.path.segments.last() {
                self.push("impl_self_type", last.ident.span(), Some(last.ident.to_string()));
                self.impl_type = Some(path.span().byte_range());
            }
        }
        let outer = self.impl_name.take();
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
        self.impl_written = outer_written;
    }
    fn visit_item_trait(&mut self, value: &'ast syn::ItemTrait) {
        // A trait's default method has no written type for `self`.
        let outer = self.impl_name.take();
        let outer_written = self.impl_written.take();
        visit::visit_item_trait(self, value);
        self.impl_name = outer;
        self.impl_written = outer_written;
    }
    fn visit_expr_struct(&mut self, value: &'ast syn::ExprStruct) {
        // G6d: `Camera { transform, .. }` constructs the written type, and each named field it
        // fills is a `field_init` inside it. `Self` matches no declaration.
        if self.g6d {
            let name = value.path.segments.last().map(|s| s.ident.to_string());
            self.push("struct_literal", value.span(), name);
            for field in &value.fields {
                if let syn::Member::Named(ident) = &field.member {
                    self.push("field_init", ident.span(), Some(ident.to_string()));
                }
            }
        }
        visit::visit_expr_struct(self, value);
    }
    fn visit_expr_assign(&mut self, value: &'ast syn::ExprAssign) {
        if !self.g6d || !self.write(&value.left) {
            return visit::visit_expr_assign(self, value);
        }
        self.visit_expr(&value.right);
    }
    fn visit_expr_binary(&mut self, value: &'ast syn::ExprBinary) {
        use syn::BinOp::*;
        let compound = matches!(value.op, AddAssign(_) | SubAssign(_) | MulAssign(_) | DivAssign(_) | RemAssign(_)
            | BitXorAssign(_) | BitAndAssign(_) | BitOrAssign(_) | ShlAssign(_) | ShrAssign(_));
        if !self.g6d || !compound || !self.write(&value.left) {
            return visit::visit_expr_binary(self, value);
        }
        self.visit_expr(&value.right);
    }
    fn visit_return_type(&mut self, value: &'ast syn::ReturnType) {
        if let syn::ReturnType::Type(_, ty) = value {
            self.push("declared_return", ty.span(), None);
        }
        visit::visit_return_type(self, value);
    }
    fn visit_expr_call(&mut self, value: &'ast syn::ExprCall) {
        // The last path segment is the written name (`Ray::new` -> `new`); never a resolved callee.
        let name = match (self.g6, value.func.as_ref()) {
            (true, syn::Expr::Path(p)) => p.path.segments.last().map(|s| s.ident.to_string()),
            _ => None,
        };
        self.push("call_observed", value.func.span(), name);
        // v5: a called path is the call; it is not also a name used as a value.
        if self.v5 && matches!(value.func.as_ref(), syn::Expr::Path(_)) {
            return value.args.iter().for_each(|a| self.visit_expr(a));
        }
        visit::visit_expr_call(self, value);
    }
    fn visit_expr_path(&mut self, value: &'ast syn::ExprPath) {
        // v5: a path used as a value (`MAX_DEPTH`, `Shape::Sphere`, `Self::helper`) or matched
        // in a pattern, by its last segment. A one-segment local is not a use.
        if self.v5 {
            let segments = &value.path.segments;
            if let Some(last) = segments.last() {
                let name = last.ident.to_string();
                let local = segments.len() == 1 && (name == "self" || self.locals.iter().any(|l| l.contains(&name)));
                if !local {
                    self.push("name_reference", value.span(), Some(name));
                }
            }
        }
        visit::visit_expr_path(self, value);
    }
    fn visit_pat_struct(&mut self, value: &'ast syn::PatStruct) {
        // v5: `Camera { transform, .. }` takes the written type apart; each named field it
        // reads is a `field_pattern`.
        if self.v5 {
            let name = value.path.segments.last().map(|s| s.ident.to_string());
            self.push("struct_pattern", value.span(), name);
            for field in &value.fields {
                if let syn::Member::Named(ident) = &field.member {
                    self.push("field_pattern", ident.span(), Some(ident.to_string()));
                }
            }
        }
        visit::visit_pat_struct(self, value);
    }
    fn visit_pat_tuple_struct(&mut self, value: &'ast syn::PatTupleStruct) {
        if self.v5 {
            let name = value.path.segments.last().map(|s| s.ident.to_string());
            self.push("struct_pattern", value.span(), name);
        }
        // v6: `Object::Sphere(ref sphere)` binds `sphere` to the variant's field type, when
        // the enum is declared in this file.
        if let (true, 1, Some(syn::Pat::Ident(ident))) = (self.v6, value.elems.len(), value.elems.first()) {
            let segments = &value.path.segments;
            if let (Some(variant), Some(owner)) = (segments.last(), segments.iter().rev().nth(1)) {
                let owner = owner.ident.to_string();
                let owner = if owner == "Self" { self.impl_name.clone() } else { Some(owner) };
                if let Some(ty) = owner.and_then(|o| self.shapes.variants.get(&(o, variant.ident.to_string())).cloned()) {
                    self.bind(ident.ident.to_string(), ty, false, "variant");
                }
            }
        }
        visit::visit_pat_tuple_struct(self, value);
    }
    fn visit_expr_for_loop(&mut self, value: &'ast syn::ExprForLoop) {
        if self.v5 {
            self.block("loop", value.span(), value.expr.span());
            // The iterated expression runs once, before the loop.
            self.push("loop_iterable", value.expr.span(), None);
        }
        if self.v6 {
            self.unbind(&value.pat);
            if let Some((ty, enumerated)) = self.element_of(&value.expr) {
                let name = match (value.pat.as_ref(), enumerated) {
                    (syn::Pat::Ident(ident), false) => Some(&ident.ident),
                    (syn::Pat::Tuple(tuple), true) if tuple.elems.len() == 2 => match &tuple.elems[1] {
                        syn::Pat::Ident(ident) => Some(&ident.ident),
                        _ => None,
                    },
                    _ => None,
                };
                if let Some(name) = name {
                    self.bind(name.to_string(), ty, false, "item");
                }
            }
        }
        visit::visit_expr_for_loop(self, value);
    }
    fn visit_expr_closure(&mut self, value: &'ast syn::ExprClosure) {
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
    fn visit_expr_while(&mut self, value: &'ast syn::ExprWhile) {
        if self.v5 {
            self.block("loop", value.span(), value.cond.span());
        }
        visit::visit_expr_while(self, value);
    }
    fn visit_expr_loop(&mut self, value: &'ast syn::ExprLoop) {
        if self.v5 {
            self.block("loop", value.span(), value.loop_token.span());
        }
        visit::visit_expr_loop(self, value);
    }
    fn visit_item_fn(&mut self, value: &'ast syn::ItemFn) {
        let mut bindings = Bindings::default();
        if self.v5 {
            bindings.visit_item_fn(value);
        }
        self.scoped(bindings, &value.sig, |s| visit::visit_item_fn(s, value));
    }
    fn visit_impl_item_fn(&mut self, value: &'ast syn::ImplItemFn) {
        let mut bindings = Bindings::default();
        if self.v5 {
            bindings.visit_impl_item_fn(value);
        }
        self.scoped(bindings, &value.sig, |s| visit::visit_impl_item_fn(s, value));
    }
    fn visit_trait_item_fn(&mut self, value: &'ast syn::TraitItemFn) {
        let mut bindings = Bindings::default();
        if self.v5 {
            bindings.visit_trait_item_fn(value);
        }
        self.scoped(bindings, &value.sig, |s| visit::visit_trait_item_fn(s, value));
    }
    fn visit_expr_method_call(&mut self, value: &'ast syn::ExprMethodCall) {
        // Keep receiver and arguments; no receiver type is inferred.
        let name = self.g6.then(|| value.method.to_string());
        self.push("method_call_observed", value.span(), name);
        if self.v6 {
            // The receiver's type only when it is written (see type_of); never inferred.
            if let Some(ty) = self.type_of(&value.receiver) {
                self.note(&value.receiver, value.receiver.span(), &ty);
                self.push_type(&value.receiver, value.receiver.span(), ty);
            }
            // Step 4b (RD-76): the receiver's path; and (D5) a receiver written as an operator
            // expression or bound to one.
            let range = value.receiver.span().byte_range();
            let span = (range.start + self.offset, range.end + self.offset);
            if self.paths.is_some() {
                if let Some(p) = self.path_of(&value.receiver) {
                    self.paths.as_mut().unwrap().insert(span, p);
                }
            }
            let bound = match value.receiver.as_ref() {
                syn::Expr::Path(p) => p.path.get_ident().and_then(|i| self.operator_bound.last()?.get(&i.to_string()).cloned()),
                _ => None,
            };
            if let Some(trait_name) = operator(&value.receiver).map(str::to_owned).or(bound) {
                if let Some(o) = self.operators.as_mut() {
                    o.insert(span, trait_name);
                }
            }
            // Step 2.3c: a receiver bound by `let x = T::f(..)` or `let x = f(..)`.
            if let syn::Expr::Path(p) = value.receiver.as_ref() {
                let call = p.path.get_ident().and_then(|i| self.bound.last()?.get(&i.to_string()).copied());
                if let (Some(call), Some(calls)) = (call, self.bound_calls.as_mut()) {
                    let range = value.receiver.span().byte_range();
                    calls.insert((range.start + self.offset, range.end + self.offset), vec![call]);
                }
            }
            // A closure run once per element: a loop from the method's name to the closure's
            // end, labelled up to its parameters (`for_each(|(x, y)|`).
            if ITERATOR_BODIES.contains(&value.method.to_string().as_str()) && is_iterator(&value.receiver) {
                for argument in &value.args {
                    if let syn::Expr::Closure(closure) = argument {
                        self.found.push(Occurrence {
                            kind: "loop",
                            start: value.method.span().byte_range().start + self.offset,
                            end: closure.span().byte_range().end + self.offset,
                            candidate: None,
                            label_end: Some(closure.inputs_end.span().byte_range().end + self.offset),
                            rule: None,
                        });
                    }
                }
            }
        }
        visit::visit_expr_method_call(self, value);
    }
    fn visit_expr_field(&mut self, value: &'ast syn::ExprField) {
        if let (true, syn::Member::Named(ident)) = (self.g6, &value.member) {
            self.push("attribute_access", value.span(), Some(ident.to_string()));
            self.base_type(&value.base);
        }
        visit::visit_expr_field(self, value);
    }
    fn visit_local(&mut self, value: &'ast syn::Local) {
        self.push("local_binding", value.pat.span(), None);
        visit::visit_local(self, value);
        // v6: after the value, so `let x = x.f()` reads the earlier `x`.
        if self.v6 {
            let (pat, written, by_reference, rule) = match &value.pat {
                syn::Pat::Type(typed) => (typed.pat.as_ref(), self.written(&typed.ty), is_reference(&typed.ty), "annotation"),
                pat => (
                    pat,
                    value.init.as_ref().and_then(|i| self.type_of(&i.expr)),
                    value.init.as_ref().is_some_and(|i| self.by_reference(&i.expr)),
                    value.init.as_ref().map_or("annotation", |i| self.rule_of(&i.expr)),
                ),
            };
            if let (syn::Pat::Ident(ident), Some(ty)) = (pat, written) {
                self.bind(ident.ident.to_string(), ty, by_reference, rule);
            }
            // Step 4b: an annotated `let` writes the type; any other binding takes it away. An
            // unannotated `let x = <operator expression>` binds `x` to one (D5).
            self.unbind(&value.pat);
            if let syn::Pat::Ident(ident) = pat {
                let name = ident.ident.to_string();
                if let syn::Pat::Type(typed) = &value.pat {
                    if let (Some(w), Some(map)) = (self.written_type(&typed.ty), self.written_types.len().checked_sub(1)) {
                        self.written_types[map].insert(name, w);
                    }
                } else if let Some(trait_name) = value.init.as_ref().and_then(|i| operator(&i.expr)) {
                    if let Some(o) = self.operator_bound.last_mut() {
                        o.insert(name, trait_name.to_owned());
                    }
                }
            }
            // Step 2.3c: `let x = T::f(..)` or `let x = f(..)`, unannotated: the call that binds
            // `x`. Any other binding of `x` takes it away.
            if let syn::Pat::Ident(ident) = &value.pat {
                let call = value.init.as_ref().and_then(|i| match i.expr.as_ref() {
                    syn::Expr::Call(call) if matches!(call.func.as_ref(), syn::Expr::Path(_)) => {
                        let range = call.func.span().byte_range();
                        Some((range.start + self.offset, range.end + self.offset))
                    }
                    // Step 4b (P5): `let x = r.m(..)`, by the method's written return.
                    syn::Expr::MethodCall(call) => {
                        let range = call.span().byte_range();
                        Some((range.start + self.offset, range.end + self.offset))
                    }
                    _ => None,
                });
                if let Some(bound) = self.bound.last_mut() {
                    match call {
                        Some(span) => bound.insert(ident.ident.to_string(), span),
                        None => bound.remove(&ident.ident.to_string()),
                    };
                }
            } else if let syn::Pat::Type(typed) = &value.pat {
                if let (syn::Pat::Ident(ident), Some(bound)) = (typed.pat.as_ref(), self.bound.last_mut()) {
                    bound.remove(&ident.ident.to_string());
                }
            }
        }
    }
}
