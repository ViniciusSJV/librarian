//! Step 5f2 (RD-238, RD-239): the translator against the old reader and against CPython 3.14.10, on
//! the 30 constructions of the RD-237 measurement, byte for byte (`medicao-237\construcoes\`; the
//! CPython rows are `medicao-237\saidas\construcoes-py.tsv`, from its `juiz.py`).
use super::super::{python::{PYTHON_V11, PYTHON_V12}, Extractor};
use crate::Source;
use rustpython_ast::{self as ast, Ranged, Visitor};

/// Who reads each construction: the old reader (v11) and the new one (v12). `Some(code)` is the
/// diagnostic of a file not read.
const READS: &[(&str, Option<&str>, Option<&str>)] = &[
    ("01-except-758", Some("python_parse_error"), None),
    ("02-except-star-758", Some("python_parse_error"), None),
    ("03-except-758-as(invalido)", Some("python_parse_error"), Some("python_parse_error")),
    ("04-tstring-750", Some("python_parse_error"), Some("python_construct_not_supported")),
    ("05-fstring-aspas-701", Some("python_parse_error"), None),
    ("06-default-tipo-696", Some("python_parse_error"), Some("python_construct_not_supported")),
    ("09-fstring-barra-701", Some("python_parse_error"), None),
    ("10-fstring-linhas-701", Some("python_parse_error"), None),
    ("31-print2(invalido)", Some("python_parse_error"), Some("python_parse_error")),
];

/// The old reader's position error with CRLF (RD-238): the only construction both read differently.
const CRLF_ERROR: &str = "35-fstring-linhas-crlf";

fn source(name: &str, bytes: &[u8]) -> Source {
    Source { id: format!("source:{name}"), path: format!("{name}.py"), sha256: crate::hash(bytes), byte_len: bytes.len(), language: "python".into() }
}

fn not_read(x: &dyn Extractor, name: &str, bytes: &[u8]) -> Option<String> {
    x.extract(&source(name, bytes), bytes).diagnostics.first().map(|d| d.code.clone())
}

type Seen = (&'static str, usize, usize, Option<String>, Option<usize>, Option<&'static str>);

fn observed(x: &dyn Extractor, bytes: &[u8]) -> Vec<Seen> {
    x.observe(bytes).into_iter().map(|o| (o.kind, o.start, o.end, o.candidate, o.label_end, o.rule)).collect()
}

/// Each `def`/`class` of the translated tree: its range, which starts at the word (`headed`), as CPython's.
#[derive(Default)]
struct Declarations(Vec<(usize, usize)>);

impl Visitor for Declarations {
    fn visit_stmt_function_def(&mut self, node: ast::StmtFunctionDef) {
        self.0.push((node.range().start().into(), node.range().end().into()));
        self.generic_visit_stmt_function_def(node);
    }
    fn visit_stmt_async_function_def(&mut self, node: ast::StmtAsyncFunctionDef) {
        self.0.push((node.range().start().into(), node.range().end().into()));
        self.generic_visit_stmt_async_function_def(node);
    }
    fn visit_stmt_class_def(&mut self, node: ast::StmtClassDef) {
        self.0.push((node.range().start().into(), node.range().end().into()));
        self.generic_visit_stmt_class_def(node);
    }
}

/// The declarations of the translated tree, in original bytes (after a BOM, as `Python::parse` does).
fn declarations(bytes: &[u8]) -> Vec<(usize, usize)> {
    let text = std::str::from_utf8(bytes).unwrap();
    let offset = if text.starts_with('\u{feff}') { 3 } else { 0 };
    let read = ruff_python_parser::parse_module(&text[offset..]).unwrap();
    let mut found = Declarations::default();
    for stmt in super::suite(&text[offset..], read.suite()).unwrap() {
        found.visit_stmt(stmt);
    }
    let mut out: Vec<(usize, usize)> = found.0.into_iter().map(|(s, e)| (s + offset, e + offset)).collect();
    out.sort();
    out
}

/// The calls and declarations as the CPython rows write them: `c` the callee of a plain call, `m` a
/// method call, whole, and `d` a def or class. A `d` here is the extractor's chunk, which starts at the
/// first decorator (as in v11): only its end is compared; its start is the tree's (`declarations`).
fn rows(x: &dyn Extractor, name: &str, bytes: &[u8]) -> Vec<(usize, usize, char)> {
    let found = x.extract(&source(name, bytes), bytes);
    let mut rows: Vec<(usize, usize, char)> = x.observe(bytes).iter().filter_map(|o| match o.kind {
        "call_observed" => Some((o.start, o.end, 'c')),
        "method_call_observed" => Some((o.start, o.end, 'm')),
        _ => None,
    }).collect();
    for s in found.symbols.iter().filter(|s| matches!(s.kind.as_str(), "function" | "method" | "class")) {
        let c = found.chunks.iter().find(|c| c.id == s.chunk_id).unwrap();
        rows.push((c.start_byte, c.end_byte, 'd'));
    }
    rows.sort();
    rows
}

