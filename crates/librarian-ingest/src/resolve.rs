//! The one rule that settles a call: which declaration a written call reaches, and how. Used by
//! "what does it call?" (`Graph::calls_from`), by the operation inventory, and, through the
//! links of `calls_from`, by the envelope and the owner context.
//!
//! A layer over the v2 graph: it reads nodes and edges and adds none. The graph's edges stay
//! name candidates, never compiler resolution; `type` and `trait_default` use the receiver's
//! written type (a `receiver_type` occurrence, or a `T::f` path), which the Rust extractor
//! records and the Python one does not.
//!
//! Step 2.2: the form of the call admits only some candidates. A call with a receiver (`x.m()`)
//! never reaches a free function, except a Python `module.f()` whose receiver is bound to a module
//! of the project, which reaches only that module's functions; a receiver bound to an import from
//! outside the project reaches nothing in it. A call without one (`f()`) never reaches a method,
//! except, in a class body or a method, a method of that class. What the graph does not keep (a
//! file's imports and local bindings, the receiver's written type when it is not the project's)
//! is read from the edition's preserved bytes, through `CallSyntax::facts`.
//!
//! Precedence: chosen > import > scope > receiver > type > trait_default > trait > unique >
//! homonym, always over the admitted candidates. Step 4 (RD-121): a single candidate that the
//! scope, the module or the receiver's type confirms gets the label of what confirmed it; `unique`
//! is left for the one that only the written name gives, a dashed link. When the receiver's
//! written type, the class chain or the scope rules the candidates out, the call goes out of the
//! project (`RuledOut`, `OutOfChain`; RD-62, RD-123).
use crate::graph::v2::{CallSyntax, Edge, Graph};
use crate::graph::Evidence;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// Resolutions a consumer may take as the one declaration a call reaches. `calls_from` reports
/// them only with a single target. Since step 4 (RD-121) `unique` is a dashed link, by the name
/// alone; it stays here until step 7, as the walk still follows it (RD-129).
pub const SETTLED: [&str; 6] = ["unique", "import", "scope", "receiver", "type", "trait_default"];

/// Step 2.3a (DEC-39): kinds of declaration that a settled call builds instead of calling: a
/// Python class, a Rust tuple struct or variant. Its link is `instantiates`.
pub const INSTANTIATED: [&str; 3] = ["class", "struct", "variant"];

/// Written types that reach their contents' methods (auto-deref): a receiver of one of these is
/// not ruled out by its type (step 2.2, conservative).
const WRAPPERS: [&str; 3] = ["Box", "Rc", "Arc"];

/// What the rule reads from one file's preserved bytes besides the graph (step 2.2).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct CallFacts {
    /// Name scopes (module, class, function, lambda, comprehension): what each binds to an import
    /// and what it binds locally. Empty for a language without imports of modules.
    pub scopes: Vec<NameScope>,
    /// A method call receiver's written type, by the receiver's span: the type by its last
    /// segment, and whether it is written as a reference (`&T`, `&mut T`).
    pub receiver_types: BTreeMap<(usize, usize), (String, bool)>,
    /// Step 2.3a (Python): each class the file declares, by its qualified name, with what the rule
    /// needs to know of it.
    pub classes: BTreeMap<String, ClassFacts>,
    /// Step 2.3b (Python; DEC-40): the byte spans of the decorator expressions the file writes, at
    /// any depth. A call inside one runs when the `def` or `class` runs, not when the decorated
    /// declaration is called.
    pub decorators: Vec<(usize, usize)>,
    /// Step 2.3c (DEC-41): a receiver bound to a call's result (`x = f(..)`, `f(..).m()`,
    /// `self.x = f(..)`; `let x = T::f(..)`, `let x = f(..)`), by the receiver's span: the span of
    /// each call occurrence that binds it, as the extractor records the call.
    pub bound_calls: BTreeMap<(usize, usize), Vec<(usize, usize)>>,
    /// Step 2.3c: what each written return type names, by the span of its `declared_return`.
    pub returns: BTreeMap<(usize, usize), Returned>,
    /// Step 2.3c (Python): a receiver `a.x` whose base has a written type: the base's written type,
    /// where it is written, and the field's name. The field is read in the file of the base's class.
    pub field_receivers: BTreeMap<(usize, usize), (String, usize, String)>,
    /// Step 2.4b (Python): the spans of the receivers that are a `classmethod`'s first parameter.
    pub cls_receivers: BTreeSet<(usize, usize)>,
    /// Step 2.4b (Python): what each function or method is, by where its declaration ends.
    pub methods: BTreeMap<usize, MethodFacts>,
    /// Step 2.4a (Rust): the file's modules; the first is the file itself.
    pub modules: Vec<RustModule>,
    /// Step 2.4a (Rust): the blocks that declare items, with what their own `use` and `type` bind:
    /// seen only from inside the block.
    pub blocks: Vec<RustModule>,
    /// Step 2.4a (Rust): the names each function binds as a variable (parameters, `let`, closure
    /// parameters, patterns), by the function's declaration span. A call `f()` with `f` one of them
    /// calls a value, not an item.
    pub variables: BTreeMap<(usize, usize), BTreeSet<String>>,
    /// Step 4b (RD-76, Rust): each method call receiver written as a path from a name whose type is
    /// written (a parameter, an annotated `let`, `self`), by the receiver's span.
    pub rust_paths: BTreeMap<(usize, usize), RustPath>,
    /// Step 4b (Rust): the structs the file declares, by name, with the written type of each named
    /// field. None for a name the file declares more than once.
    pub rust_structs: BTreeMap<String, Option<RustStruct>>,
    /// Step 4b (Rust): the spans of the written returns that name a generic parameter of their
    /// function, impl or trait.
    pub generic_returns: BTreeSet<(usize, usize)>,
    /// Step 4b (Rust; D5, D10): the receivers written as an operator expression (`(a % b)`, `-x`), and the
    /// ones bound by an unannotated `let x = <such an expression>`, with the operator's trait (`Rem`,
    /// `Neg`), or `bool` for a comparison or `&&`/`||`, whose type is always `bool`.
    pub operator_receivers: BTreeMap<(usize, usize), String>,
    /// Step 5b (RD-148, D2; Rust): each macro invocation the file writes, in source order. Its tokens
    /// are read, never expanded. Not recorded: read from the preserved bytes, as the rest of these facts.
    pub macros: Vec<MacroCall>,
    /// Step 5b (D2; Rust): the names of the macros the file defines (`macro_rules! name`).
    pub macro_definitions: BTreeSet<String>,
    /// Step 5b (D3; Python): each call of `getattr`, `setattr`, `hasattr` or `delattr` written by name, by
    /// the span of that name (the span of its `call_observed`): the function and the fixed string of its
    /// second argument, when it is one.
    pub dynamic: BTreeMap<(usize, usize), (String, Option<String>)>,
    /// Step 5g (RD-252; Python): each name the module binds exactly once, by `name = Class(...)` written at its
    /// own level (not inside an `if`, a `try` or another block), with no other binding of the name in the
    /// module (an assignment, an import, a `def`, a `class`, a `for`, a `with`, a `del`, a `global` in a
    /// function) and no `from x import *` after it: the class as written (`C`, `m.C`) and where the
    /// statement starts. Whether the class is one of the project is the rule's question.
    pub singletons: BTreeMap<String, (String, usize)>,
    /// Step 5g (RD-253; Python): each write to an attribute of a dotted name, at any depth (`a.n = …`,
    /// `a.n += …`, `a.n: T = …`, `del a.n`, `setattr(a, "n", …)` and `delattr(a, "n")` with the text
    /// literal): the base as written (`a`, `a.b`), the attribute, and where the write starts. The rule
    /// reads, from the production files, the ones whose base is a module of the project.
    pub attribute_writes: Vec<(String, String, usize)>,
    /// Step 5h (RD-282, RD-288; Python): the `def`s with the `overload` decorator of `typing` or
    /// `typing_extensions`, by where each ends and its name: signatures for the type checker, none runs.
    pub overloads: BTreeSet<(usize, String)>,
    /// Step 5i (RD-304; Python): where each `from x import *` of the module's own level starts, outside
    /// `TYPE_CHECKING`: after it, a name may be another.
    pub stars: Vec<usize>,
    /// Step 5g (RD-257): the file was not read (not UTF-8, a syntax error, or a construction the reader
    /// refuses): it holds no declaration, whatever it says.
    pub unread: bool,
}

/// Step 5b (D2): a macro invocation as written: its name, its span (path to closing delimiter), its line, and
/// the names its tokens write as calls (`f(`, `x.m(`, `T::f(`), nested groups included.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MacroCall {
    pub name: String,
    pub start: usize,
    pub end: usize,
    /// The line the invocation starts on.
    pub line: usize,
    pub calls: Vec<String>,
}

/// Step 5b (D3): the functions that reach a name by a value, not by writing it.
pub const DYNAMIC_FUNCTIONS: [&str; 4] = ["getattr", "setattr", "hasattr", "delattr"];

/// Step 5d (RD-197): the names of Python's `builtins` namespace, as the documentation of Python 3.13.18
/// lists them: <https://docs.python.org/3.13/library/functions.html>, `constants.html` (with the names
/// the `site` module adds) and `exceptions.html` (with the aliases of `OSError`). A name no scope binds
/// goes out of the project only when it is one of them; any other stays a gap.
///
/// Step 5e (RD-199, RD-197): the inventory of the `builtins` module of Python 3.14.10 (`dir(builtins)`, with the
/// `site` module) has these same 153 names and 7 more, left out on purpose: the five attributes every module has
/// (`__doc__`, `__loader__`, `__name__`, `__package__`, `__spec__`), the hook of the `class` statement
/// (`__build_class__`) and a private exception (`_IncompleteInputError`). None is in the documentation the list
/// cites. A call to one of them that no scope binds stays a gap.
pub const PYTHON_BUILTINS: &[&str] = &[
    // functions.html
    "abs", "aiter", "all", "anext", "any", "ascii", "bin", "bool", "breakpoint", "bytearray", "bytes", "callable", "chr",
    "classmethod", "compile", "complex", "delattr", "dict", "dir", "divmod", "enumerate", "eval", "exec", "filter", "float",
    "format", "frozenset", "getattr", "globals", "hasattr", "hash", "help", "hex", "id", "input", "int", "isinstance",
    "issubclass", "iter", "len", "list", "locals", "map", "max", "memoryview", "min", "next", "object", "oct", "open", "ord",
    "pow", "print", "property", "range", "repr", "reversed", "round", "set", "setattr", "slice", "sorted", "staticmethod",
    "str", "sum", "super", "tuple", "type", "vars", "zip", "__import__",
    // constants.html, and the names the `site` module adds
    "False", "True", "None", "NotImplemented", "Ellipsis", "__debug__", "quit", "exit", "copyright", "credits", "license",
    // exceptions.html
    "BaseException", "Exception", "ArithmeticError", "BufferError", "LookupError", "AssertionError", "AttributeError",
    "EOFError", "FloatingPointError", "GeneratorExit", "ImportError", "ModuleNotFoundError", "IndexError", "KeyError",
    "KeyboardInterrupt", "MemoryError", "NameError", "NotImplementedError", "OSError", "OverflowError",
    "PythonFinalizationError", "RecursionError", "ReferenceError", "RuntimeError", "StopIteration", "StopAsyncIteration",
    "SyntaxError", "IndentationError", "TabError", "SystemError", "SystemExit", "TypeError", "UnboundLocalError",
    "UnicodeError", "UnicodeEncodeError", "UnicodeDecodeError", "UnicodeTranslateError", "ValueError", "ZeroDivisionError",
    "EnvironmentError", "IOError", "WindowsError", "BlockingIOError", "ChildProcessError", "ConnectionError",
    "BrokenPipeError", "ConnectionAbortedError", "ConnectionRefusedError", "ConnectionResetError", "FileExistsError",
    "FileNotFoundError", "InterruptedError", "IsADirectoryError", "NotADirectoryError", "PermissionError",
    "ProcessLookupError", "TimeoutError", "Warning", "UserWarning", "DeprecationWarning", "PendingDeprecationWarning",
    "SyntaxWarning", "RuntimeWarning", "FutureWarning", "ImportWarning", "UnicodeWarning", "BytesWarning", "ResourceWarning",
    "EncodingWarning", "BaseExceptionGroup", "ExceptionGroup",
];

/// Step 5d (RD-197): the names the Rust 2021 prelude brings, as the documentation of `std` 1.100.1 lists
/// them: <https://doc.rust-lang.org/std/prelude/index.html> (the v1 items and the three the 2021 prelude
/// adds). The macros are not here: a macro is not a call. A name no scope binds goes out of the project
/// only when it is one of them; any other (an item a macro of the project makes, say) stays a gap.
pub const RUST_PRELUDE: &[&str] = &[
    "Copy", "Send", "Sized", "Sync", "Unpin", "Fn", "FnMut", "FnOnce", "AsyncFn", "AsyncFnMut", "AsyncFnOnce", "Drop", "drop",
    "size_of", "size_of_val", "align_of", "align_of_val", "Box", "ToOwned", "Clone", "PartialEq", "PartialOrd", "Eq", "Ord",
    "AsRef", "AsMut", "Into", "From", "Default", "Iterator", "Extend", "IntoIterator", "DoubleEndedIterator",
    "ExactSizeIterator", "Option", "Some", "None", "Result", "Ok", "Err", "String", "ToString", "Vec",
    // added by the 2021 prelude
    "TryFrom", "TryInto", "FromIterator",
];

/// Step 4b (RD-76): a type name as written, with its generic arguments when each is a literal or a
/// one-segment name (`Matrix<4>` -> `4`), and where it is written: the scope there says what it names.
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
    /// A primitive, or a name a `use` brings from another crate.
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

/// Step 2.3c: what a written return type gives a receiver bound to the call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Returned {
    /// A named type: `T`, `m.T` (Python), `Self`; with whether it is written as a reference (Rust).
    Type { name: String, by_reference: bool },
    /// Nothing decided: a wrapper (`Option`, `Result`, `Box`, `Rc`, `Arc`, `Vec`), a union, a
    /// generic, a tuple, `impl Trait`, `None`.
    Undecided,
}

/// Step 2.3a: what a Python class declares that decides whether its type rules a candidate out.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ClassFacts {
    /// A base is written (other than `object`): a method may come from it (inheritance is 2.4).
    pub based: bool,
    /// It defines `__getattr__` or `__getattribute__`: any name may be answered.
    pub getattr: bool,
    /// One of its bases is `Protocol`: its methods are signatures, and the body that runs is the
    /// passed object's.
    pub protocol: bool,
    /// Step 2.3c: the written type of each field (annotation, or `self.x = T(..)` / `self.x = p`
    /// with `p: T` in `__init__`), as written, when every write agrees.
    pub fields: BTreeMap<String, String>,
    /// Step 2.4b (DEC-43): the bases as written, without `object` and without a subscript; None for an
    /// expression that is not a name.
    pub bases: Vec<Option<String>>,
    /// Step 2.4b: where the class statement starts: its bases are named there.
    pub at: Option<usize>,
    /// Step 2.4b: the file declares two classes of this qualified name.
    pub repeated: bool,
    /// Step 2.4b: a class decorator, a `metaclass` or another keyword: it may bring methods.
    pub dynamic: bool,
    /// Step 2.4b: the names the class body binds to anything but a method declared in it.
    pub names: BTreeSet<String>,
    /// Step 2.4b: the attributes its methods write through `self` or `cls`.
    pub stored: BTreeSet<String>,
    /// Step 5i: what the class does to its own names; shared, for these facts are copied at each question.
    pub writes: Arc<ClassWrites>,
}

/// Step 5i (RD-300, RD-304, RD-305): what a Python class does to its own names besides declaring them: in its
/// body, through `self` and `cls` in its methods, and by its header. Nothing under `TYPE_CHECKING`.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ClassWrites {
    /// The bindings of the body that read the name they bind (`m = f(m)`, `@m.setter`) or delete it, by where
    /// the binding is (`Binding::at`).
    pub body: BTreeMap<usize, Rebind>,
    /// `self.m = …` and `cls.m = …` in its methods, by the attribute.
    pub stores: BTreeMap<String, Vec<Rebind>>,
    /// `m: T`, with or without a value, by the name.
    pub annotated: BTreeMap<String, Vec<Field>>,
    /// The names written in `__slots__` (RD-322).
    pub slots: BTreeSet<String>,
    pub decorators: Vec<ClassDecorator>,
    /// `metaclass=…` (or `**…`) in the header.
    pub metaclass: bool,
}

/// Step 5i: one more binding of a class's name.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Rebind {
    pub at: usize,
    /// `del m`.
    pub deletes: bool,
    /// `cls.m = …`: the class changes, not only the object.
    pub through_class: bool,
    /// `m = f(m)`: `f` as written, and whether it is called before (`lru_cache(maxsize=None)(m)`).
    pub wraps: Option<(String, bool)>,
    /// The value reads the name (`m = f(m)`, `m = f(Base.m)`).
    pub mentions: bool,
    /// It reads it by another name (`_orig = m`, then `m = f(_orig)`; RD-322).
    pub aliased: bool,
    /// The target of a `for`, which may not run (RD-322).
    pub maybe: bool,
}

/// Step 5i (RD-305): an annotated name of a class body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub at: usize,
    /// The annotation's outer name (`ClassVar` of `ClassVar[T]`).
    pub annotation: Option<String>,
    /// Its value, when it is a call (`field(…)`).
    pub call: Option<FieldCall>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldCall {
    pub written: String,
    pub default: bool,
    pub factory: bool,
    pub init_false: bool,
    /// `**options`: any of them may be there.
    pub open: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassDecorator {
    pub written: Option<String>,
    pub at: usize,
    /// `init=False`.
    pub no_init: bool,
    /// `slots=True` (or `**…`).
    pub slots: bool,
}

/// Step 2.4b (Python): what a function or method is.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct MethodFacts {
    pub property: bool,
    pub is_static: bool,
    /// Step 5i (RD-311): `@classmethod`, and no other decorator.
    pub only_classmethod: bool,
    /// `@abstractmethod`.
    pub is_abstract: bool,
    /// A body that, without the docstring, only raises `NotImplementedError`, or is `pass` or `...`.
    pub is_empty: bool,
    /// Step 5i (RD-315): `async def`: a call gives a coroutine, not what the return says.
    pub is_async: bool,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct NameScope {
    pub start: usize,
    pub end: usize,
    /// A class body: its names are not seen from the functions inside it.
    pub class: bool,
    pub imports: BTreeMap<String, Import>,
    /// Names bound otherwise: parameters, assignments, `for`/`with`/`except` targets, nested
    /// definitions. They win over an import of the same name in the same scope.
    pub locals: BTreeSet<String>,
    /// Step 2.4a (DEC-42): every binding of each name in this scope, in the order of the text. The
    /// rule of a plain call (`f()`) and of a type alias reads these; `imports` and `locals` stay as
    /// the 2.2 left them, for the receiver's rule.
    pub bindings: BTreeMap<String, Vec<Binding>>,
    /// Step 2.4a: the scope has a `from x import *` (outside `TYPE_CHECKING`): a name it does not
    /// bind otherwise may come from there.
    pub star: bool,
    /// Step 2.4a: the parts of the span that run outside the scope (a `def`'s or `class`'s header, a
    /// lambda's defaults, a comprehension's first iterable): its names are not seen from them.
    pub outside: Vec<(usize, usize)>,
    /// Step 2.4a: the names the scope declares `global`: the module's, not an enclosing function's.
    pub globals: BTreeSet<String>,
}

impl NameScope {
    /// Step 2.4a: the names of the scope are seen from `at`, but for the class rule.
    fn around(&self, at: usize) -> bool {
        self.start <= at && at < self.end && !self.outside.iter().any(|&(start, end)| start <= at && at < end)
    }
}

/// Step 2.4a (DEC-42, Python): one binding of a name in a scope.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Binding {
    /// Where the binding statement starts.
    pub at: usize,
    /// Step 5h: the line of `at`.
    pub line: usize,
    /// For a `def` or a `class`: where its declaration ends (the graph's `end_byte`).
    pub end: usize,
    pub kind: Bound,
    /// Inside an `if`, `for`, `while`, `try` or `match` of its own scope, or made by another function
    /// (`global`, `nonlocal`): it may not run.
    pub conditional: bool,
    /// Inside `if TYPE_CHECKING:`: it exists for the type checker, not when the code runs.
    pub type_checking: bool,
    /// Step 5h (RD-294): `x: T` without a value: it binds nothing when the code runs.
    pub annotation_only: bool,
}

/// Step 2.4a: what a binding binds a name to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Bound {
    /// A `def` or a `class` of this file.
    Def,
    Import(Import),
    /// A parameter, an assignment, a `for`/`with`/`except` target: a variable.
    Local,
    /// `X = Name`, `X = m.Name` or `X: TypeAlias = Name`: another name for what `Name` names.
    Alias(String),
}

/// Step 2.4a (DEC-42, Rust): a module of a file (the file itself, or a `mod x { .. }`), by the span
/// of its declaration, with what its `use` items and type aliases bind.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct RustModule {
    pub start: usize,
    pub end: usize,
    /// `use a::b::c` binds `c` to `[a, b, c]`; `use a::b as d` binds `d` to `[a, b]`;
    /// `use a::b::{self}` binds `b` to `[a, b]`.
    pub uses: BTreeMap<String, Vec<String>>,
    /// `use a::b::*`: `[a, b]`.
    pub globs: Vec<Vec<String>>,
    /// `type X = a::Y<..>;`: `X` to `Y` (the last segment).
    pub aliases: BTreeMap<String, String>,
    /// In a block: the spans of the items it declares (a module's are in the graph).
    pub items: Vec<(usize, usize)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Import {
    /// `import a.b` (bound as `a`, and `a.b` as written) or `import a.b as c`: the dotted module.
    Module(String),
    /// `from p import n`: the package, with its leading dots, and the name.
    From(String, String),
}

/// Reads a file's facts by its path, from the edition the graph was built from.
#[derive(Clone)]
pub struct FileFacts(pub Arc<dyn Fn(&str) -> Option<CallFacts> + Send + Sync>);