#[test]
fn who_reads_each_construction() {
    assert_eq!(CONSTRUCTIONS.len(), 30);
    for (name, bytes) in CONSTRUCTIONS {
        let (old, new) = READS.iter().find(|r| r.0 == *name).map_or((None, None), |r| (r.1, r.2));
        assert_eq!(not_read(&PYTHON_V11, name, bytes).as_deref(), old, "v11, {name}");
        assert_eq!(not_read(&PYTHON_V12, name, bytes).as_deref(), new, "v12, {name}");
    }
}

/// The 21 both read: the same records, occurrences, call facts and lambdas, but for the CRLF error.
#[test]
fn same_extraction_where_both_read() {
    let mut compared = 0;
    for (name, bytes) in CONSTRUCTIONS.iter().filter(|(n, _)| !READS.iter().any(|r| r.0 == *n)) {
        compared += 1;
        if *name == CRLF_ERROR {
            continue;
        }
        let (old, new) = (PYTHON_V11.extract(&source(name, bytes), bytes), PYTHON_V12.extract(&source(name, bytes), bytes));
        assert_eq!(old.symbols, new.symbols, "{name}");
        assert_eq!(old.chunks, new.chunks, "{name}");
        assert!(old.diagnostics.is_empty() && new.diagnostics.is_empty(), "{name}");
        assert_eq!(observed(&PYTHON_V11, bytes), observed(&PYTHON_V12, bytes), "{name}");
        assert_eq!(PYTHON_V11.call_facts(bytes), PYTHON_V12.call_facts(bytes), "{name}");
        assert_eq!(PYTHON_V11.anonymous_spans(bytes), PYTHON_V12.anonymous_spans(bytes), "{name}");
    }
    assert_eq!(compared, 21);
}

/// Where the extractor, in v11 as in v12, does not record what CPython has: a call in the default of
/// a lambda parameter (`lambda a=f(1): ...`). A limit of today's extractor, not of the reader.
const EXTRACTOR_GAPS: &[(&str, usize, usize, char)] = &[("28-lambda-compreensao", 13, 14, 'c')];

/// Every construction the new reader reads gives CPython's calls and declarations, byte for byte, but
/// for the extractor's own gaps, which the old reader has too (`same_extraction_where_both_read`).
#[test]
fn calls_and_declarations_as_cpython() {
    let mut files = 0;
    for (name, bytes) in CONSTRUCTIONS {
        if not_read(&PYTHON_V12, name, bytes).is_some() {
            continue;
        }
        files += 1;
        let cpython: Vec<(usize, usize, char)> = CPYTHON.iter().filter(|r| r.0 == *name).map(|r| (r.1, r.2, r.3)).collect();
        let ours = rows(&PYTHON_V12, name, bytes);
        let calls = |r: &[(usize, usize, char)]| r.iter().filter(|x| x.2 != 'd').copied().collect::<Vec<_>>();
        let gaps: Vec<(usize, usize, char)> = EXTRACTOR_GAPS.iter().filter(|g| g.0 == *name).map(|g| (g.1, g.2, g.3)).collect();
        assert_eq!(calls(&ours), calls(&cpython).into_iter().filter(|r| !gaps.contains(r)).collect::<Vec<_>>(), "{name}");
        // Each declaration of the translated tree: CPython's range exactly, from the word (RD-239).
        let mut theirs: Vec<(usize, usize)> = cpython.iter().filter(|x| x.2 == 'd').map(|x| (x.0, x.1)).collect();
        theirs.sort();
        assert_eq!(declarations(bytes), theirs, "{name}");
        // The chunk of each: CPython's end.
        let mut ends: Vec<usize> = ours.iter().filter(|x| x.2 == 'd').map(|x| x.1).collect();
        let mut their_ends: Vec<usize> = theirs.iter().map(|x| x.1).collect();
        ends.sort();
        their_ends.sort();
        assert_eq!(ends, their_ends, "{name}");
    }
    assert_eq!(files, 26);
}

/// `construcoes\35-fstring-linhas-crlf.py`: after a line break inside a triple-quoted f-string, with
/// CRLF, the old reader is 1 byte off per line; the new one is not (RD-238).
#[test]
fn crlf_inside_an_fstring() {
    let bytes = CONSTRUCTIONS.iter().find(|(n, _)| *n == CRLF_ERROR).unwrap().1;
    let calls = |x: &dyn Extractor| x.observe(bytes).into_iter().filter(|o| o.kind == "call_observed").map(|o| (o.start, o.end)).collect::<Vec<_>>();
    assert_eq!(calls(&PYTHON_V11), [(13, 14), (23, 24)]);
    assert_eq!(calls(&PYTHON_V12), [(14, 15), (26, 27)]);
    assert_eq!((&bytes[14..15], &bytes[26..27]), (&b"f"[..], &b"g"[..]));
    // The same text with LF is read alike by both.
    let lf = CONSTRUCTIONS.iter().find(|(n, _)| *n == "36-fstring-linhas-lf").unwrap().1;
    assert_eq!(observed(&PYTHON_V11, lf), observed(&PYTHON_V12, lf));
}

/// The refused constructions name the construction and its line (RD-238, condition 5).
#[test]
fn refusals_name_the_construction_and_the_line() {
    let message = |name: &str| {
        let bytes = CONSTRUCTIONS.iter().find(|(n, _)| *n == name).unwrap().1;
        PYTHON_V12.extract(&source(name, bytes), bytes).diagnostics[0].message.clone()
    };
    assert_eq!(message("04-tstring-750"), "t-string at line 1");
    assert_eq!(message("06-default-tipo-696"), "type parameter default at line 1");
    let refused = |text: &str| {
        let found = PYTHON_V12.extract(&source("x", text.as_bytes()), text.as_bytes());
        assert!(found.symbols.is_empty() && found.chunks.is_empty(), "{text}");
        // Step 5g (RD-257): the facts say the file was not read, and nothing else.
        assert!(PYTHON_V12.observe(text.as_bytes()).is_empty() && PYTHON_V12.call_facts(text.as_bytes()) == crate::resolve::CallFacts { unread: true, ..Default::default() }, "{text}");
        found.diagnostics.iter().map(|d| (d.code.clone(), d.message.clone())).collect::<Vec<_>>()
    };
    let one = |m: &str| vec![("python_construct_not_supported".to_owned(), m.to_owned())];
    // The earliest in the text, whatever the order of the tree; lines end at \n, \r\n or \r.
    assert_eq!(refused("class C[T = Foo]:\n    x = t\"{a}\"\n"), one("type parameter default at line 1"));
    assert_eq!(refused("x = 1\r\ny = 2\rclass C[T = Foo]: pass\n"), one("type parameter default at line 3"));
    assert_eq!(refused("def f[**P = [int]](): pass\n"), one("type parameter default at line 1"));
    assert_eq!(refused("def f[*Ts = *tuple[int]](): pass\n"), one("type parameter default at line 1"));
    assert_eq!(refused("@d(t\"x\")\ndef f(): pass\n"), one("t-string at line 1"));
    assert_eq!(refused("x = f\"{t'{y}'}\"\n"), one("t-string at line 1"));
    assert_eq!(refused("\u{feff}a = 1\nb = t\"\"\n"), one("t-string at line 2"));
    // A bound is held by the old tree; only the default refuses.
    let bound = b"class C[T: Foo]:\n    pass\n";
    let found = PYTHON_V12.extract(&source("bound", bound), bound);
    assert!(found.diagnostics.is_empty() && !found.symbols.is_empty());
}