impl std::fmt::Debug for FileFacts {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("FileFacts")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum How {
    /// The person picked it among the candidates.
    Chosen,
    /// The written name matches only this declaration, among those the call's form reaches, and
    /// nothing else confirms it (step 4, RD-121): a dashed link, `SINGLE_SAME_NAME_CANDIDATE`.
    Unique,
    /// `module.f()`: the receiver is bound to a module of the project, and only this function of
    /// that module has the name. Step 2.4a (DEC-42): also a plain call `f()` whose name the
    /// caller's scope binds by an import (`from p import f`, `use a::f`, `use a::*`).
    Import,
    /// Step 2.4a (DEC-42): a plain call `f()` whose name the caller's scope binds to a definition of
    /// its own file: the module's (Python), a module's or a block's (Rust).
    Scope,
    /// `self.m()` (the language's receiver, nothing else before the name) and only this
    /// candidate shares the caller's container.
    Receiver,
    /// A method of the receiver's written type.
    Type,
    /// The receiver's type has no such method; the default of a trait it implements.
    TraitDefault,
    /// No written type, and every candidate belongs to one trait: all its implementations.
    Trait,
}

impl How {
    pub fn as_str(self) -> &'static str {
        match self {
            How::Chosen => "chosen",
            How::Unique => "unique",
            How::Import => "import",
            How::Scope => "scope",
            How::Receiver => "receiver",
            How::Type => "type",
            How::TraitDefault => "trait_default",
            How::Trait => "trait",
        }
    }
    /// Where the resolution comes from (the contract's `basis`, RD-95): the written name alone
    /// (`name`), the language's receiver and the caller's container (`receiver`), the receiver's
    /// written type (`type`), the file's imports (`import`), or a definition the caller's scope binds
    /// the name to (`scope`, step 2.4a).
    pub fn basis(self) -> librarian_core::catalog::Basis {
        use librarian_core::catalog::Basis;
        match self {
            How::Type | How::TraitDefault => Basis::Type,
            How::Import => Basis::Import,
            How::Scope => Basis::Scope,
            How::Receiver => Basis::Receiver,
            How::Chosen | How::Unique | How::Trait => Basis::Name,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Resolution<'g> {
    /// Followed: one target, or several (`trait`, or a type that names several impls).
    Linked(How, Vec<&'g str>),
    /// Several candidate edges and nothing settles them.
    Homonym(Vec<&'g str>),
    /// More same-named declarations than the profile links, and no written type settles it.
    AboveLimit(usize),
    NoCandidate,
    /// Step 2.4b (DEC-43): an abstract method's overrides in the project: which one runs is the
    /// object's. Step 2.4c (DEC-44): also the static type's own body and its overrides. Never
    /// followed; the targets may have no candidate edge.
    Overrides(Vec<&'g str>),
    /// Step 2.4b (DEC-43): no class that may answer the receiver declares the name: no candidate, also
    /// above the limit. Step 4 (RD-62, RD-123): the call goes out of the project, by the type.
    OutOfChain,
    /// Step 4 (RD-62, RD-123): the rule rules every same-named candidate out and knows the call goes
    /// out of the project: by the receiver's written type (`type`), by an import from outside the
    /// project (`import`; the scope's binding or the receiver's), or because the scope binds the
    /// name to nothing of the project (`scope`: a builtin, the prelude).
    RuledOut(librarian_core::catalog::Basis),
}

/// Step 2.2: the form a call is written in, which says what it may reach.
enum Form<'g> {
    /// `m.f()`, with `m` a module of the project: its file.
    Module(String),
    /// `m.f()`, with `m` an import from outside the project.
    Outside,
    /// `x.m()`.
    Receiver,
    /// `f()`, with the class whose body (or method) writes it.
    Plain(Option<&'g str>),
    Other,
}

/// Step 2.4b: an element of a Python class's linearization.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Base<'g> {
    Class(&'g str),
    /// A base from outside the project, by its full name.
    Outside(String),
    /// A base the rule cannot name (an expression, a variable, bindings that disagree).
    Unknown,
}

/// Step 5i: the annotations that make no field on the object, by their full names.
const CLASS_VAR: [&str; 2] = ["typing.ClassVar", "typing_extensions.ClassVar"];
const INIT_VAR: [&str; 1] = ["dataclasses.InitVar"];

/// Step 5i (RD-300): what a name of a class is when its body ends.
#[derive(Debug, Default)]
struct Ends<'g> {
    /// The methods of the class it may be.
    methods: Vec<&'g str>,
    /// It may be something that is not a method of the class.
    other: bool,
    /// It is not bound, or only under a condition: the next class may answer.
    gone: bool,
    /// A `del` under a condition.
    may_be_gone: bool,
    /// `m = property(m)`.
    property: bool,
}

impl Ends<'_> {
    fn passes(&self) -> bool {
        self.gone || self.may_be_gone
    }
}

/// Step 5i (RD-300): whether a name is still the method a full link says; with the methods that may run.
enum Kept<'g> {
    Yes,
    May(Vec<&'g str>),
    Never(Vec<&'g str>),
}

/// Step 2.4b: what the search of a name along a linearization finds.
enum Search<'g> {
    /// The methods of that name the first project class that has it declares.
    Found(Vec<&'g str>, &'g str),
    /// A base from outside the project comes first.
    Outside,
    /// An unnamed base, `__getattr__`, `Protocol`, or a name bound to something that is not a method.
    Undecided,
    /// Every class is the project's, and none declares it.
    Nobody,
    /// Step 5h (RD-283, RD-284): the first class that has the name declares it only by what does not run:
    /// `@overload` signatures without a body, or a declaration under `TYPE_CHECKING` whose name the class body
    /// binds to something else when it runs; or, past a declaration under `TYPE_CHECKING`, the search does not
    /// decide or finds nobody. No ancestor's method answers.
    LeftOut(Vec<&'g str>),
}

/// Step 5h (RD-233, items 1 and 3): why a declaration never runs and is no candidate of a call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeftOut {
    /// Written under `if TYPE_CHECKING:`, itself or what contains it: for the type checker only.
    TypeChecking,
    /// An `@overload` signature of `typing`.
    Overload,
}

/// Step 2.4b: the static class of a Python receiver.
struct PyReceiver<'g> {
    class: &'g str,
    /// `super()`: the search starts after the class.
    parent: bool,
    /// A constructor: the object is exactly of the class.
    exact: bool,
    /// Step 2.4d-0 (DEC-45): the receiver names the class itself (`C.m(..)`), not an object of it.
    named: bool,
}

/// Step 2.4b (DEC-43): what the receiver's static class says of the call.
enum Chain<'g> {
    /// The methods that answer.
    Methods(Vec<&'g str>),
    /// The bodies that may run: the overrides in the subclasses, and the method found, unless abstract.
    Overrides(Vec<&'g str>),
    /// The candidates that may answer, by the chain (the rest is never the target).
    Only(BTreeSet<&'g str>),
    /// None may.
    Nobody,
    /// Step 5h: only declarations that do not run have the name (`Search::LeftOut`): a gap, no candidate.
    LeftOut(Vec<&'g str>),
    /// It says nothing.
    Unknown,
}

/// Step 2.4b: the linearization of every class of the project and the subclasses of each.
#[derive(Default)]
struct Hierarchy<'g> {
    mro: BTreeMap<&'g str, Option<Vec<Base<'g>>>>,
    subclasses: BTreeMap<&'g str, Vec<&'g str>>,
}

/// What a receiver bound by an import is, for the rule.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Module {
    /// A module file of the project, and the receiver is exactly the bound name.
    File(String),
    /// From outside the project: nothing in it is reached.
    External,
}

pub struct Resolver<'g> {
    graph: &'g Graph,
    receivers: BTreeMap<String, Option<&'static str>>,
    candidates: BTreeMap<&'g str, Vec<&'g Edge>>,
    parent: BTreeMap<&'g str, &'g str>,
    methods_by_name: BTreeMap<&'g str, Vec<&'g str>>,
    /// Step 2.3a: Python classes by their written name (the label's last segment).
    classes_by_name: BTreeMap<&'g str, Vec<&'g str>>,
    /// receiver_type occurrences by where they start: (end, occurrence).
    receiver_types: BTreeMap<(&'g str, usize), Vec<(usize, &'g str)>>,
    call_evidence: BTreeMap<&'g str, &'g Evidence>,
    /// (type, trait) of every `impl Trait for Type`.
    impl_traits: Vec<(String, String)>,
    /// The file that declares each symbol.
    declared_in: BTreeMap<&'g str, &'g str>,
    /// Every source path of the graph.
    paths: BTreeSet<&'g str>,
    /// Step 5e (RD-201, R1): the first folder of every source path (`polar`, `tests`).
    top_folders: BTreeSet<&'g str>,
    /// Step 5e (RD-201, R2): the roots of the project's packages the person declared (`polar_currency`).
    package_roots: BTreeSet<String>,
    facts: Option<crate::resolve::FileFacts>,
    cache: RefCell<BTreeMap<String, Option<Arc<CallFacts>>>>,
    /// Step 2.3c: each call occurrence by where it is written (path, start, end), with the symbol
    /// that observes it.
    call_at: BTreeMap<(&'g str, usize, usize), (&'g str, &'g str)>,
    /// Step 2.3c: where each declaration starts in its file.
    declared_at: BTreeMap<&'g str, usize>,
    /// Step 2.3c: the `declared_return` occurrence of each function or method.
    returns_of: BTreeMap<&'g str, &'g str>,
    /// Step 2.3c (Rust): the names of the project's types (struct, enum, union, trait, type alias).
    type_names: BTreeSet<String>,
    /// Step 2.3c: set while the call that binds a receiver is resolved. That resolution never
    /// reads a return, so a type comes from one level only, and no loop can start.
    inner: Cell<bool>,
    /// Step 2.3c: what the return rule gave each method call (None: it does not apply).
    by_return_cache: RefCell<BTreeMap<String, Option<ByReturn<'g>>>>,
    /// Step 2.4b: the linearizations read so far, and the whole project's, once needed.
    mro_cache: RefCell<BTreeMap<&'g str, Option<Vec<Base<'g>>>>>,
    hierarchy: std::cell::OnceCell<Hierarchy<'g>>,
    /// Step 5g (RD-253): the module names a production file of the project writes from outside its module
    /// (`mod.name = …`), as (the module's file, the name), with the name each re-export of it comes from.
    rebound: std::cell::OnceCell<BTreeSet<(String, String)>>,
    /// Step 5h: the declarations asked so far whether they are left out, and why.
    left_out_cache: RefCell<BTreeMap<&'g str, Option<LeftOut>>>,
    /// Step 2.4a: each declaration's span in its file.
    declared_span: BTreeMap<&'g str, (usize, usize)>,
    /// Step 2.4a (Rust): the declaration with a span of a file.
    declared_by_span: BTreeMap<(&'g str, (usize, usize)), &'g str>,
    /// Step 2.4a (Python): a function, method or class by its file and where its declaration ends.
    declared_end: BTreeMap<(&'g str, usize), Vec<&'g str>>,
    /// Step 2.4a (Rust): the items a plain name may name, by file, container (a `mod {}`, a
    /// function for an item of its block, none for the file's top level) and name.
    rust_items: BTreeMap<(&'g str, Option<&'g str>, String), Vec<&'g str>>,
}

/// Step 2.4a (DEC-42): what the caller's scope says a plain call's name is.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Scoped<'g> {
    /// A declaration of the project: by a definition of the caller's file (`Scope`) or by an
    /// import (`Import`).
    Target(&'g str, How),
    /// A variable of the caller's own scope: not a declaration of the project, and nothing says
    /// what it holds. The call has no candidate.
    Nothing,
    /// Step 4 (RD-123): something outside the project: an import from outside it (`import`), a
    /// builtin or the prelude (`scope`). The call has no candidate; with a same-named one, it goes
    /// out of the project.
    Outside(librarian_core::catalog::Basis),
    /// Step 5h: only declarations that never run: `@overload` signatures (RD-284), or, through an import, what
    /// its module declares under `TYPE_CHECKING` (RD-296). The call has no candidate.
    LeftOut(Vec<&'g str>),
    /// The scope does not tell (a star import, a glob from outside the crate, conditional bindings
    /// that disagree, `TYPE_CHECKING`, a module called): the rule decides as before.
    Undecided,
}

/// Step 2.4a (Rust): where a `use` path's module is.
enum RustPlace<'g> {
    /// A module of the project: its file, its `mod {}` (none for the file's top) and its path.
    Project(&'g str, Option<&'g str>, Vec<String>),
    /// Another crate (`std`, a dependency).
    Outside,
    /// A path of the crate that names no module the rule finds.
    Unknown,
}

/// Step 2.3c (DEC-41): the type a receiver bound to a call takes from the written return of the
/// call's targets.
#[derive(Debug, Clone, PartialEq, Eq)]
enum ByReturn<'g> {
    /// Python: a class of the project.
    Class(&'g str),
    /// Rust: a type of the project, by name.
    Named(String),
    /// Rust: a type from outside the project, and whether it is written as a reference.
    Outside(String, bool),
    /// No type, and nothing ruled out: a wrapper, no annotation, a name that is not a class, or
    /// targets that disagree.
    Undecided,
}

impl<'g> Resolver<'g> {
    pub fn new(graph: &'g Graph, syntax: &CallSyntax) -> Self {
        let mut r = Resolver {
            graph,
            receivers: syntax.languages.iter().map(|(l, (_, receiver))| (l.clone(), *receiver)).collect(),
            candidates: BTreeMap::new(),
            parent: BTreeMap::new(),
            methods_by_name: BTreeMap::new(),
            classes_by_name: BTreeMap::new(),
            receiver_types: BTreeMap::new(),
            call_evidence: BTreeMap::new(),
            impl_traits: vec![],
            declared_in: BTreeMap::new(),
            paths: BTreeSet::new(),
            top_folders: BTreeSet::new(),
            package_roots: syntax.package_roots.iter().cloned().collect(),
            facts: syntax.facts.clone(),
            cache: RefCell::new(BTreeMap::new()),
            call_at: BTreeMap::new(),
            declared_at: BTreeMap::new(),
            returns_of: BTreeMap::new(),
            type_names: BTreeSet::new(),
            inner: Cell::new(false),
            by_return_cache: RefCell::new(BTreeMap::new()),
            mro_cache: RefCell::new(BTreeMap::new()),
            hierarchy: std::cell::OnceCell::new(),
            rebound: std::cell::OnceCell::new(),
            left_out_cache: RefCell::new(BTreeMap::new()),
            declared_span: BTreeMap::new(),
            declared_by_span: BTreeMap::new(),
            declared_end: BTreeMap::new(),
            rust_items: BTreeMap::new(),
        };
        for e in &graph.edges {
            match e.kind.as_str() {
                "name_candidate" => r.candidates.entry(&e.from).or_default().push(e),
                "contains" => {
                    r.parent.insert(&e.to, &e.from);
                }
                "declares" => {
                    r.declared_in.insert(&e.to, &e.evidence.path);
                    r.declared_at.insert(&e.to, e.evidence.start_byte);
                    let span = (e.evidence.start_byte, e.evidence.end_byte);
                    r.declared_span.insert(&e.to, span);
                    r.declared_by_span.insert((e.evidence.path.as_str(), span), &e.to);
                    if matches!(graph.nodes.get(&e.to).map(|n| n.kind.as_str()), Some("function" | "method" | "class")) {
                        r.declared_end.entry((e.evidence.path.as_str(), e.evidence.end_byte)).or_default().push(&e.to);
                    }
                }
                "observes" => {
                    r.call_evidence.insert(&e.to, &e.evidence);
                    match graph.nodes.get(&e.to).map(|n| n.kind.as_str()) {
                        Some("receiver_type") => {
                            r.receiver_types.entry((e.evidence.path.as_str(), e.evidence.start_byte)).or_default().push((e.evidence.end_byte, &e.to));
                        }
                        Some("call_observed" | "method_call_observed") => {
                            r.call_at.insert((e.evidence.path.as_str(), e.evidence.start_byte, e.evidence.end_byte), (&e.to, &e.from));
                        }
                        // The signature's, the first in the text: a closure's return type (Rust)
                        // is observed by the same function.
                        Some("declared_return") => {
                            let first = r.returns_of.get(e.from.as_str()).and_then(|o| r.call_evidence.get(o)).is_some_and(|ev| ev.start_byte < e.evidence.start_byte);
                            if !first {
                                r.returns_of.insert(&e.from, &e.to);
                            }
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        for (id, node) in &graph.nodes {
            if node.category == "source" {
                r.paths.insert(&node.label);
                if let Some((top, _)) = node.label.split_once('/') {
                    r.top_folders.insert(top);
                }
            }
            if node.category != "symbol" {
                continue;
            }
            if matches!(node.kind.as_str(), "method" | "trait_method") {
                // The written name is the label's last segment: after `::` (`impl S::go`) or `.`
                // (`S.go`); neither separator is part of a name (step 2.3a-0; until then, `::` only).
                r.methods_by_name.entry(node.label.rsplit([':', '.']).next().unwrap_or_default()).or_default().push(id);
            }
            if node.kind == "class" {
                r.classes_by_name.entry(node.label.rsplit('.').next().unwrap_or_default()).or_default().push(id);
            }
            if matches!(node.kind.as_str(), "struct" | "enum" | "union" | "trait" | "type") {
                r.type_names.insert(last_segment(&node.label));
            }
            if node.kind == "impl" {
                if let (Some(ty), Some(tr)) = impl_parts(&node.label) {
                    r.impl_traits.push((ty, tr));
                }
            }
        }
        // Step 2.4a: the Rust items by file, container and name. An item of an `impl` or a trait is
        // not named by a plain path.
        for (id, node) in &graph.nodes {
            if node.category != "symbol" || node.language != "rust" {
                continue;
            }
            if !matches!(node.kind.as_str(), "function" | "struct" | "enum" | "union" | "trait" | "type" | "const" | "static" | "module") {
                continue;
            }
            let container = r.parent.get(id.as_str()).copied();
            if container.is_some_and(|c| !matches!(graph.nodes[c].kind.as_str(), "module" | "function" | "method")) {
                continue;
            }
            let Some(path) = r.declared_in.get(id.as_str()).copied() else { continue };
            r.rust_items.entry((path, container, last_segment(&node.label))).or_default().push(id);
        }
        r
    }

    /// The candidate edges the graph drew for a call occurrence.
    pub fn candidates(&self, occurrence: &str) -> &[&'g Edge] {
        self.candidates.get(occurrence).map_or(&[], Vec::as_slice)
    }

    /// Step 5h (RD-282): the candidate edges to the declarations that may run, the ones the rule reads. The
    /// graph keeps the others.
    fn running(&self, occurrence: &str) -> Vec<&'g Edge> {
        self.candidates(occurrence).iter().copied().filter(|e| self.left_out(&e.to).is_none()).collect()
    }

    /// Step 5h (RD-283, RD-284, RD-288): whether a Python declaration never runs, and why, by its file's facts.
    pub fn left_out(&self, id: &str) -> Option<LeftOut> {
        let (id, node) = self.graph.nodes.get_key_value(id)?;
        if node.language != "python" || !matches!(node.kind.as_str(), "function" | "method" | "class") {
            return None;
        }
        if let Some(hit) = self.left_out_cache.borrow().get(id.as_str()) {
            return *hit;
        }
        let why = self.declared_in.get(id.as_str()).zip(self.declared_span.get(id.as_str())).and_then(|(path, (_, end))| {
            let facts = self.file_facts(path)?;
            let name = node.label.rsplit('.').next().unwrap_or_default();
            if Self::bindings_of(&facts, *end, name).is_some_and(|(_, b)| b.type_checking) {
                Some(LeftOut::TypeChecking)
            } else {
                facts.overloads.contains(&(*end, name.to_owned())).then_some(LeftOut::Overload)
            }
        });
        self.left_out_cache.borrow_mut().insert(id, why);
        why
    }

    /// Step 5h: the binding a `def` or a `class` makes, by where it ends, with every binding of its name in
    /// the same scope.
    fn bindings_of<'f>(facts: &'f CallFacts, end: usize, name: &str) -> Option<(&'f [Binding], &'f Binding)> {
        facts.scopes.iter().filter_map(|s| s.bindings.get(name)).find_map(|all| all.iter().find(|b| b.end == end && b.kind == Bound::Def).map(|b| (all.as_slice(), b)))
    }

    /// Step 5h (RD-283): where the name of a declaration under `TYPE_CHECKING` is bound when the code runs, in
    /// the same scope (`C = …` in the `else`), as (path, line): a value the rule does not read.
    pub fn runtime_bindings(&self, id: &str) -> Vec<(&'g str, usize)> {
        let (Some(path), Some((_, end))) = (self.declared_in.get(id).copied(), self.declared_span.get(id)) else { return vec![] };
        let Some(facts) = self.file_facts(path) else { return vec![] };
        let name = self.label(id).rsplit('.').next().unwrap_or_default();
        Self::bindings_of(&facts, *end, name).into_iter().flat_map(|(all, _)| all).filter(|b| !b.type_checking).map(|b| (path, b.line)).collect()
    }

    /// Step 5h (RD-283, RD-284): for a call the rule gives no candidate (`NoCandidate`), the declarations that
    /// left because they never run, for the detail of its gap: what the scope or the receiver's chain stopped
    /// at, or the candidates by name the call's form reaches. Empty when the gap has another cause.
    pub fn left_out_of(&self, caller: &str, occurrence: &str) -> Vec<&'g str> {
        let form = self.form(caller, occurrence);
        if let Chain::LeftOut(found) = self.chain(caller, occurrence, matches!(form, Form::Module(_))) {
            return found;
        }
        match self.scoped(caller, occurrence) {
            Scoped::LeftOut(found) => found,
            Scoped::Undecided => self.candidates(occurrence).iter().map(|e| e.to.as_str()).filter(|t| self.left_out(t).is_some() && self.form_reaches(&form, t)).collect(),
            _ => vec![],
        }
    }

    /// The candidate edges the call's form reaches (step 2.2) and, since the step 2.4b, the receiver's
    /// chain of bases allows: the ones the rule decides among.
    pub fn admitted(&self, caller: &str, occurrence: &str) -> Vec<&'g Edge> {
        let (edges, module, _) = self.admit(caller, occurrence);
        self.in_chain(edges, &self.chain(caller, occurrence, module))
    }

    /// Step 2.4b (DEC-43): the candidates a chain leaves. One that is not a method is not its matter.
    fn in_chain(&self, edges: Vec<&'g Edge>, chain: &Chain<'g>) -> Vec<&'g Edge> {
        match chain {
            Chain::Only(left) => edges.into_iter().filter(|e| self.kind(&e.to) != "method" || left.contains(e.to.as_str())).collect(),
            Chain::Nobody | Chain::LeftOut(_) => edges.into_iter().filter(|e| self.kind(&e.to) != "method").collect(),
            _ => edges,
        }
    }

    fn label(&self, id: &str) -> &'g str {
        &self.graph.nodes[id].label
    }

    fn kind(&self, id: &str) -> &'g str {
        &self.graph.nodes[id].kind
    }

    fn container(&self, id: &str) -> Option<&'g str> {
        self.parent.get(id).copied()
    }

    pub(crate) fn file_facts(&self, path: &str) -> Option<Arc<CallFacts>> {
        let read = self.facts.as_ref()?;
        self.cache.borrow_mut().entry(path.to_owned()).or_insert_with(|| (read.0)(path).map(Arc::new)).clone()
    }

    /// Step 2.3b (DEC-40): the call is written inside a decorator (Python), read from the file's
    /// text. It runs when the `def` or `class` runs, so its link is `decorates` and is not followed.
    pub fn decorates(&self, occurrence: &str) -> bool {
        let Some(evidence) = self.call_evidence.get(occurrence) else { return false };
        let Some(facts) = self.file_facts(&evidence.path) else { return false };
        facts.decorators.iter().any(|&(start, end)| start <= evidence.start_byte && evidence.end_byte <= end)
    }

    /// The type and the trait an impl or a trait names, for a method in it.
    fn owner_of(&self, method: &str) -> Option<(Option<String>, Option<String>)> {
        let owner = self.container(method)?;
        match self.kind(owner) {
            "impl" => Some(impl_parts(self.label(owner))),
            "trait" => Some((None, Some(last_segment(self.label(owner))))),
            _ => None,
        }
    }

    /// The receiver_type occurrence of a method call's whole written receiver, if recorded: the
    /// one that ends where the call's written receiver ends (`self` and `self.transform` both
    /// start where `self.transform.inverse()` does).
    fn receiver_type_node(&self, occurrence: &str) -> Option<(&'g str, (usize, usize))> {
        let evidence = self.call_evidence.get(occurrence)?;
        let end = evidence.start_byte + written_receiver(self.label(occurrence))?.len();
        let found = self.receiver_types.get(&(evidence.path.as_str(), evidence.start_byte))?;
        found.iter().find(|(e, _)| *e == end).map(|(_, id)| (*id, (evidence.start_byte, end)))
    }

    /// The written type of a call's receiver: `T::f` and `Self::f` by their path, `x.f()` by the
    /// receiver_type the extractor recorded, when it names a declaration of the project.
    pub fn receiver_types(&self, caller: &str, occurrence: &str) -> Vec<String> {
        let text = self.label(occurrence);
        if self.kind(occurrence) == "call_observed" {
            let Some((receiver, _)) = call_parts(text) else { return vec![] };
            if receiver == "Self" {
                return self.container(caller).filter(|c| self.kind(c) == "impl").and_then(|c| impl_parts(self.label(c)).0).into_iter().collect();
            }
            if !receiver.starts_with(|c: char| c.is_uppercase()) {
                return vec![];
            }
            // Step 2.4a (N8): `use a::Cliente as C;` or `type C = Cliente;`: `C::new` is `Cliente`'s
            // (a `type` alias is itself a declaration of the project, so it is asked first).
            if self.graph.nodes[caller].language == "rust" {
                if let Some(named) = self.call_evidence.get(occurrence).and_then(|e| self.rust_alias(&e.path, e.start_byte, &receiver)) {
                    return vec![named];
                }
                // Step 5d (RD-191, RD-195): a name the scope says is from outside, with the name of a type of
                // the project, is not that type. A name from outside no type of the project has (`Vec::new`)
                // stays: it names nothing of the project, and rules out a method of the project's types.
                if self.type_names.contains(&receiver) {
                    if let Some(e) = self.call_evidence.get(occurrence) {
                        if matches!(self.rust_type_at(&e.path, e.start_byte, &receiver), TypeAt::Outside(_)) {
                            return vec![];
                        }
                    }
                }
            }
            return vec![receiver];
        }
        // Step 2.3c (DEC-41): the written return of the call that binds the receiver, when it
        // applies, replaces the type the path names (`let x = T::f(..)`).
        if self.graph.nodes[caller].language != "python" {
            if let Some(found) = self.by_return(caller, occurrence) {
                return match found {
                    ByReturn::Named(name) => vec![name],
                    _ => vec![],
                };
            }
        }
        let Some((written, span)) = self.receiver_type_node(occurrence) else { return self.path_types(occurrence) };
        let mut names: BTreeSet<String> = self.running(written).iter().map(|t| last_segment(self.label(&t.to))).collect();
        // Step 5d (RD-191): the declarations the graph matched by the written name count only as the scope
        // lets them.
        if !names.is_empty() && !self.written_by_scope(caller, occurrence, span) {
            names.clear();
        }
        // Step 2.4a (N8, Rust): a written type no declaration has may be an alias of one.
        if names.is_empty() && self.graph.nodes[caller].language == "rust" {
            if let Some(path) = self.call_evidence.get(occurrence).map(|e| e.path.as_str()) {
                if let Some((text, _)) = self.file_facts(path).and_then(|f| f.receiver_types.get(&span).cloned()) {
                    if let Some(named) = self.rust_alias(path, span.0, &text) {
                        return vec![named];
                    }
                }
            }
            return self.path_types(occurrence);
        }
        names.into_iter().collect()
    }

    /// Step 5d (RD-191): whether the scope lets a receiver's written type name the declarations the graph
    /// matched by that name (two types may share a name, one from outside and one of the project). Rust:
    /// unless the scope says the name is from outside; what it does not decide (a type written by its whole
    /// path, `crate::a::T`, which the scope does not read) keeps the name. Python: only when the scope binds
    /// the name to the class (`written_class`): an alias (`Data = dict[..]`), a variable (`Project =
    /// apps.get_model(..)`) or an import from outside (`apprise.Apprise()`) is not the class of that name.
    fn written_by_scope(&self, caller: &str, occurrence: &str, span: (usize, usize)) -> bool {
        match self.graph.nodes[caller].language.as_str() {
            "python" => self.written_class(caller, occurrence).is_some(),
            "rust" => {
                let Some(path) = self.call_evidence.get(occurrence).map(|e| e.path.as_str()) else { return true };
                let Some((text, _)) = self.file_facts(path).and_then(|f| f.receiver_types.get(&span).cloned()) else { return true };
                let name = text.split('<').next().unwrap_or_default().trim();
                !matches!(self.rust_type_at(path, span.0, name), TypeAt::Outside(_))
            }
            _ => true,
        }
    }

    /// Step 4b (RD-76): the receiver's type by its written path (Rust), as `receiver_types` gives it: a
    /// type of the project by its name (P2, P3, P6), or a type from outside it that a trait of the project
    /// is implemented for (P1). Empty when the path gives none. The rule matches impls by the type's name:
    /// a type from outside with the name of a type of the project gives none (D8).
    ///
    /// The limit of P1 (RD-144, RD-192), kept on purpose: in Rust a method of the type itself wins over a
    /// trait's method of the same name (`f64::floor` over `impl Arredonda for f64`), and the rule does not
    /// know the methods of the std's types: it links the trait's. No such case in the measured projects
    /// (only `impl Equivalence<f64> for f64`, whose methods `f64` does not have); the step 4b test
    /// `limit_p1_a_method_of_the_type_itself_is_not_known` fixes it. To reconsider with a second Rust project.
    fn path_types(&self, occurrence: &str) -> Vec<String> {
        match self.path_type(occurrence) {
            Some(PathType::Project(id, _)) => vec![last_segment(self.label(id))],
            Some(PathType::Outside(name)) if !self.type_names.contains(&name) && self.impl_traits.iter().any(|(t, _)| *t == name) => vec![name],
            _ => vec![],
        }
    }

    /// Step 4b (RD-76, D8): what a type name written at `at` in `path` names, by the scope there, as the
    /// step 2.4a reads a plain call's name: an item of the block or of the module, or what a `use` binds it
    /// to (a type of the project, or something of another crate); a primitive is from outside. Never by
    /// the name alone: what the scope does not decide is `Unknown`.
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

    /// Step 4b: what a `use` binding says of a type name.
    fn type_scoped(&self, found: Scoped<'g>, name: &str) -> TypeAt<'g> {
        match found {
            Scoped::Target(id, _) if self.is_type(id) => TypeAt::Project(id),
            Scoped::Outside(_) => TypeAt::Outside(name.to_owned()),
            _ => TypeAt::Unknown,
        }
    }

    /// Step 4b (RD-76): the type a Rust receiver's path ends in, read only from written types, each name
    /// by its scope (D8): the root's (a parameter, an annotated `let`, `self`), a struct field's (P2, in the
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
    /// is `ty`.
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

    /// Step 4b (P5, P6; D8): a Rust method's written return, by the scope of its file (`Self` is its impl's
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

    /// Step 4b (D10): whether the project implements an operator's trait (`Rem`) for some type: an impl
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
    /// project or leaves without a candidate. Then a dashed link says `RECEIVER_TYPE_NOT_WRITTEN`.
    pub fn receiver_type_not_written(&self, caller: &str, occurrence: &str) -> bool {
        if self.kind(occurrence) != "method_call_observed" || self.python_receiver(caller, occurrence).is_some() || !self.receiver_types(caller, occurrence).is_empty() {
            return false;
        }
        let Some(evidence) = self.call_evidence.get(occurrence) else { return false };
        let Some(receiver) = written_receiver(self.label(occurrence)) else { return false };
        let span = (evidence.start_byte, evidence.start_byte + receiver.len());
        let Some(facts) = self.file_facts(&evidence.path) else { return false };
        if let Some(operator) = facts.operator_receivers.get(&span) {
            return operator == "bool" || !self.implements_operator(operator);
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

    /// Whether a method fits the receiver's written type: a method of the type's impl, the method
    /// of a trait the type implements, or of the trait the type is.
    ///
    /// In Python it does not check the target's class: `owner_of` knows only `impl` and `trait`, so a
    /// Python method fits any type. With the chain of bases known, `left_by_chain` is what restricts the
    /// target (`Chain::Only`: a subclass's method, narrowed by `isinstance`). With the chain unknown (a
    /// base out of the analysed folders, or a base from outside), `resolve` asks for the target's class
    /// among the receiver's types or their known ancestors (step 5e, `known_ancestor`).
    fn fits(&self, method: &str, types: &[String]) -> bool {
        let Some((ty, tr)) = self.owner_of(method) else { return true };
        if ty.is_some_and(|t| types.contains(&t)) {
            return true;
        }
        tr.is_some_and(|tr| types.contains(&tr) || self.impl_traits.iter().any(|(t, i)| types.contains(t) && *i == tr))
    }

    /// Step 5e: whether `class` is a known ancestor of one of the receiver's types: a class of the project the
    /// linearization reaches before any base from outside, in a linearization with no unknown base. An unknown
    /// base (a module of the project out of the analysed folders, R1 or R2, or a base the rule cannot name) may
    /// inherit from the same ancestor and override the method, and in Python's order it comes before it:
    /// `C(A, U)` with `A(Y)` reaches `Y.m` through `U` first if `U` is a `Y`. A base from outside after the
    /// target cannot change it (`BenefitServiceProtocol(Protocol)`, `polar/benefit/strategies/base/service.py:74`).
    fn known_ancestor(&self, types: &[String], class: &str) -> bool {
        types.iter().any(|t| {
            self.classes_named(t).iter().any(|k| {
                self.mro(k).is_some_and(|mro| {
                    !mro.iter().any(|b| matches!(b, Base::Unknown))
                        && mro.iter().take_while(|b| matches!(b, Base::Class(_))).any(|b| matches!(b, Base::Class(c) if *c == class))
                })
            })
        })
    }

    /// Step 5h (RD-294): whether, on the way from the receiver's class to the class of `target`, a method of an
    /// ancestor, a class binds the name to something else when the code runs. `Some(true)`: a class body always
    /// does, so `target` never runs. `Some(false)`: it may (under a condition, `self.m = …` in a method, or
    /// `m = X` with an `X` the rule does not read, as `m = Base.m`). None: nothing does, or the receiver's class
    /// is not known. What the target's own class or one above it binds is not read.
    fn replaced(&self, caller: &str, occurrence: &str, types: &[String], target: &str) -> Option<bool> {
        let at = self.container(target)?;
        let (_, name) = call_parts(self.label(occurrence))?;
        let (starts, after) = match self.python_receiver(caller, occurrence) {
            Some(r) => (vec![r.class], r.parent),
            None => (types.iter().flat_map(|t| self.classes_named(t)).collect(), false),
        };
        let mut may = false;
        for start in starts {
            let Some(mro) = self.mro(start).filter(|m| m.contains(&Base::Class(at))) else { continue };
            let on_the_way = mro.iter().skip(usize::from(after)).map_while(|b| match b {
                Base::Class(c) if *c != at => Some(Some(*c)),
                Base::Class(_) => None,
                _ => Some(None),
            });
            for class in on_the_way.flatten() {
                let Some(path) = self.declared_in.get(class) else { continue };
                let Some(facts) = self.file_facts(path) else { continue };
                let body = self.class_body(&facts, class).and_then(|s| s.bindings.get(&name));
                let live: Vec<&Binding> = body.into_iter().flatten().filter(|b| !b.type_checking && !b.annotation_only).collect();
                // Step 5i (RD-307): nor `m = cache(Base.m)`, or a dataclass field that leaves no attribute in the class.
                let read = |b: &&Binding| !self.may_leave(caller, occurrence, class, &name, b.at) && !matches!(self.python_bound(path, &name, b, true, 0), Scoped::Undecided);
                if live.iter().any(|b| !b.conditional) && live.iter().all(read) {
                    return Some(true);
                }
                may |= !live.is_empty() || self.class_facts(class).stored.contains(&name);
            }
        }
        may.then_some(false)
    }

    /// Step 2.2: whether the receiver's written type rules out the call's one candidate. A type of
    /// the project rules out a method that does not fit it. A type from outside the project rules
    /// out only an inherent method of a type of the project, and not when the receiver is written
    /// as a reference or a `Box`, `Rc` or `Arc`, nor when the project implements a trait for it.
    fn type_rules_out(&self, caller: &str, occurrence: &str, target: &str) -> bool {
        if !matches!(self.kind(target), "method" | "trait_method") {
            return false;
        }
        // Step 2.3a: a Python class rules out a method of another class only when nothing can
        // bring the method to it (no base, no `__getattr__`, not a `Protocol`).
        if let Some(class) = self.python_class(caller, occurrence) {
            // Step 2.4b: with a base too, by the chain (`chain`); this is the class without one.
            return self.container(target) != Some(class) && self.baseless(class) && !self.subclass_reaches(class, target);
        }
        let types = self.receiver_types(caller, occurrence);
        if !types.is_empty() {
            return !self.fits(target, &types);
        }
        // Step 2.3c: a return from outside the project follows the rule of a written type from
        // outside; any other return that applies decides nothing.
        if self.graph.nodes[caller].language != "python" {
            if let Some(found) = self.by_return(caller, occurrence) {
                return match found {
                    ByReturn::Outside(name, by_reference) => self.outside_rules_out(&name, by_reference, target),
                    _ => false,
                };
            }
        }
        let Some((written, span)) = self.receiver_type_node(occurrence) else { return false };
        if !self.running(written).is_empty() {
            return false;
        }
        let Some(path) = self.call_evidence.get(occurrence).map(|e| e.path.as_str()) else { return false };
        let Some((name, by_reference)) = self.file_facts(path).and_then(|f| f.receiver_types.get(&span).cloned()) else { return false };
        self.outside_rules_out(&name, by_reference, target)
    }

    /// Step 2.2: a type from outside the project rules out only an inherent method of a type of the
    /// project, and not through a reference, a `Box`, `Rc` or `Arc`, nor a trait the project
    /// implements for it.
    fn outside_rules_out(&self, name: &str, by_reference: bool, target: &str) -> bool {
        if by_reference || WRAPPERS.contains(&name) || self.impl_traits.iter().any(|(t, _)| t == name) {
            return false;
        }
        matches!(self.owner_of(target), Some((Some(_), None)))
    }

    /// What the call's receiver is bound to by an import, if anything: the innermost scope that
    /// binds its first name decides, and a local binding wins over an import.
    fn module(&self, occurrence: &str, receiver: &str) -> Option<Module> {
        let evidence = self.call_evidence.get(occurrence)?;
        let facts = self.file_facts(&evidence.path)?;
        // The first name only: `TimestampSigner()` and `emails.x` start with a name.
        let head = receiver.split(|c: char| !(c.is_alphanumeric() || c == '_')).next().unwrap_or_default();
        // Step 5d (RD-189): a receiver with a call or an index (`now().replace()`, `mail.outbox[1].x()`)
        // holds what a function or an index gives, which the first name does not say: the usual rule of
        // `x.m()` decides. A receiver with attributes only (`os.path.join`) is still its first name's.
        if receiver.contains(['(', '[']) {
            return None;
        }
        let at = evidence.start_byte;
        let mut scopes: Vec<&NameScope> = facts.scopes.iter().filter(|s| s.start <= at && at < s.end).collect();
        scopes.sort_by_key(|s| s.end - s.start);
        let import = scopes.iter().enumerate().filter(|(i, s)| *i == 0 || !s.class).find_map(|(_, s)| {
            if s.locals.contains(head) {
                Some(None)
            } else {
                s.imports.get(receiver).or_else(|| s.imports.get(head)).map(|i| Some((i, s.imports.contains_key(receiver))))
            }
        })??;
        let (import, exact) = import;
        let (dotted, whole) = match import {
            Import::Module(m) => (m.clone(), exact),
            Import::From(package, name) => {
                let module = format!("{package}{}{name}", if package.ends_with('.') { "" } else { "." });
                match self.module_file(&evidence.path, &module) {
                    Some(_) => (module, exact),
                    // `from p import Name`, not a module: a class or a function of the project, or
                    // a name from outside it.
                    None if self.project_module(&evidence.path, package) => return None,
                    None => return Some(Module::External),
                }
            }
        };
        match self.module_file(&evidence.path, &dotted) {
            Some(file) if whole => Some(Module::File(file)),
            // `module.Class.m()`: the class's method, by the usual rule.
            Some(_) => None,
            None if self.project_module(&evidence.path, &dotted) => None,
            None => Some(Module::External),
        }
    }

    /// Step 2.3a: what the innermost scope that binds `name` at `at` binds it to: an import, or a
    /// local binding (a class or an assignment of the file; `Some(None)`). None when no scope binds it.
    fn bound(&self, facts: &CallFacts, at: usize, name: &str) -> Option<Option<Import>> {
        let mut scopes: Vec<&NameScope> = facts.scopes.iter().filter(|s| s.start <= at && at < s.end).collect();
        scopes.sort_by_key(|s| s.end - s.start);
        scopes.iter().enumerate().filter(|(i, s)| *i == 0 || !s.class).find_map(|(_, s)| {
            if s.locals.contains(name) {
                Some(None)
            } else {
                s.imports.get(name).map(|i| Some(i.clone()))
            }
        })
    }

    /// Step 2.3a: the class a Python receiver's written type means, among the classes the graph
    /// matched by name: `self` is the caller's own class; a name is the file's own top-level class
    /// or the class a `from p import Name` brings (following up to three re-exports); `m.T` is
    /// the class `T` of the project module `m`. None when the type is not a class of the project,
    /// or is an alias (`as`, 2.4).
    fn python_class(&self, caller: &str, occurrence: &str) -> Option<&'g str> {
        if let Some(class) = self.written_class(caller, occurrence) {
            return Some(class);
        }
        if self.graph.nodes[caller].language != "python" {
            return None;
        }
        // Step 2.3c (DEC-41): by the written return of the call that binds the receiver, or by a
        // field of a class of another file.
        match self.by_return(caller, occurrence) {
            Some(ByReturn::Class(class)) => Some(class),
            Some(_) => None,
            None => self.field_class(occurrence).or_else(|| self.property_class(occurrence)),
        }
    }

    /// Step 2.3a: the class the receiver's written type (its receiver_type) means.
    fn written_class(&self, caller: &str, occurrence: &str) -> Option<&'g str> {
        let (written, span) = self.receiver_type_node(occurrence)?;
        let mut classes: Vec<&'g str> = self.running(written).iter().map(|e| e.to.as_str()).filter(|t| self.kind(t) == "class").collect();
        // Above the limit the graph kept only the count: the classes of the written name (17
        // `Command` in the Healthchecks), as the receiver rule does above the limit.
        if classes.is_empty() && self.graph.nodes[written].ambiguous_candidates.is_some() {
            let path = self.call_evidence.get(occurrence)?.path.as_str();
            let facts = self.file_facts(path)?;
            let (text, _) = facts.receiver_types.get(&span)?;
            classes = self.classes_named(text);
        }
        if classes.is_empty() {
            // Step 2.4a (N8): a name no class has may be an alias of one.
            if self.graph.nodes[caller].language != "python" {
                return None;
            }
            let path = self.call_evidence.get(occurrence)?.path.as_str();
            let facts = self.file_facts(path)?;
            let (text, _) = facts.receiver_types.get(&span)?;
            return self.class_named(path, span.0, text, &[]);
        }
        if self.graph.nodes[written].type_rule.as_deref() == Some("self") {
            let mut at = self.container(caller);
            while let Some(c) = at {
                if classes.contains(&c) {
                    return Some(c);
                }
                at = self.container(c);
            }
            return None;
        }
        let path = self.call_evidence.get(occurrence)?.path.as_str();
        let facts = self.file_facts(path)?;
        let (text, _) = facts.receiver_types.get(&span)?;
        self.class_named(path, span.0, text, &classes)
    }

    /// Step 2.3a: which of `classes` a type name written at `at` in `path` means: the file's own
    /// top-level class, the class a `from p import Name` brings, or the class `T` of the project
    /// module `m` in `m.T`. Step 2.3c: also for a return or a field written in another file.
    fn class_named(&self, path: &str, at: usize, text: &str, classes: &[&'g str]) -> Option<&'g str> {
        let facts = self.file_facts(path)?;
        let declared = |file: &str, name: &str| classes.iter().copied().find(|c| self.declared_in.get(c) == Some(&file) && self.label(c) == name);
        match text.split_once('.') {
            None => match self.bound(&facts, at, text)? {
                // Step 2.4a (N8): a local or module name may be an alias (`D = C`, `D: TypeAlias = C`).
                None => declared(path, text).or_else(|| self.python_alias_class(path, at, text)),
                Some(Import::From(package, name)) if name == *text => self.class_in_module(path, &package, &name, &declared, 0),
                // Step 2.4a (N8): `from p import C as D`.
                Some(Import::From(package, name)) => {
                    let named = self.classes_named(&name);
                    let declared = |file: &str, n: &str| named.iter().copied().find(|c| self.declared_in.get(c) == Some(&file) && self.label(c) == n);
                    self.class_in_module(path, &package, &name, &declared, 0)
                }
                Some(_) => None,
            },
            Some((head, _)) => {
                let (module, name) = text.rsplit_once('.')?;
                let dotted = match self.bound(&facts, at, head)?? {
                    Import::Module(m) if module == head || module.starts_with(&format!("{head}.")) => format!("{m}{}", &module[head.len()..]),
                    Import::From(package, imported) if module == head => format!("{package}{}{imported}", if package.ends_with('.') { "" } else { "." }),
                    _ => return None,
                };
                declared(&self.module_file(path, &dotted)?, name)
            }
        }
    }

    /// Step 2.3c: the classes of the project with a written name's last segment. Step 5h: that may run.
    fn classes_named(&self, text: &str) -> Vec<&'g str> {
        let named = self.classes_by_name.get(text.rsplit('.').next().unwrap_or_default());
        named.into_iter().flatten().copied().filter(|c| self.left_out(c).is_none()).collect()
    }

    /// Step 2.3c (DEC-41): the type a method call's receiver takes from the written return of the
    /// call that binds it. None when the rule does not apply (no such binding, or the binding call
    /// has no candidate in the project: then what applied before applies), and while the binding
    /// call itself is being resolved (one level only).
    fn by_return(&self, _caller: &str, occurrence: &str) -> Option<ByReturn<'g>> {
        if self.inner.get() || self.kind(occurrence) != "method_call_observed" {
            return None;
        }
        if let Some(hit) = self.by_return_cache.borrow().get(occurrence) {
            return hit.clone();
        }
        self.inner.set(true);
        let found = self.binding_return(occurrence);
        self.inner.set(false);
        self.by_return_cache.borrow_mut().insert(occurrence.to_owned(), found.clone());
        found
    }

    /// Step 2.3c: the return every call that binds the receiver agrees on: each binding call settles
    /// one target by a full link (step 5d, RD-190), and the targets' returns agree. None when a binding
    /// call does not settle one by a full link (then what applied before applies); Undecided when the
    /// returns disagree.
    fn binding_return(&self, occurrence: &str) -> Option<ByReturn<'g>> {
        let evidence = self.call_evidence.get(occurrence)?;
        let end = evidence.start_byte + written_receiver(self.label(occurrence))?.len();
        let facts = self.file_facts(&evidence.path)?;
        let calls = facts.bound_calls.get(&(evidence.start_byte, end))?.clone();
        let mut agreed: Option<ByReturn<'g>> = None;
        for (start, end) in calls {
            let &(call, observer) = self.call_at.get(&(evidence.path.as_str(), start, end))?;
            // Step 4b (P5, D8): `let x = r.m(..)` (Rust) by the method's return, read by the scope.
            let scoped = self.kind(call) == "method_call_observed" && self.graph.nodes[observer].language == "rust";
            for target in self.binding_targets(observer, call)? {
                let returned = match scoped {
                    true => match self.scoped_return(target)? {
                        (TypeAt::Project(id), _) => ByReturn::Named(last_segment(self.label(id))),
                        (TypeAt::Outside(name), by_reference) => ByReturn::Outside(name, by_reference),
                        (TypeAt::Unknown, _) => ByReturn::Undecided,
                    },
                    false => match self.self_of_the_class(observer, call, target) {
                        Some(class) => ByReturn::Class(class),
                        None => self.returned_type(target)?,
                    },
                };
                match &agreed {
                    None => agreed = Some(returned),
                    Some(a) if *a == returned => {}
                    Some(_) => return Some(ByReturn::Undecided),
                }
            }
        }
        agreed
    }

    /// Step 2.3c: the declaration the call that binds a receiver reaches, by the rule without the return
    /// and without a person's choice. None when it does not settle one by a full link.
    ///
    /// Step 4b (P5, D4) for a Rust method call, and step 5d (RD-190) for every call in both languages: a
    /// call binds a type only by a full link: one target, by the type, the receiver, an import or the
    /// scope, and not production code reaching test code. A link by the name alone (`unique`), homonyms,
    /// the bodies of a dispatch or a call above the limit give no type: a full link never rests on a
    /// dashed one (RD-139).
    fn binding_targets(&self, observer: &str, call: &str) -> Option<Vec<&'g str>> {
        let test = |id: &str| self.graph.nodes.get(id).is_some_and(|n| n.test_criterion.is_some());
        match self.resolve(observer, call, None) {
            Resolution::Linked(how, targets) if targets.len() == 1 && !matches!(how, How::Unique | How::Trait) && (test(observer) || !test(targets[0])) => Some(targets),
            _ => None,
        }
    }

    /// Step 5i (RD-285, RD-310 to RD-312, RD-320): in `X.m(..)`, with `X` the name of a class (or an alias of it)
    /// and `target` a `classmethod` that returns the `Self` of `typing`, the object is an `X` or a subclass of it,
    /// and not of the class that writes the method. None when a condition does not hold: then the written return
    /// decides as before. A decorator or a metaclass written on `X`, or on a base of it in the project, may put
    /// another class under the name; what a base from outside does is not read (RD-320), and with a base the rule
    /// cannot name the condition is not known to hold.
    fn self_of_the_class(&self, observer: &str, call: &str, target: &str) -> Option<&'g str> {
        let method = self.method_facts(target);
        if !method.only_classmethod || method.is_async {
            return None;
        }
        let writer = self.container(target)?;
        let written = self.call_evidence.get(self.returns_of.get(target)?)?;
        let Returned::Type { name, .. } = self.file_facts(&written.path)?.returns.get(&(written.start_byte, written.end_byte))?.clone() else { return None };
        let of_typing = matches!(self.origin(writer, &name, written.start_byte)?.as_str(), "typing.Self" | "typing_extensions.Self");
        if !of_typing || self.origin(writer, "classmethod", *self.declared_at.get(target)?)? != "builtins.classmethod" {
            return None;
        }
        let class = self.python_receiver(observer, call).filter(|r| r.named)?.class;
        let as_written = |b: &Base<'g>| match b {
            Base::Class(c) => self.class_writes(c).is_some_and(|w| w.decorators.is_empty() && !w.metaclass),
            Base::Outside(_) => true,
            Base::Unknown => false,
        };
        self.mro(class)?.iter().all(as_written).then_some(class)
    }

    /// Step 2.3c: what a declaration's written return gives. None for a declaration that is built,
    /// not called (a class, a struct, a variant: the 2.3a decides).
    fn returned_type(&self, target: &str) -> Option<ByReturn<'g>> {
        if !matches!(self.kind(target), "function" | "method" | "trait_method") {
            return None;
        }
        let Some(occurrence) = self.returns_of.get(target) else { return Some(ByReturn::Undecided) };
        let evidence = self.call_evidence.get(occurrence)?;
        let returned = self.file_facts(&evidence.path).and_then(|f| f.returns.get(&(evidence.start_byte, evidence.end_byte)).cloned());
        let Some(Returned::Type { name, by_reference }) = returned else { return Some(ByReturn::Undecided) };
        if self.graph.nodes[target].language == "python" {
            // Step 5i (RD-315): without an `await`, what the call gives is a coroutine.
            if self.method_facts(target).is_async {
                return Some(ByReturn::Undecided);
            }
            if name == "Self" {
                return Some(self.container(target).filter(|c| self.kind(c) == "class").map_or(ByReturn::Undecided, ByReturn::Class));
            }
            let classes = self.classes_named(&name);
            return Some(self.class_named(&evidence.path, evidence.start_byte, &name, &classes).map_or(ByReturn::Undecided, ByReturn::Class));
        }
        let name = if name == "Self" {
            match self.owner_of(target) {
                Some((Some(ty), _)) => ty,
                _ => return Some(ByReturn::Undecided),
            }
        } else {
            name
        };
        Some(if self.type_names.contains(&name) { ByReturn::Named(name) } else { ByReturn::Outside(name, by_reference) })
    }

    /// Step 2.3c (Python): the class of a receiver `a.x` whose base `a` has a written type, by the
    /// field `x` as the class's own file writes it.
    fn field_class(&self, occurrence: &str) -> Option<&'g str> {
        // One level: not while the call that binds another receiver is resolved.
        if self.inner.get() {
            return None;
        }
        let evidence = self.call_evidence.get(occurrence)?;
        let end = evidence.start_byte + written_receiver(self.label(occurrence))?.len();
        let facts = self.file_facts(&evidence.path)?;
        let (base, at, field) = facts.field_receivers.get(&(evidence.start_byte, end))?;
        let owner = self.class_named(&evidence.path, *at, base, &self.classes_named(base))?;
        let file = *self.declared_in.get(owner)?;
        let written = self.file_facts(file)?.classes.get(self.label(owner))?.fields.get(field)?.clone();
        let at = self.declared_at.get(owner).copied().unwrap_or_default();
        self.class_named(file, at, &written, &self.classes_named(&written))
    }

    /// Step 2.3c: the rule that gave a receiver's type, for a link settled by it (`type_rule` of
    /// `/api/calls`): `return` or `field` when the 2.3c decided, otherwise the rule the
    /// receiver_type recorded, or `path` for `T::f(..)`.
    pub fn type_rule(&self, caller: &str, occurrence: &str) -> Option<String> {
        if self.kind(occurrence) == "call_observed" {
            return call_parts(self.label(occurrence)).filter(|(r, _)| !r.is_empty()).map(|_| "path".to_owned());
        }
        if let Some(rule) = self.receiver_type_node(occurrence).and_then(|(n, _)| self.graph.nodes[n].type_rule.clone()) {
            if self.written_class(caller, occurrence).is_some() {
                return Some(rule);
            }
        }
        match self.by_return(caller, occurrence) {
            Some(ByReturn::Undecided) => {}
            Some(_) => return Some("return".to_owned()),
            None => {}
        }
        if self.graph.nodes[caller].language == "python" {
            if self.field_class(occurrence).is_some() {
                return Some("field".to_owned());
            }
            // Step 2.4b.
            if self.property_class(occurrence).is_some() {
                return Some("property".to_owned());
            }
            if self.super_class(caller, occurrence).is_some() {
                return Some("super".to_owned());
            }
            if self.cls_class(caller, occurrence).is_some() {
                return Some("cls".to_owned());
            }
            // Step 5g (RD-252).
            if self.singleton_class(occurrence).is_some() {
                return Some("singleton".to_owned());
            }
            // Step 2.4d-0.
            if self.receiver_class(caller, occurrence).is_some() {
                return Some("class".to_owned());
            }
        }
        self.receiver_type_node(occurrence).and_then(|(n, _)| self.graph.nodes[n].type_rule.clone())
    }

    /// The class `name` of the module `package`, imported from `from`: declared there, or brought
    /// there by another `from .. import name` (a re-export), up to three steps.
    fn class_in_module(&self, from: &str, package: &str, name: &str, declared: &dyn Fn(&str, &str) -> Option<&'g str>, hops: usize) -> Option<&'g str> {
        let file = self.module_file(from, package)?;
        if let Some(c) = declared(&file, name) {
            return Some(c);
        }
        if hops >= 3 {
            return None;
        }
        let facts = self.file_facts(&file)?;
        let module_scope = facts.scopes.iter().max_by_key(|s| s.end - s.start)?;
        match module_scope.imports.get(name) {
            Some(Import::From(p, n)) if n == name => self.class_in_module(&file, p, name, declared, hops + 1),
            // Step 2.4a (N8): a re-export under another name (`from x import C as D`).
            Some(Import::From(p, n)) => {
                let named = self.classes_named(n);
                let declared = |f: &str, x: &str| named.iter().copied().find(|c| self.declared_in.get(c) == Some(&f) && self.label(c) == x);
                self.class_in_module(&file, p, n, &declared, hops + 1)
            }
            Some(_) => None,
            // Step 2.4a (N8): an alias the module writes (`D = C`).
            None => match self.python_in_module(&file, name, hops + 1) {
                Scoped::Target(t, _) if self.kind(t) == "class" => Some(t),
                _ => None,
            },
        }
    }

    /// Step 2.3a: what the file of a Python class says about it.
    fn class_facts(&self, class: &str) -> ClassFacts {
        let Some(file) = self.declared_in.get(class) else { return ClassFacts::default() };
        self.file_facts(file).and_then(|f| f.classes.get(self.label(class)).cloned()).unwrap_or_default()
    }

    /// Step 2.3a: the declaration an instantiation runs: the `__init__` the class itself declares.
    /// Step 2.4b: or the one it inherits. None for a class without one, a struct or a variant.
    pub fn instance_entry(&self, target: &str) -> Option<&'g str> {
        if self.kind(target) != "class" {
            return None;
        }
        // Step 5h: not an `@overload` signature; and only signatures run nothing, nor an ancestor's.
        let own = self.methods_by_name.get("__init__")?.iter().copied().find(|m| self.container(m) == Some(target) && self.left_out(m).is_none());
        if own.is_some() || self.graph.nodes[target].language != "python" || !self.stopped_at(target, "__init__").is_empty() {
            return own;
        }
        // Step 2.4b (DEC-43): the inherited one, by the same search; not when a class decorator, a
        // `metaclass` or a `__new__` may change what the construction runs.
        let target = self.graph.nodes.get_key_value(target)?.0.as_str();
        let Search::Found(found, at) = self.search(target, "__init__", true) else { return None };
        let changed = |c: &str| self.class_facts(c).dynamic || self.declares_at_runtime(c, "__new__");
        for base in self.mro(target)? {
            match base {
                Base::Class(c) if changed(c) => return None,
                Base::Class(c) if c == at => break,
                _ => {}
            }
        }
        (found.len() == 1).then(|| found[0])
    }

    /// The source of a dotted module, from the importing file for a relative one: `a.b` is
    /// `a/b.py` or `a/b/__init__.py`, or the one source that ends so (a package under `src/`).
    ///
    /// Step 5e (RD-202): "the one source that ends so" counts only for a root the rule knows is of the
    /// project (R1 or R2, `known_root`) or for the layout `…/src/<module>/`, with the whole module right
    /// after the `src/`. Without it, `import jwt` found `polar/kit/jwt.py` and `import fastapi` found the
    /// SDK's `integrations/fastapi/`: a package from outside became a full link into the project.
    fn module_file(&self, from: &str, dotted: &str) -> Option<String> {
        let base = module_base(from, dotted)?;
        let names = [format!("{base}.py"), format!("{base}/__init__.py")];
        if let Some(found) = names.iter().find(|n| self.paths.contains(n.as_str())) {
            return Some(found.clone());
        }
        if dotted.starts_with('.') {
            return None;
        }
        let known = self.known_root(&base);
        let ends_so = |p: &str, n: &str| p.ends_with(&format!("/{n}")) && (known || p == format!("src/{n}") || p.ends_with(&format!("/src/{n}")));
        let ends: Vec<&&str> = self.paths.iter().filter(|p| names.iter().any(|n| ends_so(p, n))).collect();
        (ends.len() == 1).then(|| ends[0].to_string())
    }

    /// Whether a dotted name is a module or a package of the project.
    ///
    /// The limit of "from outside" (step 5d, RD-188): it means "not found in the analysed folders". Since
    /// step 5e (RD-201), a module whose root is known to be of the project (`known_root`: R1 or R2) is of
    /// the project even with no file in the analysed folders: a call to it is a gap, not a link out. A
    /// module of the project whose root is neither the first folder of an analysed path nor declared is
    /// still "from outside", and a call to it goes out of the project as a full link, a false one. The
    /// test `limit_a_package_of_the_project_outside_the_analysed_folders_is_from_outside` shows it.
    fn project_module(&self, from: &str, dotted: &str) -> bool {
        let Some(base) = module_base(from, dotted) else { return false };
        self.module_file(from, dotted).is_some() || self.paths.iter().any(|p| p.starts_with(&format!("{base}/"))) || self.known_root(&base)
    }

    /// Step 5e (RD-201): whether a module's root is of the project: the first folder of an analysed path
    /// (R1: `polar`, `tests`) or a root of the project's packages the person declared (R2: `polar_currency`).
    /// It says the module is of the project, not which declarations are in it.
    fn known_root(&self, base: &str) -> bool {
        let first = base.split('/').next().unwrap_or_default();
        !matches!(first, "" | "." | "..") && (self.top_folders.contains(first) || self.package_roots.contains(first))
    }

    /// Step 5e (RD-201): the module of the project out of the analysed folders a call reaches through
    /// an import (`polar_currency.format`), for the detail of its gap (`module_not_analysed`).
    pub fn module_not_analysed(&self, occurrence: &str) -> Option<String> {
        let evidence = self.call_evidence.get(occurrence)?;
        let text = self.label(occurrence);
        let head = match written_receiver(text) {
            Some(r) => r.split(|c: char| !(c.is_alphanumeric() || c == '_')).next().unwrap_or_default().to_owned(),
            None => call_parts(text)?.1,
        };
        let facts = self.file_facts(&evidence.path)?;
        // `from p import n`: `n` may be a name or a submodule, and with neither analysed only `p` is sure.
        let dotted = match self.bound(&facts, evidence.start_byte, &head)?? {
            Import::Module(m) | Import::From(m, _) => m.clone(),
        };
        (self.module_file(&evidence.path, &dotted).is_none() && self.project_module(&evidence.path, &dotted)).then_some(dotted)
    }

    /// Step 5g (RD-257): the module a call reaches through an import whose file is in the analysed folders but
    /// was not read (a syntax error, a construction the reader refuses, not UTF-8), for the detail of its gap
    /// (`module_not_read`): `from p import n` is the submodule `p.n` when it has a file, otherwise `p`; `import
    /// a.b` reached as `a.b.f()` is `a.b` when it has a file.
    pub fn module_not_read(&self, occurrence: &str) -> Option<String> {
        let evidence = self.call_evidence.get(occurrence)?;
        let text = self.label(occurrence);
        let (head, written) = match written_receiver(text) {
            Some(r) => (r.split(|c: char| !(c.is_alphanumeric() || c == '_')).next().unwrap_or_default().to_owned(), r.to_owned()),
            None => {
                let name = call_parts(text)?.1;
                (name.clone(), name)
            }
        };
        let facts = self.file_facts(&evidence.path)?;
        let rest: Vec<&str> = written.split('.').map(str::trim).skip(1).collect();
        let mut tried: Vec<String> = match self.bound(&facts, evidence.start_byte, &head)?? {
            Import::Module(m) => (0..=rest.len()).rev().map(|k| [m.as_str()].into_iter().chain(rest[..k].iter().copied()).collect::<Vec<_>>().join(".")).collect(),
            Import::From(p, n) => vec![format!("{p}{}{n}", if p.ends_with('.') { "" } else { "." }), p],
        };
        tried.retain(|d| self.module_file(&evidence.path, d).is_some());
        let dotted = tried.into_iter().next()?;
        let file = self.module_file(&evidence.path, &dotted)?;
        // Step 5g, P3 (RD-272): a relative import is named by its absolute name, resolved against the calling
        // file (`.svc` in `app/uso.py` is `app.svc`), as `module_not_analysed` names its module.
        let named = if dotted.starts_with('.') { module_base(&evidence.path, &dotted)?.replace('/', ".") } else { dotted };
        self.file_facts(&file)?.unread.then_some(named)
    }

    /// The candidates the call's form admits, and whether the receiver is a module of the project.
    fn admit(&self, caller: &str, occurrence: &str) -> (Vec<&'g Edge>, bool, bool) {
        let form = self.form(caller, occurrence);
        let edges = self.running(occurrence).into_iter().filter(|e| self.form_reaches(&form, &e.to)).collect();
        (edges, matches!(form, Form::Module(_)), matches!(form, Form::Outside))
    }

    /// The form the call is written in (step 2.2, DEC-38).
    fn form(&self, caller: &str, occurrence: &str) -> Form<'g> {
        let text = self.label(occurrence);
        if let Some(receiver) = written_receiver(text) {
            return match self.module(occurrence, receiver) {
                Some(Module::File(file)) => Form::Module(file),
                Some(Module::External) => Form::Outside,
                None => Form::Receiver,
            };
        }
        if call_parts(text).is_some_and(|(receiver, _)| receiver.is_empty()) {
            // In a class body, or in a method's decorators, a plain name may be a function of the class.
            let own = self.graph.nodes.get_key_value(caller).map(|(id, _)| id.as_str());
            return Form::Plain([own, self.container(caller)].into_iter().flatten().find(|c| self.kind(c) == "class"));
        }
        Form::Other
    }

    fn form_reaches(&self, form: &Form, target: &str) -> bool {
        let kind = self.kind(target);
        match form {
            // Step 2.3a: and the module's classes (`forms.WebhookForm(..)` instantiates).
            Form::Module(file) => matches!(kind, "function" | "class") && self.declared_in.get(target) == Some(&file.as_str()),
            Form::Outside => false,
            Form::Receiver => kind != "function",
            Form::Plain(class) => !matches!(kind, "method" | "trait_method") || (class.is_some() && self.container(target) == *class),
            Form::Other => true,
        }
    }

    /// Step 2.4d: whether a call above the limit, which the rule does not settle, may reach a declaration
    /// with its name: what its form reaches (2.2) and its receiver's written type does not rule out (2.2).
    /// It only says "may": the type test rules out neither by a primitive (`f64::from`) nor by a type
    /// that implements the same trait.
    /// Step 5h: a declaration that never runs is not one.
    pub fn may_reach(&self, caller: &str, occurrence: &str, target: &str) -> bool {
        self.form_reaches(&self.form(caller, occurrence), target) && self.left_out(target).is_none() && !self.type_rules_out(caller, occurrence, target)
    }

    /// Step 2.4b: the class of the method, or of a field of it, that writes a call.
    fn enclosing_method_class(&self, caller: &str) -> Option<(&'g str, &'g str)> {
        let mut at = self.graph.nodes.get_key_value(caller).map(|(id, _)| id.as_str());
        while let Some(symbol) = at {
            let container = self.container(symbol);
            if self.kind(symbol) == "method" {
                return container.filter(|c| self.kind(c) == "class").map(|c| (symbol, c));
            }
            at = container;
        }
        None
    }

    /// Step 2.4b: what a function or method is, read from its file.
    fn method_facts(&self, method: &str) -> MethodFacts {
        let (Some(path), Some((_, end))) = (self.declared_in.get(method), self.declared_span.get(method)) else { return MethodFacts::default() };
        self.file_facts(path).and_then(|f| f.methods.get(end).copied()).unwrap_or_default()
    }

    /// Step 2.4b: the class a `super().m()` or `super(C, self).m()` starts after: the enclosing method's.
    fn super_class(&self, caller: &str, occurrence: &str) -> Option<&'g str> {
        if self.graph.nodes[caller].language != "python" || self.kind(occurrence) != "method_call_observed" {
            return None;
        }
        let inside = written_receiver(self.label(occurrence))?.strip_prefix("super(")?.strip_suffix(')')?.trim();
        let (method, class) = self.enclosing_method_class(caller)?;
        if self.method_facts(method).is_static {
            return None;
        }
        let named = match inside.split_once(',') {
            None => inside.is_empty(),
            Some((c, _)) => Some(c.trim()) == self.label(class).rsplit('.').next(),
        };
        named.then_some(class)
    }

    /// Step 2.4b: the class of `cls.m()`, with `cls` a `classmethod`'s first parameter.
    fn cls_class(&self, caller: &str, occurrence: &str) -> Option<&'g str> {
        if self.graph.nodes[caller].language != "python" || self.kind(occurrence) != "method_call_observed" {
            return None;
        }
        let evidence = self.call_evidence.get(occurrence)?;
        let end = evidence.start_byte + written_receiver(self.label(occurrence))?.len();
        self.file_facts(&evidence.path)?.cls_receivers.contains(&(evidence.start_byte, end)).then(|| self.enclosing_method_class(caller))?.map(|(_, c)| c)
    }

    /// Step 2.4b: the class of a receiver `a.p` whose base `a` has a written type, when `p` is a
    /// `@property` with one `def` and an annotated return, found along the chain of `a`'s class.
    fn property_class(&self, occurrence: &str) -> Option<&'g str> {
        // One level, as the return of a call (DEC-41).
        if self.inner.get() {
            return None;
        }
        let evidence = self.call_evidence.get(occurrence)?;
        let end = evidence.start_byte + written_receiver(self.label(occurrence))?.len();
        let facts = self.file_facts(&evidence.path)?;
        let (base, at, name) = facts.field_receivers.get(&(evidence.start_byte, end))?;
        let owner = self.class_named(&evidence.path, *at, base, &self.classes_named(base))?;
        let Search::Found(found, _) = self.search(owner, name, false) else { return None };
        if found.len() != 1 || !self.method_facts(found[0]).property {
            return None;
        }
        // Step 5i (RD-300): and the name is still that property.
        if !matches!(self.kept(&self.classes_after(owner, None), true, found[0], name), Kept::Yes) {
            return None;
        }
        match self.returned_type(found[0]) {
            Some(ByReturn::Class(class)) => Some(class),
            _ => None,
        }
    }

    /// Step 2.4b: the static class of a Python receiver, by any rule.
    fn python_receiver(&self, caller: &str, occurrence: &str) -> Option<PyReceiver<'g>> {
        if self.graph.nodes[caller].language != "python" || self.kind(occurrence) != "method_call_observed" {
            return None;
        }
        if let Some(class) = self.super_class(caller, occurrence) {
            return Some(PyReceiver { class, parent: true, exact: false, named: false });
        }
        if let Some(class) = self.cls_class(caller, occurrence) {
            return Some(PyReceiver { class, parent: false, exact: false, named: false });
        }
        let Some(class) = self.python_class(caller, occurrence) else {
            // Step 5g (RD-252, RD-253): a singleton of a module of the project: exactly of its class, unless the
            // construction may change.
            if let Some(class) = self.singleton_class(occurrence) {
                return Some(PyReceiver { class, parent: false, exact: !self.construction_changed(class), named: false });
            }
            // Step 2.4d-0: without a written type, the name may be a class's. No dispatch: the class is known.
            return self.receiver_class(caller, occurrence).map(|class| PyReceiver { class, parent: false, exact: true, named: true });
        };
        let constructed = self.receiver_type_node(occurrence).is_some_and(|(n, _)| self.graph.nodes[n].type_rule.as_deref() == Some("constructor"));
        let exact = constructed && self.written_class(caller, occurrence) == Some(class) && !self.construction_changed(class);
        Some(PyReceiver { class, parent: false, exact, named: false })
    }

    /// Step 5g (RD-252, RD-253): the class of a receiver bound to a singleton of a module of the project: the
    /// name itself in the singleton's file, `from m import name [as h]` (in the module or in a function),
    /// through up to three re-exports, or `mod.name` with `mod` a module of the project. Each name on the way
    /// is bound once where it is seen, and a variable of the same name hides it, as the scope says. The class
    /// is named by the scope of the singleton's module and is one of the project. None when the method is not
    /// found on the class or a project ancestor (by its linearization), so that what applied before applies
    /// (a base from outside before it, RD-261; a name bound to something else), or when a production file
    /// of the project writes the name from outside its module (the "final" checked, RD-253).
    fn singleton_class(&self, occurrence: &str) -> Option<&'g str> {
        let evidence = self.call_evidence.get(occurrence)?;
        let text = self.label(occurrence);
        let receiver = written_receiver(text)?;
        let segments: Vec<&str> = receiver.split('.').map(str::trim).collect();
        if !segments.iter().all(|s| !s.is_empty() && s.chars().all(|c| c.is_alphanumeric() || c == '_')) {
            return None;
        }
        let (path, at) = (evidence.path.as_str(), evidence.start_byte);
        let facts = self.file_facts(path)?;
        let (file, name) = match segments.as_slice() {
            [name] => {
                let (binding, module, scope) = self.only_binding(&facts, at, name)?;
                match &binding.kind {
                    Bound::Local if module => facts.singletons.contains_key(*name).then(|| (path.to_owned(), name.to_string()))?,
                    Bound::Import(Import::From(package, imported)) if !(module && scope.star) => self.singleton_from(path, package, imported, 0)?,
                    _ => return None,
                }
            }
            [head, .., last] => {
                let module = segments[..segments.len() - 1].join(".");
                let (binding, _, _) = self.only_binding(&facts, at, head)?;
                let dotted = match &binding.kind {
                    Bound::Import(Import::Module(m)) => format!("{m}{}", &module[head.len()..]),
                    Bound::Import(Import::From(p, n)) if module == *head => format!("{p}{}{n}", if p.ends_with('.') { "" } else { "." }),
                    _ => return None,
                };
                self.singleton_in_module(&self.module_file(path, &dotted)?, last, 0)?
            }
            [] => return None,
        };
        let (written, written_at) = self.file_facts(&file)?.singletons.get(&name)?.clone();
        // RD-270: the class's name bound once, as the singleton's own.
        if !self.class_bound_once(&file, written_at, &written) {
            return None;
        }
        let class = self.class_named(&file, written_at, &written, &self.classes_named(&written)).filter(|c| self.kind(c) == "class")?;
        if self.rebound().contains(&(file, name)) {
            return None;
        }
        let (_, method) = call_parts(text)?;
        matches!(self.search(class, &method, false), Search::Found(..) | Search::LeftOut(_)).then_some(class)
    }

    /// Step 5g: the one binding of `name` in the innermost scope that binds it at `at` (as `python_name` walks
    /// the scopes), with whether that scope is the module's, and the scope. None when that scope binds it more
    /// than once, under a condition, under `TYPE_CHECKING`, after `at` at the module's own level, or a star
    /// import may bring it.
    fn only_binding<'f>(&self, facts: &'f CallFacts, at: usize, name: &str) -> Option<(&'f Binding, bool, &'f NameScope)> {
        let mut scopes: Vec<&NameScope> = facts.scopes.iter().filter(|s| s.around(at)).collect();
        scopes.sort_by_key(|s| s.end - s.start);
        let outermost = scopes.len().checked_sub(1)?;
        let mut global = false;
        for (i, s) in scopes.iter().enumerate() {
            if (i > 0 && s.class) || (global && i < outermost) {
                continue;
            }
            if i < outermost && s.globals.contains(name) {
                global = true;
                continue;
            }
            let Some(all) = s.bindings.get(name) else {
                if s.star {
                    return None;
                }
                continue;
            };
            let [binding] = all.as_slice() else { return None };
            let in_order = i == outermost && scopes[..i].iter().all(|s| s.class);
            if binding.conditional || binding.type_checking || (in_order && binding.at >= at) {
                return None;
            }
            return Some((binding, i == outermost, s));
        }
        None
    }

    /// Step 5g (RD-270): whether the class a singleton is built with is named by bindings that run once: in the
    /// singleton's module, its name (`C`) or its head (`m` in `m.C`) bound once where the singleton is written,
    /// without a condition and outside `TYPE_CHECKING` (`only_binding`); a `class` there, an import of a module
    /// whose own `C` is one `class`, or `from p import C` through re-exports that each bind it once, up to three
    /// steps (as `class_in_module`). Only for the singleton: `class_named`, `bound` and `class_in_module` keep
    /// reading the last binding for the other rules.
    fn class_bound_once(&self, file: &str, at: usize, written: &str) -> bool {
        let Some(facts) = self.file_facts(file) else { return false };
        let mut segments = written.split('.');
        let head = segments.next().unwrap_or_default();
        let Some((binding, _, _)) = self.only_binding(&facts, at, head) else { return false };
        match (&binding.kind, written.rsplit_once('.')) {
            (Bound::Def, None) => true,
            (Bound::Import(Import::From(p, n)), None) => self.class_reexported_once(file, p, n, 0),
            (Bound::Import(Import::Module(m)), Some((module, last))) => {
                let dotted = format!("{m}{}", &module[head.len()..]);
                self.module_file(file, &dotted).is_some_and(|f| self.module_binds_once(&f, last).is_some_and(|b| b.kind == Bound::Def))
            }
            (Bound::Import(Import::From(p, n)), Some((module, last))) if module == head => {
                let dotted = format!("{p}{}{n}", if p.ends_with('.') { "" } else { "." });
                self.module_file(file, &dotted).is_some_and(|f| self.module_binds_once(&f, last).is_some_and(|b| b.kind == Bound::Def))
            }
            _ => false,
        }
    }

    /// Step 5g (RD-270): `from package import name`, where `name` is a class: declared there by one `class`, or
    /// re-exported by one `from .. import`, up to three steps.
    fn class_reexported_once(&self, from: &str, package: &str, name: &str, hops: usize) -> bool {
        let Some(file) = self.module_file(from, package) else { return false };
        match self.module_binds_once(&file, name).map(|b| b.kind.clone()) {
            Some(Bound::Def) => true,
            Some(Bound::Import(Import::From(p, n))) if hops < 3 => self.class_reexported_once(&file, &p, &n, hops + 1),
            _ => false,
        }
    }

    /// Step 5g: the one binding of `name` at a module's own level, without a condition, outside `TYPE_CHECKING`,
    /// in a module without `import *`.
    fn module_binds_once(&self, file: &str, name: &str) -> Option<Binding> {
        let facts = self.file_facts(file)?;
        let module = facts.scopes.iter().max_by_key(|s| s.end - s.start)?;
        let [binding] = module.bindings.get(name)?.as_slice() else { return None };
        (!binding.conditional && !binding.type_checking && !module.star).then(|| binding.clone())
    }

    /// Step 5g: `from package import name`: the singleton that name is, in that module of the project.
    fn singleton_from(&self, path: &str, package: &str, name: &str, hops: usize) -> Option<(String, String)> {
        let submodule = format!("{package}{}{name}", if package.ends_with('.') { "" } else { "." });
        if self.module_file(path, &submodule).is_some() {
            return None;
        }
        self.singleton_in_module(&self.module_file(path, package)?, name, hops)
    }

    /// Step 5g: the singleton `name` is in the module `file`: its own, or one it re-exports by a `from .. import`
    /// that binds the name once, up to three steps, as `class_in_module`.
    fn singleton_in_module(&self, file: &str, name: &str, hops: usize) -> Option<(String, String)> {
        let facts = self.file_facts(file)?;
        if facts.singletons.contains_key(name) {
            return Some((file.to_owned(), name.to_owned()));
        }
        if hops >= 3 {
            return None;
        }
        let module = facts.scopes.iter().max_by_key(|s| s.end - s.start)?;
        let [binding] = module.bindings.get(name)?.as_slice() else { return None };
        match &binding.kind {
            Bound::Import(Import::From(p, n)) if !binding.conditional && !binding.type_checking && !module.star => self.singleton_from(file, p, n, hops + 1),
            _ => None,
        }
    }

    /// Step 5g (RD-253): the "final" checked. Every write a production file of the project makes to an attribute
    /// of a module of the project, other than its own (`mod.name = …`, `+=`, annotated, `del`, `setattr` and
    /// `delattr` with the text literal; `mod` bound by any import, with or without `as`, `import a.b.c`), as
    /// (the module's file, the name), and the name each re-export of it comes from. Production is what the test
    /// mark of RD-16 does not mark by place (`tests/`, `test_*.py`, `*_test.py`, `*_tests.py`, `conftest.py`).
    fn rebound(&self) -> &BTreeSet<(String, String)> {
        self.rebound.get_or_init(|| {
            let mut out = BTreeSet::new();
            for &path in self.paths.iter().filter(|p| p.ends_with(".py") && crate::extractors::test_place(p) == (false, false)) {
                let Some(facts) = self.file_facts(path) else { continue };
                for (base, name, at) in &facts.attribute_writes {
                    let head = base.split('.').next().unwrap_or_default();
                    let dotted = match self.bound(&facts, *at, head) {
                        Some(Some(Import::Module(m))) => format!("{m}{}", &base[head.len()..]),
                        Some(Some(Import::From(p, n))) => format!("{p}{}{n}{}", if p.ends_with('.') { "" } else { "." }, &base[head.len()..]),
                        _ => continue,
                    };
                    let Some(mut file) = self.module_file(path, &dotted) else { continue };
                    if file == path {
                        continue;
                    }
                    let mut name = name.clone();
                    // The name written may be the module's own singleton, a name it imports from the singleton's
                    // module (a module that uses it), or a re-export: each name it comes from is marked too, as
                    // far as the rule follows it (the import, then up to three re-exports, then the singleton).
                    for _ in 0..5 {
                        out.insert((file.clone(), name.clone()));
                        let Some(module_facts) = self.file_facts(&file) else { break };
                        let Some(module) = module_facts.scopes.iter().max_by_key(|s| s.end - s.start) else { break };
                        let Some(Import::From(p, n)) = module.imports.get(&name).cloned() else { break };
                        let Some(next) = self.module_file(&file, &p) else { break };
                        (file, name) = (next, n);
                    }
                }
            }
            out
        })
    }

    /// Step 2.4d-0 (DEC-45): the class of the project that a receiver names, as the caller's scope binds
    /// it (DEC-42): `C` (imported, of the module, an alias), `m.C` of a module of the project, and a class
    /// nested in it (`C.D`). A variable of that name is not the class.
    fn receiver_class(&self, caller: &str, occurrence: &str) -> Option<&'g str> {
        let evidence = self.call_evidence.get(occurrence)?;
        let text = self.label(occurrence);
        let receiver = written_receiver(text)?;
        let segments: Vec<&str> = receiver.split('.').map(str::trim).collect();
        if !segments.iter().all(|s| !s.is_empty() && s.chars().all(|c| c.is_alphanumeric() || c == '_')) {
            return None;
        }
        let (at, path) = (evidence.start_byte, evidence.path.as_str());
        let (mut class, used) = (1..=segments.len()).find_map(|i| {
            let scoped = if i == 1 { self.python_name(path, at, segments[0], 0) } else { self.python_alias(path, at, &segments[..i].join("."), 0) };
            match scoped {
                Scoped::Target(t, _) if self.kind(t) == "class" => Some((t, i)),
                _ => None,
            }
        })?;
        for name in &segments[used..] {
            let nested: Vec<&'g str> = self.classes_named(name).into_iter().filter(|c| self.container(c) == Some(class)).collect();
            // The body must bind the name once (`class D` and then `D = Other` is not `D`).
            let file = self.file_facts(self.declared_in.get(class)?)?;
            let body = self.class_body(&file, class)?;
            if nested.len() != 1 || body.bindings.get(*name).map_or(0, Vec::len) != 1 {
                return None;
            }
            class = nested[0];
        }
        // `C.__m` is mangled with the class that writes it: only there is it the class's own.
        let name = call_parts(text)?.1;
        if name.starts_with("__") && !name.ends_with("__") && self.enclosing_method_class(caller).map(|(_, c)| c) != Some(class) {
            return None;
        }
        Some(class)
    }

    /// Step 2.4c (DEC-44): a `__new__`, a class decorator or a keyword (`metaclass`) of the class or of
    /// a project base: the call may build something else, such as a subclass.
    fn construction_changed(&self, class: &'g str) -> bool {
        let changed = |c: &'g str| self.class_facts(c).dynamic || self.declares_at_runtime(c, "__new__");
        match self.mro(class) {
            Some(mro) => mro.iter().any(|b| matches!(b, Base::Class(c) if changed(c))),
            None => changed(class),
        }
    }

    /// Step 2.4b: what a base written at `at` in `path` is, named as the language binds it there
    /// (DEC-42).
    fn base(&self, path: &str, at: usize, written: &str) -> Base<'g> {
        let scoped = match written.contains('.') {
            true => self.python_alias(path, at, written, 0),
            false => self.python_name(path, at, written, 0),
        };
        match scoped {
            Scoped::Target(t, _) if self.kind(t) == "class" => Base::Class(t),
            Scoped::Nothing | Scoped::Outside(_) => {
                let head = written.split('.').next().unwrap_or_default();
                match self.file_facts(path).and_then(|f| self.bound(&f, at, head)) {
                    Some(Some(Import::Module(m))) => Base::Outside(format!("{m}{}", &written[head.len()..])),
                    Some(Some(Import::From(p, n))) => Base::Outside(format!("{p}.{n}{}", &written[head.len()..])),
                    // A builtin.
                    None => Base::Outside(written.to_owned()),
                    Some(None) => Base::Unknown,
                }
            }
            _ => Base::Unknown,
        }
    }

    /// Step 2.4b: the C3 linearization of a Python class, the language's own, over its written bases;
    /// a base from outside the project is one opaque element. None when the order is inconsistent or
    /// the class's file says nothing of it.
    fn mro(&self, class: &'g str) -> Option<Vec<Base<'g>>> {
        if let Some(hit) = self.mro_cache.borrow().get(class) {
            return hit.clone();
        }
        // A class that reaches itself has no order.
        self.mro_cache.borrow_mut().insert(class, None);
        let found = self.linearize(class);
        self.mro_cache.borrow_mut().insert(class, found.clone());
        found
    }

    /// The bases a class declares, in the written order.
    fn direct_bases(&self, class: &'g str) -> Option<Vec<Base<'g>>> {
        let path = *self.declared_in.get(class)?;
        let facts = self.file_facts(path)?.classes.get(self.label(class))?.clone();
        if facts.repeated {
            return None;
        }
        let at = facts.at?;
        Some(facts.bases.iter().map(|b| b.as_deref().map_or(Base::Unknown, |b| self.base(path, at, b))).collect())
    }

    fn linearize(&self, class: &'g str) -> Option<Vec<Base<'g>>> {
        let bases = self.direct_bases(class)?;
        let mut lists: Vec<Vec<Base<'g>>> = vec![];
        for base in &bases {
            lists.push(match base {
                Base::Class(c) => self.mro(c)?,
                other => vec![other.clone()],
            });
        }
        lists.push(bases);
        let mut out = vec![Base::Class(class)];
        loop {
            lists.retain(|l| !l.is_empty());
            if lists.is_empty() {
                return Some(out);
            }
            // An unnamed base is never the same as another one.
            let head = lists.iter().map(|l| &l[0]).find(|h| !lists.iter().any(|l| l[1..].contains(h)))?.clone();
            for l in &mut lists {
                if l[0] == head {
                    l.remove(0);
                }
            }
            out.push(head);
        }
    }

    /// Step 5e (D2-3): with an unknown base in the linearization (a module of the project out of the analysed
    /// folders, or a base the rule cannot name), a method found along it holds only in the class itself or in a
    /// direct base declared before the first unknown one. By Python's MRO (C3), a direct base declared before
    /// stays ahead of the unknown base: `class C(A, U)` with `U(A)` is an error of order. An ancestor further up
    /// may fall behind it if the unknown base inherits from it: `C(A, U)` with `A(Y)` and `U(Y)` runs
    /// `C, A, U, Y`, and a `U.m` answers before `Y.m`. The merge here, not knowing `U`'s bases, puts `Y` first.
    fn ahead_of_unknown(&self, class: &'g str, found: &str, mro: &[Base<'g>]) -> bool {
        if found == class || !mro.iter().any(|b| matches!(b, Base::Unknown)) {
            return true;
        }
        self.direct_bases(class)
            .is_some_and(|bases| bases.iter().take_while(|b| !matches!(b, Base::Unknown)).any(|b| matches!(b, Base::Class(k) if *k == found)))
    }

    /// Step 2.4b: the methods of a name that a class itself declares.
    /// Step 5h: the ones that may run (the implementation, not its `@overload` signatures).
    fn own_methods(&self, class: &str, name: &str) -> Vec<&'g str> {
        self.written_methods(class, name).filter(|m| self.left_out(m).is_none()).collect()
    }

    /// Step 5h: every method of a name written in a class, run or not.
    fn written_methods<'a>(&'a self, class: &'a str, name: &str) -> impl Iterator<Item = &'g str> + 'a {
        self.methods_by_name.get(name).map_or(&[][..], Vec::as_slice).iter().copied().filter(move |m| self.kind(m) == "method" && self.container(m) == Some(class))
    }

    /// Step 5h (RD-283, RD-284): in a class without a method of the name that runs, the declarations left out
    /// that still stop the search there: `@overload` signatures (the name is bound to a function that raises),
    /// or a declaration under `TYPE_CHECKING` whose name the class body binds to something else when it runs.
    /// One under `TYPE_CHECKING` alone stops nothing: the ancestor's method runs.
    fn stopped_at(&self, class: &str, name: &str) -> Vec<&'g str> {
        let written: Vec<&'g str> = self.written_methods(class, name).collect();
        let stops = |m: &&'g str| match self.left_out(m) {
            Some(LeftOut::Overload) => true,
            Some(LeftOut::TypeChecking) => !self.runtime_bindings(m).is_empty(),
            None => false,
        };
        if written.iter().any(|m| self.left_out(m).is_none()) || !written.iter().any(stops) {
            return vec![];
        }
        written
    }

    /// Step 5h: the class binds the name to a method of its own when the code runs, a body or a signature.
    fn declares_at_runtime(&self, class: &str, name: &str) -> bool {
        self.written_methods(class, name).any(|m| self.left_out(m) != Some(LeftOut::TypeChecking))
    }

    /// Step 2.4b (DEC-43): a name along a class's linearization (after the class itself, for `super()`
    /// and an inherited `__init__`).
    fn search(&self, class: &'g str, name: &str, after: bool) -> Search<'g> {
        if !after && !self.class_facts(class).protocol {
            let own = self.own_methods(class, name);
            if !own.is_empty() {
                return Search::Found(own, class);
            }
            let stopped = self.stopped_at(class, name);
            if !stopped.is_empty() {
                return Search::LeftOut(stopped);
            }
        }
        // Step 5h: the declarations under `TYPE_CHECKING` passed on the way. With one, what the search does not
        // decide is a gap: no other rule gives an ancestor's method to a class that says it has its own.
        let mut passed: Vec<&'g str> = vec![];
        let or_left_out = |passed: Vec<&'g str>, found: Search<'g>| if passed.is_empty() { found } else { Search::LeftOut(passed) };
        let Some(mro) = self.mro(class) else {
            if !after && !self.class_facts(class).protocol {
                passed.extend(self.written_methods(class, name));
            }
            return or_left_out(passed, Search::Undecided);
        };
        for base in mro.iter().skip(usize::from(after)) {
            let c = match base {
                Base::Class(c) => *c,
                Base::Outside(_) => return Search::Outside,
                Base::Unknown => return or_left_out(passed, Search::Undecided),
            };
            let facts = self.class_facts(c);
            if facts.protocol {
                return or_left_out(passed, Search::Undecided);
            }
            let found = self.own_methods(c, name);
            if !found.is_empty() {
                // A subclass's or a base's method may have written an attribute of that name.
                let stored = !after && mro.iter().any(|b| matches!(b, Base::Class(k) if self.class_facts(k).stored.contains(name)));
                return if stored || !self.ahead_of_unknown(class, c, &mro) { or_left_out(passed, Search::Undecided) } else { Search::Found(found, c) };
            }
            let stopped = self.stopped_at(c, name);
            if !stopped.is_empty() {
                return Search::LeftOut(stopped);
            }
            // Under `TYPE_CHECKING` alone, the name the class body writes is not bound when the code runs.
            let checked: Vec<&'g str> = self.written_methods(c, name).collect();
            if (checked.is_empty() && facts.names.contains(name)) || facts.stored.contains(name) || facts.getattr {
                passed.extend(checked);
                return or_left_out(passed, Search::Undecided);
            }
            passed.extend(checked);
        }
        or_left_out(passed, Search::Nobody)
    }

    /// Step 5i: what a class does to its own names.
    fn class_writes(&self, class: &str) -> Option<Arc<ClassWrites>> {
        Some(self.file_facts(self.declared_in.get(class)?)?.classes.get(self.label(class))?.writes.clone())
    }

    /// Step 5i (RD-306): the scope of a class's body, by where it starts and ends: a nested class may end where
    /// its outer one does.
    fn class_body<'f>(&self, facts: &'f CallFacts, class: &str) -> Option<&'f NameScope> {
        let (start, end) = self.declared_span.get(class)?;
        facts.scopes.iter().filter(|s| s.class && s.end == *end && s.start >= *start).min_by_key(|s| s.start)
    }

    /// Step 5i (RD-304): the full name of what the file of `class` writes at `at`, by where it comes from:
    /// `functools.cache`, `builtins.property`. None when the bindings of the name disagree, when one is not an
    /// import, or when an `import *` may bring another.
    fn origin(&self, class: &str, written: &str, at: usize) -> Option<String> {
        let facts = self.file_facts(self.declared_in.get(class)?)?;
        let head = written.split('.').next()?;
        let mut around: Vec<&NameScope> = facts.scopes.iter().filter(|s| s.around(at)).collect();
        around.sort_by_key(|s| s.end - s.start);
        let bound = around.iter().enumerate().filter(|(i, s)| *i == 0 || !s.class).find_map(|(i, s)| s.bindings.get(head).map(|b| (i + 1 == around.len(), b)));
        let Some((module, bindings)) = bound else { return facts.stars.is_empty().then(|| format!("builtins.{written}")) };
        let full = |b: &Binding| match &b.kind {
            Bound::Import(Import::From(package, name)) => Some(format!("{package}.{name}{}", &written[head.len()..])),
            Bound::Import(Import::Module(name)) => Some(format!("{name}{}", &written[head.len()..])),
            _ => None,
        };
        let first = full(bindings.first()?)?;
        let agree = bindings.iter().all(|b| full(b).as_ref() == Some(&first));
        let hidden = module && bindings.iter().any(|b| facts.stars.iter().any(|s| *s > b.at));
        (agree && !hidden).then_some(first)
    }

    /// Step 5i (RD-304): the wrapper of a rebinding, when it is one whose call runs the method it wraps.
    fn wrapper(&self, class: &str, write: &Rebind, in_method: bool) -> Option<String> {
        let (written, called) = write.wraps.as_ref()?;
        let name = self.origin(class, written, write.at)?;
        let known = match name.as_str() {
            "functools.lru_cache" => true,
            "functools.cache" => !called,
            "builtins.property" | "builtins.staticmethod" | "builtins.classmethod" | "functools.cached_property" => !called && !in_method,
            _ => false,
        };
        known.then_some(name)
    }

    /// Step 5i (RD-300): what a name of a class is when its body ends, read in the order of the text.
    fn ends(&self, class: &str, name: &str) -> Ends<'g> {
        let own = self.own_methods(class, name);
        let mut ends = Ends { gone: true, ..Default::default() };
        let (Some(facts), Some(writes)) = (self.declared_in.get(class).and_then(|p| self.file_facts(p)), self.class_writes(class)) else {
            return Ends { gone: own.is_empty(), methods: own, ..ends };
        };
        let bindings = self.class_body(&facts, class).and_then(|s| s.bindings.get(name));
        for b in bindings.into_iter().flatten().filter(|b| !b.type_checking && !b.annotation_only) {
            let write = writes.body.get(&b.at);
            let conditional = b.conditional || write.is_some_and(|w| w.maybe);
            let method = own.iter().copied().find(|m| b.kind == Bound::Def && self.declared_span.get(m).is_some_and(|(_, end)| *end == b.end));
            // An `@overload` signature before the body that runs.
            if method.is_none() && b.kind == Bound::Def && !own.is_empty() && self.written_methods(class, name).any(|m| self.declared_span.get(m).is_some_and(|(_, end)| *end == b.end)) {
                continue;
            }
            if let Some(wrapper) = write.filter(|_| !ends.methods.is_empty()).and_then(|w| self.wrapper(class, w, false)) {
                ends.property |= !conditional && wrapper == "builtins.property";
                continue;
            }
            if write.is_some_and(|w| w.deletes) {
                match conditional {
                    true => ends.may_be_gone = true,
                    false => ends = Ends { gone: true, ..Default::default() },
                }
                continue;
            }
            if !conditional {
                ends = match write.is_some_and(|w| w.mentions) {
                    true => Ends { gone: false, may_be_gone: false, ..ends },
                    false => Ends::default(),
                };
            }
            match method {
                Some(m) => ends.methods.push(m),
                None => ends.other = true,
            }
            // `_orig = m; m = print; m = _orig`: the ones above may be back.
            if write.is_some_and(|w| w.aliased) {
                let above = own.iter().copied().filter(|m| self.declared_span.get(m).is_some_and(|(_, end)| *end <= b.at));
                ends.methods = above.collect();
            }
        }
        ends
    }

    /// Step 5i: the classes a name is looked up in, in the language's order: those of `class`, or those after
    /// `after` in its order (`super()`).
    fn classes_after(&self, class: &'g str, after: Option<&str>) -> Vec<&'g str> {
        let mro = self.mro(class).unwrap_or_else(|| vec![Base::Class(class)]);
        let from = after.and_then(|a| mro.iter().position(|b| matches!(b, Base::Class(c) if *c == a))).map_or(0, |i| i + 1);
        mro[from..].iter().filter_map(|b| if let Base::Class(c) = b { Some(*c) } else { None }).collect()
    }

    /// Step 5i: the classes the receiver looks a name up in, with `at` among them. When no class is known for the
    /// receiver, those of `at`, if the link is full. None when it is not and the class is not known.
    fn line(&self, caller: &str, occurrence: &str, at: &'g str, full: bool) -> Option<Vec<&'g str>> {
        let starts = match self.python_receiver(caller, occurrence) {
            Some(r) => vec![self.classes_after(r.class, r.parent.then_some(r.class))],
            None if !full => return None,
            None => self.receiver_types(caller, occurrence).iter().flat_map(|t| self.classes_named(t)).map(|c| self.classes_after(c, None)).collect(),
        };
        starts.into_iter().find(|l| l.contains(&at)).or_else(|| full.then(|| self.classes_after(at, None)))
    }

    /// Step 5i: the call goes through an object, and not through the class (`K.m()`, `cls.m()`) or `super()`.
    fn on_object(&self, caller: &str, occurrence: &str) -> bool {
        self.python_receiver(caller, occurrence).is_none_or(|r| !r.parent && !r.named) && self.cls_class(caller, occurrence).is_none()
    }

    /// Step 5i (RD-283, RD-299, RD-314, RD-318): the methods that may run, from the class `at` on: a class whose
    /// name may be unbound (`del m`; a `def m` only under a condition) lets the next one answer.
    fn may_run(&self, line: &[&'g str], at: &str, name: &str) -> Vec<&'g str> {
        let mut run = vec![];
        for class in line.iter().skip_while(|c| **c != at) {
            let ends = self.ends(class, name);
            run.extend(ends.methods.iter().copied());
            if !ends.passes() {
                break;
            }
        }
        run
    }

    /// Step 5i (RD-300, RD-304, RD-305): whether `name`, looked up in the classes of `line`, is still `target` when
    /// the call runs, in the body of its class and on the object.
    fn kept(&self, line: &[&'g str], object: bool, target: &'g str, name: &str) -> Kept<'g> {
        let Some(at) = self.container(target) else { return Kept::Yes };
        let (ends, run) = (self.ends(at, name), self.may_run(line, at, name));
        if !ends.methods.contains(&target) {
            return Kept::Never(run);
        }
        if ends.other || ends.may_be_gone || run.len() > 1 {
            return Kept::May(run);
        }
        let property = self.keeps_property(at, target, &ends);
        let stored = |class: &&'g str| {
            let writes = self.class_writes(class)?;
            Some(writes.stores.get(name)?.iter().any(|w| w.through_class || object && !property && self.wrapper(class, w, true).is_none()))
        };
        if line.iter().any(|c| stored(c).unwrap_or(false)) || object && self.fields_hide(line, name, property) || self.slotted(line, at, name) {
            return Kept::May(run);
        }
        Kept::Yes
    }

    fn keeps_property(&self, at: &str, target: &str, ends: &Ends) -> bool {
        ends.property
            || self.method_facts(target).property && self.declared_span.get(target).and_then(|(start, _)| self.origin(at, "property", *start)).as_deref() == Some("builtins.property")
    }

    /// Step 5i (RD-322): the bodies that may run when a class of `line` only annotates `name` and a subclass of the
    /// receiver's binds it, or writes the field on its objects. The chain does not decide there, so `dispatch` was
    /// not asked. None: nothing below changes it.
    fn below(&self, class: &'g str, object: bool, target: &'g str, name: &str) -> Option<Vec<&'g str>> {
        let (at, line) = (self.container(target)?, self.classes_after(class, None));
        if !line.contains(&at) || !line.iter().any(|c| self.class_writes(c).is_some_and(|w| w.annotated.contains_key(name))) {
            return None;
        }
        let property = self.keeps_property(at, target, &self.ends(at, name));
        let hides = |s: &&'g str| {
            let line = self.classes_after(s, None);
            object && self.fields_hide(&line, name, property) || self.slotted(&line, at, name)
        };
        self.dispatch(class, name, &[target]).or_else(|| self.subclasses(class).iter().any(hides).then(|| vec![target]))
    }

    /// Step 5i (RD-322): a slot with the name, in the class `at` or before it: `__slots__ = ("m",)`, or a field of a
    /// `dataclass(slots=True)`, its own or of a `dataclass` above it. It hides the method by every receiver.
    fn slotted(&self, line: &[&'g str], at: &str, name: &str) -> bool {
        let field = |c: &'g str| {
            self.dataclass(c).is_some() && self.class_writes(c).is_some_and(|w| w.annotated.get(name).into_iter().flatten().any(|f| !self.annotated_as(c, f, &CLASS_VAR) && !self.annotated_as(c, f, &INIT_VAR)))
        };
        let until = line.iter().position(|c| *c == at).map_or(line.len(), |i| i + 1);
        line[..until].iter().any(|c| {
            self.class_writes(c).is_some_and(|w| w.slots.contains(name) || w.decorators.iter().any(|d| d.slots && self.is_dataclass(c, d)) && self.classes_after(c, None).into_iter().any(field))
        })
    }

    /// Step 5i: whether the annotation of a field is one of these, by where its name comes from.
    fn annotated_as(&self, class: &str, field: &Field, of: &[&str]) -> bool {
        field.annotation.as_ref().and_then(|a| self.origin(class, a, field.at)).is_some_and(|o| of.contains(&o.as_str()))
    }

    /// Step 5i: whether a class of `line` annotates a field with the name that hides the method on the receiver.
    fn fields_hide(&self, line: &[&'g str], name: &str, property: bool) -> bool {
        line.iter().any(|c| self.field_hides(line, c, name, property))
    }

    /// Step 5i (RD-305, RD-317, RD-321, RD-322): whether a name `class` annotates (`m: T`) may be written on an object of
    /// the first class of `line`: by the `__init__` that runs for it, of a `dataclass` of Python, or by something the
    /// rule does not read.
    fn field_hides(&self, line: &[&'g str], class: &'g str, name: &str, property: bool) -> bool {
        let Some(writes) = self.class_writes(class) else { return false };
        writes.annotated.get(name).into_iter().flatten().any(|f| {
            if self.annotated_as(class, f, &CLASS_VAR) {
                return false;
            }
            let below = || line.iter().filter(|c| self.mro(c).is_some_and(|m| m.contains(&Base::Class(class))));
            let decorated = |c: &&'g str| self.class_writes(c).is_none_or(|w| w.decorators.iter().any(|d| !self.is_dataclass(c, d)));
            if self.built_outside(class) || line.first().is_none_or(|receiver| self.built_outside(receiver)) || below().any(|c| decorated(c)) {
                return true;
            }
            let unset = f.call.as_ref().is_some_and(|c| c.init_false && !c.factory && !c.open && self.origin(class, &c.written, f.at).as_deref() == Some("dataclasses.field"));
            if property || unset || self.annotated_as(class, f, &INIT_VAR) {
                return false;
            }
            // A `dataclass` writes the fields of the `dataclass`es above it too; the first `__init__` one makes runs.
            let runs = line.iter().find(|c| self.dataclass(c) == Some(true));
            self.dataclass(class).is_some_and(|init| init || below().any(|c| Some(c) == runs))
        })
    }

    /// Step 5i: a class decorated with the `dataclass` of Python, by where the name comes from: whether that makes
    /// an `__init__`.
    fn dataclass(&self, class: &str) -> Option<bool> {
        self.class_writes(class)?.decorators.iter().find(|d| self.is_dataclass(class, d)).map(|d| !d.no_init)
    }

    fn is_dataclass(&self, class: &str, decorator: &ClassDecorator) -> bool {
        decorator.written.as_ref().and_then(|w| self.origin(class, w, decorator.at)).as_deref() == Some("dataclasses.dataclass")
    }

    /// Step 5i (RD-305): a class whose objects something the rule does not read may build: a decorator (other than
    /// the `dataclass` of Python), a metaclass, or a base from outside. `Generic`, `Protocol` and `ABC` do not count.
    fn built_outside(&self, class: &'g str) -> bool {
        let plain = |base: &str| matches!(base, "typing.Generic" | "typing_extensions.Generic" | "typing.Protocol" | "typing_extensions.Protocol" | "abc.ABC");
        let Some(mro) = self.mro(class) else { return true };
        self.class_writes(class).is_none_or(|w| w.decorators.iter().any(|d| !self.is_dataclass(class, d)))
            || mro.iter().any(|b| match b {
                Base::Class(c) => self.class_writes(c).is_none_or(|w| w.metaclass),
                Base::Outside(base) => !plain(base),
                Base::Unknown => true,
            })
    }

    /// Step 5i (RD-307): a binding of a class's body after which the method of a base may still run: the value reads
    /// it (`m = cache(Base.m)`), or it is a field of a `dataclass` that leaves no attribute in the class: seen
    /// through the class, or on an object whose `__init__` does not write it either.
    fn may_leave(&self, caller: &str, occurrence: &str, class: &str, name: &str, at: usize) -> bool {
        let Some(writes) = self.class_writes(class) else { return false };
        if writes.body.get(&at).is_some_and(|w| w.mentions || w.deletes || w.maybe) {
            return true;
        }
        let call = writes.annotated.get(name).into_iter().flatten().find(|f| f.at == at).and_then(|f| f.call.as_ref());
        call.is_some_and(|c| {
            (c.open || !c.default && (c.init_false && !c.factory || !self.on_object(caller, occurrence)))
                && self.origin(class, &c.written, at).as_deref() == Some("dataclasses.field")
                && self.dataclass(class).is_some()
        })
    }

    /// Step 5i (RD-318): with the `m` of `at` deleted, `next` is what runs, for the receiver's class and each
    /// subclass of it, and it passes the same check.
    fn surely_next(&self, caller: &str, occurrence: &str, line: &[&'g str], at: &'g str, next: &'g str, name: &str) -> bool {
        let (Some(receiver), Some(to)) = (self.python_receiver(caller, occurrence), self.container(next)) else { return false };
        let below = if receiver.named || receiver.exact { &[][..] } else { self.subclasses(receiver.class) };
        let known = |c: &'g str| self.mro(c).is_some_and(|m| !m.contains(&Base::Unknown));
        let ends = self.ends(at, name);
        ends.methods.is_empty()
            && !ends.other
            && std::iter::once(receiver.class).chain(below.iter().copied()).all(|c| known(c) && self.continues_to(c, at, name, to))
            && matches!(self.kept(line, self.on_object(caller, occurrence), next, name), Kept::Yes)
    }

    /// Step 2.4b: the linearization of every Python class of the project, and the subclasses of each.
    fn hierarchy(&self) -> &Hierarchy<'g> {
        self.hierarchy.get_or_init(|| {
            let mut h = Hierarchy::default();
            for class in self.classes_by_name.values().flatten().copied().filter(|c| self.graph.nodes[*c].language == "python" && self.left_out(c).is_none()) {
                let mro = self.mro(class);
                for base in mro.iter().flatten().skip(1) {
                    if let Base::Class(b) = base {
                        h.subclasses.entry(b).or_default().push(class);
                    }
                }
                h.mro.insert(class, mro);
            }
            h
        })
    }

    fn subclasses(&self, class: &str) -> &[&'g str] {
        self.hierarchy().subclasses.get(class).map_or(&[], Vec::as_slice)
    }

    /// Step 2.3a: a class without a base, `__getattr__` or `Protocol` rules a candidate out.
    fn baseless(&self, class: &str) -> bool {
        let facts = self.class_facts(class);
        !facts.based && !facts.getattr && !facts.protocol
    }

    /// Step 2.4b (DEC-43, changes the DEC-39): a subclass of the project may bring the method (a mixin).
    fn subclass_reaches(&self, class: &str, method: &str) -> bool {
        let owner = self.container(method);
        self.subclasses(class).iter().any(|s| match self.hierarchy().mro.get(s) {
            Some(Some(mro)) => mro.iter().any(|b| matches!(b, Base::Unknown) || matches!(b, Base::Class(c) if Some(*c) == owner)),
            _ => true,
        })
    }

    /// Step 2.4b (DEC-43): the classes whose method may answer: the receiver's chain and that of its
    /// subclasses; in a `super()`, only what comes after the class. None when one of them may bring
    /// methods the rule does not see.
    fn chain_classes(&self, receiver: &PyReceiver<'g>, name: &str) -> Option<BTreeSet<&'g str>> {
        let mut out = BTreeSet::new();
        // Step 2.4d-0: the class by its name never goes down.
        let below = if receiver.named { &[][..] } else { self.subclasses(receiver.class) };
        for start in std::iter::once(receiver.class).chain(below.iter().copied()) {
            let mro = self.mro(start)?;
            let from = if receiver.parent { mro.iter().position(|b| *b == Base::Class(receiver.class))? + 1 } else { 0 };
            for base in &mro[from..] {
                match base {
                    Base::Class(c) => {
                        out.insert(*c);
                    }
                    Base::Outside(_) => {}
                    Base::Unknown => return None,
                }
            }
        }
        let opens = |c: &&str| {
            let f = self.class_facts(c);
            f.dynamic || f.protocol || f.names.contains(name) || (!receiver.parent && (f.getattr || f.stored.contains(name)))
        };
        (!out.iter().any(opens)).then_some(out)
    }

    /// Step 2.4b (DEC-43): what the receiver's static class says of a call, by its chain of bases.
    fn chain(&self, caller: &str, occurrence: &str, module: bool) -> Chain<'g> {
        if module {
            return Chain::Unknown;
        }
        let Some(receiver) = self.python_receiver(caller, occurrence) else { return Chain::Unknown };
        let Some((_, name)) = call_parts(self.label(occurrence)) else { return Chain::Unknown };
        let class = receiver.class;
        match self.search(class, &name, receiver.parent) {
            // Step 2.4d-0: the class binds the name to something else too: what applied before applies.
            Search::Found(_, at) if receiver.named && self.class_facts(at).names.contains(&name) => Chain::Unknown,
            Search::Undecided if receiver.named => Chain::Unknown,
            Search::Found(found, at) => {
                // `super()` decides only if every subclass goes on to the same method.
                if receiver.parent && self.subclasses(class).iter().any(|s| !self.continues_to(s, class, &name, at)) {
                    return self.left_by_chain(&receiver, occurrence, &name);
                }
                // Subclasses that override it: the object's body runs (DEC-43 and DEC-44).
                if !receiver.parent && !receiver.exact {
                    if let Some(bodies) = self.dispatch(class, &name, &found) {
                        return Chain::Overrides(bodies);
                    }
                }
                Chain::Methods(found)
            }
            // Step 5h: nothing here runs; a subclass of the project may have a body (an abstract `@overload`).
            Search::LeftOut(stopped) => match (!receiver.parent && !receiver.exact).then(|| self.dispatch(class, &name, &[])).flatten() {
                Some(bodies) if !bodies.is_empty() => Chain::Overrides(bodies),
                _ => Chain::LeftOut(stopped),
            },
            _ => self.left_by_chain(&receiver, occurrence, &name),
        }
    }

    /// Steps 2.4b and 2.4c (DEC-43, DEC-44): a method that does not run by itself: `@abstractmethod`, or an
    /// empty body without a concrete one above it, along the order of the class that declares it. Over
    /// a concrete body, an empty one is an override like any other, and it runs.
    fn abstract_method(&self, method: &'g str, name: &str) -> bool {
        let facts = self.method_facts(method);
        if facts.is_abstract || !facts.is_empty {
            return facts.is_abstract;
        }
        let Some((class, _)) = self.container(method).and_then(|c| self.graph.nodes.get_key_value(c)) else { return true };
        let concrete = |c: &str| self.own_methods(c, name).iter().any(|m| { let f = self.method_facts(m); !f.is_abstract && !f.is_empty });
        !self.mro(class).iter().flatten().skip(1).any(|b| matches!(b, Base::Class(c) if concrete(c)))
    }

    /// Step 2.4c: the static type's method, left out of the `bodies` of a dispatched call because it is
    /// abstract (it does not run).
    pub fn abstract_left_out(&self, caller: &str, occurrence: &str, bodies: &[&str]) -> Option<&'g str> {
        let receiver = self.python_receiver(caller, occurrence)?;
        let (_, name) = call_parts(self.label(occurrence))?;
        match self.search(receiver.class, &name, receiver.parent) {
            // Step 5i (RD-318): not one that a `del` left out.
            Search::Found(found, _) if found.len() == 1 && !bodies.contains(&found[0]) && self.abstract_method(found[0], &name) => Some(found[0]),
            _ => None,
        }
    }

    /// Step 2.4c (DEC-44): the bodies that may run for a receiver of static type `class`, when a subclass
    /// of the project has another one: the method found (not an abstract one) and, of each subclass,
    /// the method its own linearization reaches. A subclass that binds the name to something else has
    /// a body the rule does not know: no single link either. A base from outside, before the class in
    /// a subclass, does not count by itself; the search goes on past it (step 5i, RD-319). A base the rule cannot
    /// name, before the class, may bring the method. None: the method found is the only one.
    fn dispatch(&self, class: &'g str, name: &str, found: &[&'g str]) -> Option<Vec<&'g str>> {
        // `__m` is private to the class that writes it: no subclass overrides it.
        if name.starts_with("__") && !name.ends_with("__") {
            return None;
        }
        // Step 5i (RD-314, RD-318): in the place of the one method found, the ones that may run from it on.
        let mine: Vec<&'g str> = match found {
            [one] => self.container(one).map_or(vec![], |at| self.may_run(&self.classes_after(class, None), at, name)),
            _ => found.to_vec(),
        };
        let own: BTreeSet<&str> = self.mro(class).iter().flatten().filter_map(|b| if let Base::Class(c) = b { Some(*c) } else { None }).collect();
        let (mut bodies, mut hidden): (Vec<&'g str>, bool) = (vec![], false);
        for subclass in self.subclasses(class) {
            let Some(mro) = self.mro(subclass) else { continue };
            // An attribute that the subclass, or a base only it has, writes.
            hidden |= mro.iter().any(|b| matches!(b, Base::Class(c) if !own.contains(c) && self.class_writes(c).is_some_and(|w| w.stores.contains_key(name))));
            for base in &mro {
                let c = match base {
                    Base::Class(c) => *c,
                    Base::Outside(_) => continue,
                    Base::Unknown => {
                        hidden = true;
                        continue;
                    }
                };
                // Step 5h: a subclass with only what does not run: the method found is not what it runs.
                if !self.stopped_at(c, name).is_empty() {
                    hidden = true;
                    break;
                }
                let ends = self.ends(c, name);
                hidden |= !own.contains(c) && (ends.other || self.class_writes(c).is_some_and(|w| w.annotated.contains_key(name) || w.slots.contains(name)));
                bodies.extend(ends.methods.iter().copied().filter(|m| !mine.contains(m) && !self.abstract_method(m, name)));
                if !ends.passes() {
                    break;
                }
            }
        }
        if bodies.is_empty() && !hidden {
            return None;
        }
        let mut all: Vec<&'g str> = if bodies.is_empty() { mine } else { mine.into_iter().filter(|m| !self.abstract_method(m, name)).collect() };
        for body in bodies {
            if !all.contains(&body) {
                all.push(body);
            }
        }
        (!all.is_empty()).then_some(all)
    }

    /// Step 2.4b: in the linearization of `subclass`, the first class after `class` that has the name
    /// is `at`, before any base from outside.
    fn continues_to(&self, subclass: &'g str, class: &str, name: &str, at: &str) -> bool {
        let Some(mro) = self.mro(subclass) else { return false };
        let Some(start) = mro.iter().position(|b| matches!(b, Base::Class(c) if *c == class)) else { return false };
        for base in &mro[start + 1..] {
            let Base::Class(c) = base else { return false };
            if *c == at {
                return true;
            }
            let facts = self.class_facts(c);
            if self.declares_at_runtime(c, name) || facts.names.contains(name) || facts.getattr {
                return false;
            }
        }
        false
    }

    /// Step 2.4b: a method of a class outside the chain is never the target. Without a base nothing else
    /// brings it, and the step 2.3a's rule stays.
    fn left_by_chain(&self, receiver: &PyReceiver<'g>, occurrence: &str, name: &str) -> Chain<'g> {
        let declared = self.methods_by_name.get(name).map_or(&[][..], Vec::as_slice);
        let written: Vec<&'g str> = match self.graph.nodes[occurrence].ambiguous_candidates {
            Some(_) => declared.iter().copied().filter(|m| self.graph.nodes[*m].language == "python").collect(),
            None => self.running(occurrence).iter().map(|e| e.to.as_str()).filter(|t| self.kind(t) == "method").collect(),
        };
        // Step 5h: the ones that never run are no candidate; asked last, for it reads their files.
        if !written.iter().any(|m| self.left_out(m).is_none()) {
            return Chain::Unknown;
        }
        let left: BTreeSet<&'g str> = match self.chain_classes(receiver, name) {
            Some(classes) => written.into_iter().filter(|m| self.container(m).is_some_and(|c| classes.contains(c))).collect(),
            None if !receiver.parent && !receiver.named && self.baseless(receiver.class) => written.into_iter().filter(|m| self.subclass_reaches(receiver.class, m)).collect(),
            None => return Chain::Unknown,
        };
        let left: BTreeSet<&'g str> = left.into_iter().filter(|m| self.left_out(m).is_none()).collect();
        if left.is_empty() {
            return Chain::Nobody;
        }
        Chain::Only(left)
    }

    /// Step 2.4a: the graph's own copy of a source path.
    fn path_ref(&self, path: &str) -> Option<&'g str> {
        self.paths.get(path).copied()
    }

    /// Step 2.4a (DEC-42): what the caller's scope says a plain call's name is (Python `f()`;
    /// Rust `f()`, `super::f()`, `m::f()`). Read from the file, as the language binds names.
    fn scoped(&self, caller: &str, occurrence: &str) -> Scoped<'g> {
        if self.kind(occurrence) != "call_observed" {
            return Scoped::Undecided;
        }
        let Some(evidence) = self.call_evidence.get(occurrence) else { return Scoped::Undecided };
        let text = self.label(occurrence);
        match self.graph.nodes[caller].language.as_str() {
            "python" if !text.is_empty() && text.chars().all(|c| c.is_alphanumeric() || c == '_') => {
                self.python_name(&evidence.path, evidence.start_byte, text, 0)
            }
            "rust" => self.rust_scoped(caller, &evidence.path, evidence.start_byte, text),
            _ => Scoped::Undecided,
        }
    }

    /// Step 2.4a (Python): what `name`, written at `at` in `path`, is bound to. The innermost scope
    /// that binds it decides (a class body is not seen from the functions inside it); a binding
    /// under `TYPE_CHECKING` does not exist when the code runs; at the module's own level (or a
    /// class body in it) the code runs in order, so only what is bound before counts. Bindings of
    /// which one may not run (`if`, `try`, loops) must agree; otherwise the last one counts (the
    /// implementation after its `@overload`s). No scope binds it: a builtin goes out of the project, any
    /// other name is nothing (step 5d, RD-197).
    fn python_name(&self, path: &str, at: usize, name: &str, depth: usize) -> Scoped<'g> {
        if depth > 3 {
            return Scoped::Undecided;
        }
        let Some(facts) = self.file_facts(path) else { return Scoped::Undecided };
        let mut scopes: Vec<&NameScope> = facts.scopes.iter().filter(|s| s.around(at)).collect();
        scopes.sort_by_key(|s| s.end - s.start);
        let outermost = scopes.len().saturating_sub(1);
        let mut global = false;
        for (i, s) in scopes.iter().enumerate() {
            if (i > 0 && s.class) || (global && i < outermost) {
                continue;
            }
            // `global name`: the module's, whatever an enclosing function binds.
            if i < outermost && s.globals.contains(name) {
                global = true;
                continue;
            }
            if let Some(all) = s.bindings.get(name) {
                let in_order = i == outermost && scopes[..i].iter().all(|s| s.class);
                let live: Vec<&Binding> = all.iter().filter(|b| !b.type_checking && !(in_order && b.at >= at)).collect();
                if live.is_empty() {
                    if all.iter().all(|b| b.type_checking) {
                        return Scoped::Undecided;
                    }
                    continue;
                }
                return self.python_bindings(path, name, &live, true, depth);
            }
            if s.star {
                return Scoped::Undecided;
            }
        }
        // Step 5d (RD-197): out of the project only a builtin; a name that is not one is no fact.
        if PYTHON_BUILTINS.contains(&name) {
            Scoped::Outside(librarian_core::catalog::Basis::Scope)
        } else {
            Scoped::Nothing
        }
    }

    /// Step 2.4a: what the live bindings of a name say. `own`: they are the caller's own scope's
    /// (a variable there is a variable; one reached through an import may hold anything).
    fn python_bindings(&self, path: &str, name: &str, live: &[&Binding], own: bool, depth: usize) -> Scoped<'g> {
        // Step 5h (RD-233, item 3): the `@overload` signatures leave; with nothing else, none runs (RD-284).
        let (signatures, live): (Vec<&Binding>, Vec<&Binding>) = match self.file_facts(path) {
            Some(facts) if !facts.overloads.is_empty() => live.iter().partition(|b| b.kind == Bound::Def && facts.overloads.contains(&(b.end, name.to_owned()))),
            _ => (vec![], live.to_vec()),
        };
        if live.is_empty() && !signatures.is_empty() {
            let found = signatures.iter().filter_map(|b| match self.python_bound(path, name, b, own, depth) {
                Scoped::Target(t, _) => Some(t),
                _ => None,
            });
            return Scoped::LeftOut(found.collect());
        }
        let outcomes: Vec<Scoped<'g>> = live.iter().map(|b| self.python_bound(path, name, b, own, depth)).collect();
        if live.iter().any(|b| b.conditional) && outcomes.iter().any(|o| *o != outcomes[0]) {
            return Scoped::Undecided;
        }
        outcomes.last().cloned().unwrap_or(Scoped::Undecided)
    }

    /// Step 2.4a: what one binding binds a name to.
    fn python_bound(&self, path: &str, name: &str, binding: &Binding, own: bool, depth: usize) -> Scoped<'g> {
        match &binding.kind {
            Bound::Def => {
                let Some(file) = self.path_ref(path) else { return Scoped::Undecided };
                let found = self.declared_end.get(&(file, binding.end)).and_then(|ids| ids.iter().copied().find(|id| self.label(id).rsplit('.').next() == Some(name)));
                found.map_or(Scoped::Undecided, |id| Scoped::Target(id, How::Scope))
            }
            Bound::Import(Import::From(package, imported)) => self.python_from(path, package, imported, depth),
            // A module called (`import m; m()`): not a declaration.
            Bound::Import(Import::Module(_)) => Scoped::Undecided,
            Bound::Local if own => Scoped::Nothing,
            Bound::Local => Scoped::Undecided,
            Bound::Alias(value) => self.python_alias(path, binding.at, value, depth),
        }
    }

    /// Step 2.4a: `from package import name`: the name as that module binds it (a `def` there, or
    /// what it imports in turn, up to three steps). From outside the project: nothing in it.
    fn python_from(&self, path: &str, package: &str, name: &str, depth: usize) -> Scoped<'g> {
        let submodule = format!("{package}{}{name}", if package.ends_with('.') { "" } else { "." });
        if self.module_file(path, &submodule).is_some() {
            return Scoped::Undecided;
        }
        match self.module_file(path, package) {
            Some(file) => match self.python_in_module(&file, name, depth + 1) {
                Scoped::Target(t, _) => Scoped::Target(t, How::Import),
                other => other,
            },
            None if self.project_module(path, package) => Scoped::Undecided,
            None => Scoped::Outside(librarian_core::catalog::Basis::Import),
        }
    }

    /// Step 2.4a: what a module of the project binds `name` to at its top level, once loaded.
    fn python_in_module(&self, file: &str, name: &str, depth: usize) -> Scoped<'g> {
        if depth > 3 {
            return Scoped::Undecided;
        }
        let Some(facts) = self.file_facts(file) else { return Scoped::Undecided };
        let Some(module) = facts.scopes.iter().max_by_key(|s| s.end - s.start) else { return Scoped::Undecided };
        let Some(all) = module.bindings.get(name) else { return Scoped::Undecided };
        let live: Vec<&Binding> = all.iter().filter(|b| !b.type_checking).collect();
        // Step 5h (RD-296): the module declares the name only under `TYPE_CHECKING`, and what binds it when the
        // code runs, if anything, is a value: the import names that declaration, never another file's of the
        // same name. Another import, an alias or an `import *` may still bring one that runs.
        if !module.star && live.iter().all(|b| b.kind == Bound::Local) {
            let checked = all.iter().filter(|b| b.type_checking).filter_map(|b| match self.python_bound(file, name, b, false, depth) {
                Scoped::Target(t, _) if b.kind == Bound::Def => Some(t),
                _ => None,
            });
            let checked: Vec<&'g str> = checked.collect();
            if !checked.is_empty() {
                return Scoped::LeftOut(checked);
            }
        }
        if live.is_empty() {
            return Scoped::Undecided;
        }
        self.python_bindings(file, name, &live, false, depth)
    }

    /// Step 2.4a (N8): `X = value` names what `value` names where it is written: `Name` by the same
    /// rule, `m.Name` in the module `m` of the project.
    fn python_alias(&self, path: &str, at: usize, value: &str, depth: usize) -> Scoped<'g> {
        if depth >= 3 {
            return Scoped::Undecided;
        }
        let Some((module, last)) = value.rsplit_once('.') else { return self.python_name(path, at, value, depth + 1) };
        let Some(facts) = self.file_facts(path) else { return Scoped::Undecided };
        let head = module.split('.').next().unwrap_or_default();
        let dotted = match self.bound(&facts, at, head) {
            Some(Some(Import::Module(m))) if module == head || module.starts_with(&format!("{head}.")) => format!("{m}{}", &module[head.len()..]),
            Some(Some(Import::From(p, n))) if module == head => format!("{p}{}{n}", if p.ends_with('.') { "" } else { "." }),
            _ => return Scoped::Undecided,
        };
        match self.module_file(path, &dotted) {
            Some(file) => match self.python_in_module(&file, last, depth + 1) {
                Scoped::Target(t, _) => Scoped::Target(t, How::Import),
                other => other,
            },
            None if self.project_module(path, &dotted) => Scoped::Undecided,
            None => Scoped::Outside(librarian_core::catalog::Basis::Import),
        }
    }

    /// Step 2.4a (N8): the class a name written at `at` names through an alias (`from p import C as
    /// D`, `D = C`, `D: TypeAlias = C`).
    fn python_alias_class(&self, path: &str, at: usize, text: &str) -> Option<&'g str> {
        match self.python_name(path, at, text, 0) {
            Scoped::Target(t, _) if self.kind(t) == "class" => Some(t),
            _ => None,
        }
    }

    /// Step 2.4a (Rust): a plain call or a module path, by the caller's scope: a variable of an
    /// enclosing function (a closure, a function value: not decided); then, for each block around the
    /// call from the innermost, and for the caller's module last, its items, its `use` and its
    /// `use ..::*`. Only what is around the call is seen.
    fn rust_scoped(&self, caller: &str, path: &'g str, at: usize, text: &str) -> Scoped<'g> {
        let segments: Vec<String> = text.split("::").map(|s| s.trim().to_owned()).collect();
        let Some(facts) = self.file_facts(path) else { return Scoped::Undecided };
        let module_node = self.rust_module_of(caller);
        let Some(here) = self.rust_module_segments(path, module_node) else { return Scoped::Undecided };
        let Some(module) = self.rust_facts_module(&facts, module_node) else { return Scoped::Undecided };
        if segments.len() == 1 {
            let name = segments[0].as_str();
            if name.is_empty() || name == "Self" {
                return Scoped::Undecided;
            }
            let mut c = Some(caller);
            while let Some(f) = c.filter(|f| self.kind(f) != "module") {
                if self.declared_span.get(f).is_some_and(|span| facts.variables.get(span).is_some_and(|v| v.contains(name))) {
                    return Scoped::Undecided;
                }
                c = self.container(f);
            }
            for block in rust_blocks(&facts, module, at) {
                let item = block.items.iter().filter_map(|span| self.declared_by_span.get(&(path, *span)).copied()).find(|id| last_segment(self.label(id)) == name);
                if let Some(id) = item {
                    return Scoped::Target(id, How::Scope);
                }
                if let Some(found) = self.rust_bound(path, &here, block, name) {
                    return found;
                }
            }
            if let Some(ids) = self.rust_items.get(&(path, module_node, name.to_owned())) {
                return Scoped::Target(ids[0], How::Scope);
            }
            // Step 5d (RD-197): out of the project only a name of the prelude; any other is no fact.
            return self.rust_bound(path, &here, module, name).unwrap_or(if RUST_PRELUDE.contains(&name) {
                Scoped::Outside(librarian_core::catalog::Basis::Scope)
            } else {
                Scoped::Nothing
            });
        }
        // A module path: `super::f`, `m::f` (`m` a module of the project, or bound by a `use`).
        // `T::f` is the type's rule.
        if !segments[0].starts_with(|c: char| c.is_lowercase()) {
            return Scoped::Undecided;
        }
        let (name, mut module_path) = (segments[segments.len() - 1].clone(), segments[..segments.len() - 1].to_vec());
        let bound = rust_blocks(&facts, module, at).into_iter().chain([module]).find_map(|m| m.uses.get(&module_path[0]));
        if let Some(bound) = bound {
            module_path = bound.iter().cloned().chain(module_path[1..].iter().cloned()).collect();
        }
        match self.rust_module(path, &here, &module_path) {
            RustPlace::Project(file, node, segs) => match self.rust_in_module(file, node, &segs, &name, 0) {
                Scoped::Target(t, _) => Scoped::Target(t, How::Import),
                _ => Scoped::Undecided,
            },
            _ => Scoped::Undecided,
        }
    }

    /// Step 2.4a (Rust): what the `use` items of a module or a block bind a name to: the explicit one,
    /// then the globs. None when they bind nothing.
    fn rust_bound(&self, path: &str, here: &[String], module: &RustModule, name: &str) -> Option<Scoped<'g>> {
        if let Some(target) = module.uses.get(name) {
            return Some(self.rust_use(path, here, target, 0));
        }
        let (mut found, mut outside) = (vec![], false);
        for glob in &module.globs {
            match self.rust_module(path, here, glob) {
                RustPlace::Project(file, node, segs) => {
                    if let Scoped::Target(t, _) = self.rust_in_module(file, node, &segs, name, 0) {
                        if !found.contains(&t) {
                            found.push(t);
                        }
                    }
                }
                RustPlace::Outside => outside = true,
                RustPlace::Unknown => return Some(Scoped::Undecided),
            }
        }
        match found.len() {
            1 => Some(Scoped::Target(found[0], How::Import)),
            0 if !outside => None,
            _ => Some(Scoped::Undecided),
        }
    }

    /// Step 2.4a (Rust): an item a `use` names: from outside the crate, nothing of the project.
    fn rust_use(&self, path: &str, here: &[String], target: &[String], hops: usize) -> Scoped<'g> {
        let Some((name, module_path)) = target.split_last() else { return Scoped::Undecided };
        match self.rust_module(path, here, module_path) {
            RustPlace::Project(file, node, segs) => match self.rust_in_module(file, node, &segs, name, hops + 1) {
                Scoped::Target(t, _) => Scoped::Target(t, How::Import),
                _ => Scoped::Undecided,
            },
            RustPlace::Outside => Scoped::Outside(librarian_core::catalog::Basis::Import),
            RustPlace::Unknown => Scoped::Undecided,
        }
    }

    /// Step 2.4a (Rust): an item of a module, or one its `use` brings (a re-export), up to three
    /// steps.
    fn rust_in_module(&self, file: &'g str, node: Option<&'g str>, segs: &[String], name: &str, hops: usize) -> Scoped<'g> {
        if let Some(ids) = self.rust_items.get(&(file, node, name.to_owned())) {
            return Scoped::Target(ids[0], How::Scope);
        }
        if hops >= 3 {
            return Scoped::Undecided;
        }
        let Some(facts) = self.file_facts(file) else { return Scoped::Undecided };
        let Some(module) = self.rust_facts_module(&facts, node) else { return Scoped::Undecided };
        match module.uses.get(name) {
            Some(target) => self.rust_use(file, segs, target, hops),
            None => Scoped::Undecided,
        }
    }

    /// Step 2.4a (Rust): the nearest `mod {}` that contains a declaration; none at a file's top.
    fn rust_module_of(&self, id: &str) -> Option<&'g str> {
        let mut at = self.container(id);
        while let Some(c) = at {
            if self.kind(c) == "module" {
                return Some(c);
            }
            at = self.container(c);
        }
        None
    }

    /// Step 2.4a (Rust): the facts of a module: the file's own, or the `mod {}` with the node's span.
    fn rust_facts_module<'f>(&self, facts: &'f CallFacts, node: Option<&str>) -> Option<&'f RustModule> {
        match node {
            None => facts.modules.first(),
            Some(n) => {
                let span = *self.declared_span.get(n)?;
                facts.modules.iter().skip(1).find(|m| (m.start, m.end) == span)
            }
        }
    }

    /// Step 2.4a (Rust): the crate a file belongs to: the folder that holds `src/`, and its root
    /// file (`src/lib.rs`, `src/main.rs`, or the binary's own file under `src/bin/`).
    fn rust_crate(&self, path: &str) -> Option<(String, String)> {
        let at = path.rfind("src/")?;
        let dir = path[..at + 4].to_owned();
        if path[dir.len()..].starts_with("bin/") {
            return Some((dir, path.to_owned()));
        }
        let root = ["lib.rs", "main.rs"].iter().map(|f| format!("{dir}{f}")).find(|f| self.paths.contains(f.as_str()))?;
        Some((dir, root))
    }

    /// Step 2.4a (Rust): a module's path from its crate's root: the file's (`src/a/b.rs` is `a::b`)
    /// and the `mod {}` around it.
    fn rust_module_segments(&self, path: &str, node: Option<&str>) -> Option<Vec<String>> {
        let (dir, root) = self.rust_crate(path)?;
        let mut segs: Vec<String> = vec![];
        if path != root {
            segs = path[dir.len()..].trim_end_matches(".rs").split('/').map(str::to_owned).collect();
            if segs.last().is_some_and(|s| s == "mod") {
                segs.pop();
            }
        }
        let mut inline = vec![];
        let mut at = node;
        while let Some(m) = at {
            inline.push(last_segment(self.label(m)));
            at = self.rust_module_of(m);
        }
        inline.reverse();
        segs.extend(inline);
        Some(segs)
    }

    /// Step 2.4a (Rust): where a `use` path's module is: in the project (its file, its `mod {}` and
    /// its path), outside the crate, or a path of the crate that names no module (a type, a
    /// variant, a module written with `#[path]`).
    ///
    /// The limit of step 5e (RD-201, RD-210): it knows only the crate of the path and, from a binary, the
    /// library of the same package. A `use` of another crate of the workspace (`librarian_core::…`) is
    /// "from outside" even when that crate was analysed: in the Librarian's own workspace, 48 calls go out
    /// of the project as full links, false ones. The step of the second Rust project ties each crate's
    /// name to its folder.
    fn rust_module(&self, path: &str, here: &[String], target: &[String]) -> RustPlace<'g> {
        let Some((dir, root)) = self.rust_crate(path) else { return RustPlace::Unknown };
        let mut base: Vec<String> = match target.first().map(String::as_str) {
            Some("crate") => target[1..].to_vec(),
            Some("self") => here.iter().chain(&target[1..]).cloned().collect(),
            Some("super") => {
                let supers = target.iter().take_while(|s| *s == "super").count();
                if supers > here.len() {
                    return RustPlace::Unknown;
                }
                here[..here.len() - supers].iter().chain(&target[supers..]).cloned().collect()
            }
            Some(first) => {
                // A child of this module (paths are relative since the 2018 edition), or, from a
                // binary, the library of the same package.
                let child: Vec<String> = here.iter().chain(target).cloned().collect();
                if self.rust_find(&dir, &root, &child).is_some() {
                    child
                } else if !matches!(first, "std" | "core" | "alloc") && root.contains("/bin/") {
                    let lib = format!("{dir}lib.rs");
                    if !self.paths.contains(lib.as_str()) {
                        return RustPlace::Outside;
                    }
                    return match self.rust_find(&dir, &lib, &target[1..]) {
                        Some((file, node)) => RustPlace::Project(file, node, target[1..].to_vec()),
                        None => RustPlace::Outside,
                    };
                } else {
                    return RustPlace::Outside;
                }
            }
            None => here.to_vec(),
        };
        base.retain(|s| !s.is_empty());
        match self.rust_find(&dir, &root, &base) {
            Some((file, node)) => RustPlace::Project(file, node, base),
            None => RustPlace::Unknown,
        }
    }

    /// Step 2.4a (Rust): the file and the `mod {}` of a module path from a crate's root.
    fn rust_find(&self, dir: &str, root: &str, segs: &[String]) -> Option<(&'g str, Option<&'g str>)> {
        let mut file = self.path_ref(root)?;
        let mut node: Option<&'g str> = None;
        for seg in segs {
            // A `mod seg { .. }` here: a module node whose span is a module of the file's facts.
            let inline = self.rust_items.get(&(file, node, seg.clone())).and_then(|ids| {
                let facts = self.file_facts(file)?;
                ids.iter().copied().find(|id| self.kind(id) == "module" && self.rust_facts_module(&facts, Some(id)).is_some())
            });
            if let Some(m) = inline {
                node = Some(m);
                continue;
            }
            if node.is_some() {
                return None;
            }
            let folder = if file == root || file.starts_with(&format!("{dir}bin/")) {
                dir.to_owned()
            } else if let Some(stem) = file.strip_suffix("mod.rs") {
                stem.to_owned()
            } else {
                format!("{}/", file.trim_end_matches(".rs"))
            };
            file = [format!("{folder}{seg}.rs"), format!("{folder}{seg}/mod.rs")].iter().find_map(|f| self.path_ref(f))?;
        }
        Some((file, node))
    }

    /// Step 2.4a (Rust, N8): the type of the project a name names through a `use .. as` or a
    /// `type X = Y;` of the module written around `at`.
    fn rust_alias(&self, path: &str, at: usize, name: &str) -> Option<String> {
        let facts = self.file_facts(path)?;
        let module = facts.modules.iter().filter(|m| m.start <= at && at < m.end).min_by_key(|m| m.end - m.start)?;
        let named = rust_blocks(&facts, module, at)
            .into_iter()
            .chain([module])
            .find_map(|m| m.uses.get(name).and_then(|p| p.last().cloned()).or_else(|| m.aliases.get(name).cloned()))?;
        (named != name && self.type_names.contains(&named)).then_some(named)
    }

    /// The rule. `caller` is the symbol whose body writes the call; `chosen`, the candidate the
    /// person picked for this occurrence, if any.
    ///
    /// Step 5i (RD-300): a full link of Python to a method, by the type or the receiver, holds only if the name is
    /// still that method, in the class and on the object (`kept`).
    pub fn resolve(&self, caller: &str, occurrence: &str, chosen: Option<&str>) -> Resolution<'g> {
        let found = self.settle(caller, occurrence, chosen);
        let (target, full) = match &found {
            Resolution::Linked(How::Type | How::Receiver, t) if t.len() == 1 => (t[0], true),
            Resolution::Linked(How::Unique, t) if t.len() == 1 => (t[0], false),
            _ => return found,
        };
        if self.graph.nodes[target].language != "python" || self.kind(target) != "method" || self.kind(occurrence) != "method_call_observed" {
            return found;
        }
        let (Some(at), Some((_, name))) = (self.container(target), call_parts(self.label(occurrence))) else { return found };
        let Some(line) = self.line(caller, occurrence, at, full) else { return found };
        let object = self.on_object(caller, occurrence);
        match self.kept(&line, object, target, &name) {
            // RD-322: and no subclass of the receiver's class hides it.
            Kept::Yes => match self.python_receiver(caller, occurrence).filter(|r| full && !r.parent && !r.named && !r.exact) {
                Some(r) => self.below(r.class, object, target, &name).map_or(found, Resolution::Overrides),
                None => found,
            },
            // `K.m()` settles by the name alone: only what never runs leaves it.
            Kept::May(_) if !full => found,
            Kept::May(run) if run.len() > 1 => Resolution::Homonym(run),
            Kept::May(_) => {
                let edges = self.admit(caller, occurrence).0;
                match (edges.as_slice(), self.graph.nodes[occurrence].ambiguous_candidates) {
                    ([], Some(count)) => Resolution::AboveLimit(count),
                    ([], None) => Resolution::Linked(How::Unique, vec![target]),
                    ([one], _) => Resolution::Linked(How::Unique, vec![&one.to]),
                    (many, _) => Resolution::Homonym(many.iter().map(|e| e.to.as_str()).collect()),
                }
            }
            // RD-318: `del m`: the next one, by a full link when nothing else can come before it.
            Kept::Never(run) => match run.as_slice() {
                [] => Resolution::NoCandidate,
                [next] if self.surely_next(caller, occurrence, &line, at, next, &name) => Resolution::Linked(How::Type, vec![next]),
                _ => Resolution::Homonym(run),
            },
        }
    }

    /// The rule, before the check of step 5i.
    fn settle(&self, caller: &str, occurrence: &str, chosen: Option<&str>) -> Resolution<'g> {
        // Step 5h (RD-282): without the declarations that never run.
        let all = self.running(occurrence);
        let (edges, module, outside) = self.admit(caller, occurrence);
        // Step 2.4b (DEC-43): the receiver's static class, by its chain of bases.
        let chain = self.chain(caller, occurrence, module);
        if let Chain::Overrides(overrides) = &chain {
            return match chosen.and_then(|c| overrides.iter().find(|o| **o == c)) {
                Some(picked) => Resolution::Linked(How::Chosen, vec![picked]),
                None => Resolution::Overrides(overrides.clone()),
            };
        }
        // Step 5h (RD-283, RD-284): only declarations that never run: no candidate, above the limit too.
        if matches!(chain, Chain::LeftOut(_)) {
            return Resolution::NoCandidate;
        }
        let edges = self.in_chain(edges, &chain);
        if matches!(chain, Chain::Nobody) && edges.is_empty() && (!all.is_empty() || self.graph.nodes[occurrence].ambiguous_candidates.is_some()) {
            return Resolution::OutOfChain;
        }
        if let Some(e) = chosen.and_then(|c| edges.iter().find(|e| e.to == c)) {
            return Resolution::Linked(How::Chosen, vec![&e.to]);
        }
        // Step 2.4a (DEC-42): a plain call by the caller's scope. A `unique` it confirms keeps its
        // label; otherwise it settles among homonyms and above the limit, or rules the candidates out.
        let text = self.label(occurrence);
        let plain = call_parts(text).is_some_and(|(receiver, _)| receiver.is_empty());
        // Step 4 (RD-121): a candidate the scope confirms keeps the scope's label, `import` or `scope`.
        // Step 4 (RD-123): bound to something outside the project, the call goes out of the project; a
        // variable of the caller stays a gap. Step 5d (RD-188): with or without a same-named candidate.
    // Step 5d (RD-197): a name no scope binds that is no builtin nor of the prelude stays a gap too.
        match self.scoped(caller, occurrence) {
            Scoped::Nothing | Scoped::LeftOut(_) => return Resolution::NoCandidate,
            Scoped::Outside(basis) => return Resolution::RuledOut(basis),
            Scoped::Target(to, how) => return Resolution::Linked(how, vec![to]),
            Scoped::Undecided => {}
        }
        if edges.len() == 1 {
            let to = edges[0].to.as_str();
            if module && all.len() > 1 {
                return Resolution::Linked(How::Import, vec![to]);
            }
            if all.len() == 1 || plain || module {
                if self.type_rules_out(caller, occurrence, to) {
                    return Resolution::RuledOut(librarian_core::catalog::Basis::Type);
                }
                // Step 2.4b: the chain's method, when it is not this candidate.
                if let Chain::Methods(found) = &chain {
                    if !found.contains(&to) {
                        return Resolution::Linked(How::Type, found.clone());
                    }
                }
                // Step 4 (RD-121): `m.f()` with `m` a module of the project is the import's; a candidate
                // the receiver's class chain or written type confirms is the type's; only the name
                // left is `unique`.
                if module {
                    return Resolution::Linked(How::Import, vec![to]);
                }
                let types = self.receiver_types(caller, occurrence);
                // Step 5h (RD-294): a class before the target's binds the name to something else: no full link; and
                // when it always does, the target never runs and is no candidate (RD-283).
                let python = self.graph.nodes[caller].language == "python";
                let replaced = if python && matches!(chain, Chain::Unknown) { self.replaced(caller, occurrence, &types, to) } else { None };
                if replaced == Some(true) {
                    return Resolution::NoCandidate;
                }
                // Step 5e: in Python, with the chain saying nothing, the type's link only for a method of the
                // receiver's own class or of a known ancestor of it (`known_ancestor`); another class's method of
                // the same name stays the name's (`polar/models/oauth2_token.py:84`, `self.is_expired()` to
                // `CustomerOAuthAccount`).
                let own_class = || {
                    !python
                        || !matches!(chain, Chain::Unknown)
                        || replaced.is_none() && self.container(to).is_some_and(|c| types.contains(&last_segment(self.label(c))) || self.known_ancestor(&types, c))
                };
                if matches!(&chain, Chain::Methods(found) if found.contains(&to)) || (!types.is_empty() && self.fits(to, &types) && own_class()) {
                    return Resolution::Linked(How::Type, vec![to]);
                }
                return Resolution::Linked(How::Unique, vec![to]);
            }
        }
        let receiver = self.receivers.get(&self.graph.nodes[caller].language).copied().flatten();
        let own = receiver.is_some_and(|r| written_receiver(text) == Some(r));
        let same: Vec<&'g str> = edges.iter().map(|e| e.to.as_str()).filter(|t| self.container(t) == self.container(caller)).collect();
        if own && same.len() == 1 && self.kind(same[0]) != "trait_method" {
            return Resolution::Linked(How::Receiver, same);
        }
        let name = call_parts(text).map(|(_, n)| n).unwrap_or_default();
        let methods = self.methods_by_name.get(name.as_str()).map_or(&[][..], Vec::as_slice);
        // Above the limit there is no candidate edge: `self.m()` by the declarations of the
        // caller's container (step 2.2; until 2.1 it fell to `type`).
        if own && all.is_empty() && self.graph.nodes[occurrence].ambiguous_candidates.is_some() {
            let same: Vec<&'g str> = methods.iter().copied().filter(|m| self.container(m) == self.container(caller) && self.kind(m) != "trait_method" && self.left_out(m).is_none()).collect();
            if same.len() == 1 {
                return Resolution::Linked(How::Receiver, same);
            }
        }
        // Step 2.3a, Python: the methods the receiver's class declares. Without one, the class rules
        // every candidate out, unless something may bring the method to it (a base, `__getattr__`);
        // a `Protocol` gives no link (its methods are signatures; the passed object's body runs).
        // Step 2.4b: or the one it inherits (`chain`).
        if let Chain::Methods(found) = chain {
            return Resolution::Linked(How::Type, found);
        }
        let types = self.receiver_types(caller, occurrence);
        if !types.is_empty() {
            // Step 2.3a, Rust: `T::V(..)` builds the variant `V` of the enum `T`.
            if self.kind(occurrence) == "call_observed" {
                let variants: Vec<&'g str> = edges
                    .iter()
                    .map(|e| e.to.as_str())
                    .filter(|t| self.kind(t) == "variant" && self.container(t).is_some_and(|e| types.contains(&last_segment(self.label(e)))))
                    .collect();
                if variants.len() == 1 {
                    return Resolution::Linked(How::Type, variants);
                }
            }
            let own: Vec<&'g str> =
                methods.iter().copied().filter(|m| self.owner_of(m).is_some_and(|(t, _)| t.is_some_and(|t| types.contains(&t)))).collect();
            // Step 4b (P4): `Matrix<4>` written for the receiver leaves out `impl Matrix<3>`; only when both
            // are literals (`impl<const D: usize> Matrix<D>` fits any).
            let own = match self.receiver_args(occurrence) {
                Some(args) if literal(&args) => own.into_iter().filter(|m| self.container(m).and_then(|o| impl_args(self.label(o))).map_or(true, |a| !literal(&a) || a == args)).collect(),
                _ => own,
            };
            if !own.is_empty() {
                return Resolution::Linked(How::Type, own);
            }
            let traits: BTreeSet<&str> = self.impl_traits.iter().filter(|(t, _)| types.contains(t)).map(|(_, tr)| tr.as_str()).collect();
            let defaults: Vec<&'g str> = methods
                .iter()
                .copied()
                .filter(|m| self.kind(m) == "trait_method" && self.owner_of(m).is_some_and(|(_, tr)| tr.is_some_and(|tr| traits.contains(tr.as_str()))))
                .collect();
            if !defaults.is_empty() {
                return Resolution::Linked(How::TraitDefault, defaults);
            }
        }
        let traits: BTreeSet<Option<String>> = edges.iter().map(|e| self.owner_of(&e.to).and_then(|(_, tr)| tr)).collect();
        if edges.len() > 1 && traits.len() == 1 && traits.iter().all(Option::is_some) {
            return Resolution::Linked(How::Trait, edges.iter().map(|e| e.to.as_str()).collect());
        }
        if edges.is_empty() {
            // Step 4 (RD-123): a receiver bound to an import from outside the project reaches nothing
            // in it: the call goes out of the project. Step 5d (RD-188): with or without a same-named
            // candidate, and above the limit too.
            if outside {
                return Resolution::RuledOut(librarian_core::catalog::Basis::Import);
            }
            return match (all.is_empty(), self.graph.nodes[occurrence].ambiguous_candidates) {
                (true, Some(count)) => Resolution::AboveLimit(count),
                _ => Resolution::NoCandidate,
            };
        }
        Resolution::Homonym(edges.iter().map(|e| e.to.as_str()).collect())
    }
}