const CONSTRUCTIONS: &[(&str, &[u8])] = &[
    ("01-except-758", b"try:\n    f()\nexcept A, B:\n    g()\n"),
    ("02-except-star-758", b"try:\n    f()\nexcept* A, B:\n    g()\n"),
    ("03-except-758-as(invalido)", b"try:\n    f()\nexcept A, B as e:\n    g()\n"),
    ("04-tstring-750", b"x = t\"valor {f(x)}\"\n"),
    ("05-fstring-aspas-701", b"x = f\"{d[\"k\"].get(\"z\")} {f(\"a\")}\"\n"),
    ("06-default-tipo-696", b"def f[T = int](a: T) -> T:\n    return g(a)\nclass C[T = h()]:\n    pass\n"),
    ("07-except-star", b"try:\n    f()\nexcept* ValueError:\n    g()\n"),
    ("08-type-alias", b"type A = list[int]\nclass C[T]:\n    def m(self): return f()\n"),
    ("09-fstring-barra-701", b"x = f\"{\"\\n\".join(f(y))}\"\n"),
    ("10-fstring-linhas-701", b"x = f\"{\n    f(y)  # c\n}\"\n"),
    ("11-anotacao-649", b"class A:\n    def m(self) -> B: return f()\nclass B: pass\n"),
    ("12-finally-return-765", b"def h():\n    try:\n        f()\n    finally:\n        return 1\n"),
    ("20-decorador", b"@a.b(1)\n# c\n@c\ndef f():\n    return g()\n\n@(d)\nclass C:\n    @property\n    async def m(self): return await h()\n"),
    ("21-parenteses", b"(a + b).m(1)\n(f)(x)\n((a)).m()\n(yield_)(1).n()\n(\n  a\n  .b()\n  .c()\n)\n"),
    ("22-fstring", b"x = f\"{f(1)} {a.b(2)!r:>{w(3)}} {{z}} \xc3\xa9 {g(4)}\"\ny = f\"\"\"\n{f(1)}\n  {a.b( 2 )}\n\"\"\"\nz = rf\"\\d{f(1)}\"\nw = f\"{f(1)=}\"\n"),
    ("23-textos-colados", b"x = (\"a\" f\"{f(1)}\"\n     \"\xc3\xa9\" f\"{g(2)} {h(3)}\").strip()\n\"a\" \"b\".join(y())\n"),
    ("24-generator", b"f(x for x in g())\nf((x for x in g()))\nsum(h(x) for x in y.z())\n"),
    ("25-fstring-escape", b"x = f\"\\n\\x41\\u00e9 {f(1)} \\N{BULLET} {g(2)}\"\n"),
    ("26-crlf", b"x = f(1)\r\ny = a.b(\r\n  2)\r\n@d\r\ndef g(): h()\r\n"),
    ("27-bom", b"\xef\xbb\xbfx = f(1)\n\xc3\xa7 = a.b(2)\n"),
    ("28-lambda-compreensao", b"l = lambda a=f(1), *b, **c: g(a)\n[p(q) for q in r() if s(q)]\n{k(): v() for _ in w()}\n"),
    ("29-match", b"match f():\n    case A(x=1) if g(): h()\n    case {\"a\": 1, **r}: i()\n    case [*_]: j()\n"),
    ("30-vazio", b""),
    ("31-print2(invalido)", b"print \"a\"\n"),
    ("32-elif", b"if a(): b()\nelif c(): d()\nelse: e()\n"),
    ("33-with", b"with (a() as b, c()): pass\nwith (a(), b()): pass\nwith (a() as x, b() as y,): e()\n"),
    ("34-walrus-kw", b"f(a=(y := g()))\n"),
    ("35-fstring-linhas-crlf", b"x = f\"\"\"a\r\nb {f(1)}\r\n\r\nc {g(2)}\r\n\"\"\"\r\n"),
    ("36-fstring-linhas-lf", b"x = f\"\"\"a\nb {f(1)}\n\nc {g(2)}\n\"\"\"\n"),
    ("37-fstring-colada-crlf", b"x = (\r\n  f\"a {f(1)}\"\r\n  \"b\"\r\n  f\"c {g(2)}\"\r\n)\r\n"),
];