/// Step 4b (P4): the generic arguments written on an impl's type: `impl Matrix<4>` -> `4`.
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

/// Step 2.4a (Rust): the blocks around `at` that declare items, inside the module, innermost first.
fn rust_blocks<'f>(facts: &'f CallFacts, module: &RustModule, at: usize) -> Vec<&'f RustModule> {
    let mut blocks: Vec<&RustModule> = facts.blocks.iter().filter(|b| b.start <= at && at < b.end && module.start <= b.start && b.end <= module.end).collect();
    blocks.sort_by_key(|b| b.end - b.start);
    blocks
}

/// A dotted module as a path without extension, from the importing file for a relative one:
/// `a.b` -> `a/b`; `..c` from `p/q/r.py` -> `p/c`. None when the dots climb above the root.
fn module_base(from: &str, dotted: &str) -> Option<String> {
    let dots = dotted.chars().take_while(|c| *c == '.').count();
    let rest = &dotted[dots..];
    let mut parts: Vec<&str> = if dots == 0 { vec![] } else { from.split('/').collect() };
    if dots > 0 {
        parts.pop();
        for _ in 1..dots {
            parts.pop()?;
        }
    }
    parts.extend(rest.split('.').filter(|s| !s.is_empty()));
    (!parts.is_empty()).then(|| parts.join("/"))
}

/// A written path's last segment without generic arguments or references: `ops::Mul` ->
/// `Mul`, `Matrix<4>` -> `Matrix`, `&'a Sphere` -> `Sphere`.
pub(crate) fn last_segment(text: &str) -> String {
    let text = text.split('<').next().unwrap_or_default();
    let last = text.rsplit("::").next().unwrap_or_default();
    last.rsplit(|c: char| c.is_whitespace() || c == '&').next().unwrap_or_default().to_owned()
}

/// The type and the trait of a Rust impl's name: `impl Intersectable for Sphere` ->
/// (`Sphere`, `Intersectable`), `impl Matrix<4>` -> (`Matrix`, none).
pub(crate) fn impl_parts(label: &str) -> (Option<String>, Option<String>) {
    let Some(rest) = label.strip_prefix("impl ") else { return (None, None) };
    match rest.split_once(" for ") {
        Some((tr, ty)) => (Some(last_segment(ty)), Some(last_segment(tr))),
        None => (Some(last_segment(rest)), None),
    }
}

/// A call's text without its last arguments and turbofish: `a.b::<T>(x)` -> `a.b`.
fn call_head(text: &str) -> Option<&str> {
    let mut head = text.trim_end();
    // A method call's text has its arguments: drop the last balanced parentheses.
    if head.ends_with(')') {
        head = &head[..matching_open(head, '(', ')')?];
    }
    // Turbofish: `collect::<Vec<_>>`.
    if head.ends_with('>') {
        head = head[..matching_open(head, '<', '>')?].trim_end_matches("::");
    }
    Some(head)
}