const CPYTHON: &[(&str, usize, usize, char)] = &[
    ("01-except-758", 9, 10, 'c'),
    ("01-except-758", 30, 31, 'c'),
    ("02-except-star-758", 9, 10, 'c'),
    ("02-except-star-758", 31, 32, 'c'),
    ("04-tstring-750", 13, 14, 'c'),
    ("05-fstring-aspas-701", 7, 22, 'm'),
    ("05-fstring-aspas-701", 25, 26, 'c'),
    ("06-default-tipo-696", 0, 42, 'd'),
    ("06-default-tipo-696", 38, 39, 'c'),
    ("06-default-tipo-696", 43, 69, 'd'),
    ("06-default-tipo-696", 55, 56, 'c'),
    ("07-except-star", 9, 10, 'c'),
    ("07-except-star", 37, 38, 'c'),
    ("08-type-alias", 19, 58, 'd'),
    ("08-type-alias", 35, 58, 'd'),
    ("08-type-alias", 55, 56, 'c'),
    ("09-fstring-barra-701", 7, 22, 'm'),
    ("09-fstring-barra-701", 17, 18, 'c'),
    ("10-fstring-linhas-701", 12, 13, 'c'),
    ("11-anotacao-649", 0, 41, 'd'),
    ("11-anotacao-649", 13, 41, 'd'),
    ("11-anotacao-649", 38, 39, 'c'),
    ("11-anotacao-649", 42, 55, 'd'),
    ("12-finally-return-765", 0, 59, 'd'),
    ("12-finally-return-765", 26, 27, 'c'),
    ("20-decorador", 1, 7, 'm'),
    ("20-decorador", 15, 38, 'd'),
    ("20-decorador", 35, 36, 'c'),
    ("20-decorador", 45, 107, 'd'),
    ("20-decorador", 72, 107, 'd'),
    ("20-decorador", 104, 105, 'c'),
    ("21-parenteses", 0, 12, 'm'),
    ("21-parenteses", 14, 15, 'c'),
    ("21-parenteses", 20, 29, 'm'),
    ("21-parenteses", 30, 45, 'm'),
    ("21-parenteses", 31, 37, 'c'),
    ("21-parenteses", 50, 58, 'm'),
    ("21-parenteses", 50, 65, 'm'),
    ("22-fstring", 7, 8, 'c'),
    ("22-fstring", 14, 20, 'm'),
    ("22-fstring", 25, 26, 'c'),
    ("22-fstring", 42, 43, 'c'),
    ("22-fstring", 59, 60, 'c'),
    ("22-fstring", 68, 76, 'm'),
    ("22-fstring", 92, 93, 'c'),
    ("22-fstring", 106, 107, 'c'),
    ("23-textos-colados", 4, 54, 'm'),
    ("23-textos-colados", 12, 13, 'c'),
    ("23-textos-colados", 32, 33, 'c'),
    ("23-textos-colados", 39, 40, 'c'),
    ("23-textos-colados", 55, 72, 'm'),
    ("23-textos-colados", 68, 69, 'c'),
    ("24-generator", 0, 1, 'c'),
    ("24-generator", 13, 14, 'c'),
    ("24-generator", 18, 19, 'c'),
    ("24-generator", 32, 33, 'c'),
    ("24-generator", 38, 41, 'c'),
    ("24-generator", 42, 43, 'c'),
    ("24-generator", 56, 61, 'm'),
    ("25-fstring-escape", 20, 21, 'c'),
    ("25-fstring-escape", 38, 39, 'c'),
    ("26-crlf", 4, 5, 'c'),
    ("26-crlf", 14, 24, 'm'),
    ("26-crlf", 30, 42, 'd'),
    ("26-crlf", 39, 40, 'c'),
    ("27-bom", 7, 8, 'c'),
    ("27-bom", 17, 23, 'm'),
    ("28-lambda-compreensao", 13, 14, 'c'),
    ("28-lambda-compreensao", 28, 29, 'c'),
    ("28-lambda-compreensao", 34, 35, 'c'),
    ("28-lambda-compreensao", 48, 49, 'c'),
    ("28-lambda-compreensao", 55, 56, 'c'),
    ("28-lambda-compreensao", 62, 63, 'c'),
    ("28-lambda-compreensao", 67, 68, 'c'),
    ("28-lambda-compreensao", 80, 81, 'c'),
    ("29-match", 6, 7, 'c'),
    ("29-match", 30, 31, 'c'),
    ("29-match", 35, 36, 'c'),
    ("29-match", 63, 64, 'c'),
    ("29-match", 82, 83, 'c'),
    ("32-elif", 3, 4, 'c'),
    ("32-elif", 8, 9, 'c'),
    ("32-elif", 17, 18, 'c'),
    ("32-elif", 22, 23, 'c'),
    ("32-elif", 32, 33, 'c'),
    ("33-with", 6, 7, 'c'),
    ("33-with", 16, 17, 'c'),
    ("33-with", 33, 34, 'c'),
    ("33-with", 38, 39, 'c'),
    ("33-with", 55, 56, 'c'),
    ("33-with", 65, 66, 'c'),
    ("33-with", 77, 78, 'c'),
    ("35-fstring-linhas-crlf", 14, 15, 'c'),
    ("35-fstring-linhas-crlf", 26, 27, 'c'),
    ("36-fstring-linhas-lf", 13, 14, 'c'),
    ("36-fstring-linhas-lf", 23, 24, 'c'),
    ("37-fstring-colada-crlf", 14, 15, 'c'),
    ("37-fstring-colada-crlf", 36, 37, 'c'),
    ("34-walrus-kw", 0, 1, 'c'),
    ("34-walrus-kw", 10, 11, 'c'),
];