/// The written name of a call and the name written just before it, from the call's text:
/// `self.session.exec(s)` -> (`session`, `exec`), `File::open` -> (`File`, `open`),
/// `open` -> (``, `open`). None when the text ends in no name.
pub fn call_parts(text: &str) -> Option<(String, String)> {
    let head = call_head(text)?;
    let name = trailing_ident(head)?;
    let before = head[..head.len() - name.len()].trim_end();
    // A receiver that is itself a call's result or an index (`a.b(x).c()`) has no written
    // name: "()", never the "" of a call with no receiver.
    let receiver = match before.strip_suffix('.').or_else(|| before.strip_suffix("::")) {
        Some(rest) => trailing_ident(rest.trim_end()).unwrap_or("()"),
        None => "",
    };
    Some((receiver.to_owned(), name.to_owned()))
}

/// A method call's whole written receiver: `self.transform.inverse()` -> `self.transform`,
/// `self.f(x).g()` -> `self.f(x)`. None without a receiver.
pub fn written_receiver(text: &str) -> Option<&str> {
    let head = call_head(text)?;
    let name = trailing_ident(head)?;
    let receiver = head[..head.len() - name.len()].trim_end().strip_suffix('.')?.trim_end();
    (!receiver.is_empty()).then_some(receiver)
}

pub(crate) fn matching_open(text: &str, open: char, close: char) -> Option<usize> {
    let mut depth = 0usize;
    for (i, c) in text.char_indices().rev() {
        if c == close {
            depth += 1;
        } else if c == open {
            depth = depth.checked_sub(1)?;
            if depth == 0 {
                return Some(i);
            }
        }
    }
    None
}

pub(crate) fn trailing_ident(text: &str) -> Option<&str> {
    let start = text.char_indices().rev().take_while(|(_, c)| c.is_alphanumeric() || *c == '_').last().map(|(i, _)| i)?;
    Some(&text[start..])
}
