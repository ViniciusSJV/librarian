//! Step 3: identities in the SCIP symbol grammar (RD-47, RD-106 to RD-114).
//!
//! A symbol's identity is `librarian <language> <project> . <descriptors>`. Editions and graphs
//! keep only the descriptors; the whole identity is put together when read, with the project key
//! (RD-111), so renaming a project touches no edition. An occurrence's identity is its owner's
//! descriptors, the callee text and the order among the owner's occurrences with the same text.
//! Proof stays the byte range and the excerpt hash (RD-18, RD-50).

/// The whole identity of a symbol, from its descriptors (RD-47).
pub fn full(language: &str, project: &str, descriptors: &str) -> String {
    format!("librarian {language} {project} . {descriptors}")
}

/// A name as a SCIP descriptor name: as is when every character is a SCIP identifier character
/// (letters, digits, `_`, `+`, `-`, `$`), otherwise between backticks, with backticks doubled.
pub fn escape(name: &str) -> String {
    if !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || "_+-$".contains(c)) {
        name.to_owned()
    } else {
        format!("`{}`", name.replace('`', "``"))
    }
}

/// Rust: the first descriptors of a file (RD-106). The library (`src/`, except `src/main.rs` and
/// `src/bin/`) uses the module path; `src/lib.rs` is its root. Every other file is the root of a
/// compilation target of its own (a binary, a scene, an integration test) and starts with its
/// path between backticks, since the index gives every target's root the same descriptors.
pub fn rust_file(path: &str) -> String {
    let library = path.strip_prefix("src/").filter(|p| !p.starts_with("bin/") && *p != "main.rs");
    let Some(module) = library.and_then(|p| p.strip_suffix(".rs")) else {
        return format!("{}/", escape(path));
    };
    if module == "lib" {
        return String::new();
    }
    let mut parts: Vec<&str> = module.split('/').collect();
    if parts.last() == Some(&"mod") {
        parts.pop();
    }
    parts.iter().map(|p| format!("{}/", escape(p))).collect()
}

/// Python: the module of a file, one namespace descriptor (RD-109): `hc/api/models.py` →
/// `` `hc.api.models`/ ``; `__init__.py` is its package.
pub fn python_file(path: &str) -> String {
    let stem = path.strip_suffix(".py").unwrap_or(path);
    let mut parts: Vec<&str> = stem.split('/').collect();
    if parts.len() > 1 && parts.last() == Some(&"__init__") {
        parts.pop();
    }
    format!("{}/", escape(&parts.join(".")))
}

/// The owner of a call with no declaration around it: its module (RD-58, RD-113). The crate
/// root of the Rust library is `crate/`, as rust-analyzer writes it.
pub fn module(language: &str, path: &str) -> String {
    match language {
        "python" => python_file(path),
        _ => match rust_file(path) {
            m if m.is_empty() => "crate/".into(),
            m => m,
        },
    }
}

/// Rust standard traits whose type parameter defaults to `Self`: written without arguments,
/// rust-analyzer still writes `<Self>` (RD-107).
const SELF_DEFAULT: &[&str] = &[
    "Add", "Sub", "Mul", "Div", "Rem", "BitAnd", "BitOr", "BitXor", "Shl", "Shr", "AddAssign",
    "SubAssign", "MulAssign", "DivAssign", "RemAssign", "BitAndAssign", "BitOrAssign",
    "BitXorAssign", "ShlAssign", "ShrAssign", "PartialEq", "PartialOrd",
];

/// The trait of an `impl` as rust-analyzer writes it (RD-107): the last segment of its path, the
/// generic arguments as written with the impl's own type written `Self`, and `<Self>` for the
/// standard traits above when the code writes no argument.
pub fn rust_trait(last_segment: &str, arguments: Option<&[String]>, self_type: &str) -> String {
    match arguments {
        Some(args) => {
            let args: Vec<&str> = args.iter().map(|a| if a == self_type { "Self" } else { a.as_str() }).collect();
            format!("{last_segment}<{}>", args.join(", "))
        }
        None if SELF_DEFAULT.contains(&last_segment) => format!("{last_segment}<Self>"),
        None => last_segment.to_owned(),
    }
}

/// The n-th (n ≥ 1, the first being 0) of several declarations with the same descriptors and no
/// role tells them apart by order, as SCIP does (`x().`, `x(+1).`) (RD-49, RD-110).
pub fn with_order(descriptors: &str, n: usize) -> String {
    if n == 0 {
        return descriptors.to_owned();
    }
    match descriptors.strip_suffix("().") {
        Some(head) => format!("{head}(+{n})."),
        None => format!("{descriptors}(+{n})"),
    }
}

/// Numbers the symbols that share descriptors, in the order they were declared, and marks them
/// as order dependent (RD-49). Each item is (descriptors, order_dependent).
pub fn number(items: &mut [(String, bool)]) {
    let mut groups: std::collections::BTreeMap<String, Vec<usize>> = Default::default();
    for (i, (d, _)) in items.iter().enumerate() {
        groups.entry(d.clone()).or_default().push(i);
    }
    for indexes in groups.values().filter(|g| g.len() > 1) {
        for (n, &i) in indexes.iter().enumerate() {
            items[i] = (with_order(&items[i].0, n), true);
        }
    }
}

/// The callee text of an occurrence (RD-114): for a call, the written text up to the parenthesis
/// that opens its last argument list; spaces and line breaks outside strings and comments are
/// removed, and those inside strings and comments stay (`"".join` and `" ".join` differ). Any
/// other occurrence (a field access, a loop head...) keeps its whole label, each run of spaces and
/// line breaks outside strings and comments written as one space.
pub fn callee_text(label: &str, language: &str, call: bool) -> String {
    let mut out = String::new();
    // The start, in `out`, of each parenthesis opened at depth zero outside strings and comments.
    let mut opened = None;
    let mut depth = 0usize;
    let chars: Vec<char> = label.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let rest = &chars[i..];
        // Comments: kept as written, up to the end of the line (or `*/`).
        let comment_end = if language == "python" && c == '#' {
            Some(rest.iter().position(|&x| x == '\n').unwrap_or(rest.len()))
        } else if language != "python" && rest.starts_with(&['/', '/']) {
            Some(rest.iter().position(|&x| x == '\n').unwrap_or(rest.len()))
        } else if language != "python" && rest.starts_with(&['/', '*']) {
            Some(find(rest, &['*', '/']).map_or(rest.len(), |p| p + 2))
        } else {
            None
        };
        if let Some(n) = comment_end {
            out.extend(&rest[..n]);
            i += n;
            continue;
        }
        if let Some(n) = string_len(rest, language) {
            out.extend(&rest[..n]);
            i += n;
            continue;
        }
        if c.is_whitespace() {
            if !call && !out.is_empty() && !out.ends_with(' ') {
                out.push(' ');
            }
            i += 1;
            continue;
        }
        match c {
            '(' | '[' | '{' => {
                if c == '(' && depth == 0 {
                    opened = Some(out.len());
                }
                depth += 1;
            }
            ')' | ']' | '}' => depth = depth.saturating_sub(1),
            _ => {}
        }
        out.push(c);
        i += 1;
    }
    match (call, opened) {
        (true, Some(at)) => out[..at].to_owned(),
        _ => out.trim_end().to_owned(),
    }
}

fn find(haystack: &[char], needle: &[char]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// The length of a string (or Rust char) literal starting here, prefix included, if one starts.
fn string_len(rest: &[char], language: &str) -> Option<usize> {
    let mut p = 0;
    if language == "python" {
        // Step 5f2: `t` is the t-string prefix (PEP 750), alone or with `r`.
        while p < rest.len() && p < 3 && "rRbBuUfFtT".contains(rest[p]) {
            p += 1;
        }
        let q = *rest.get(p)?;
        if q != '"' && q != '\'' {
            return None;
        }
        // A prefix must not be the end of a name (`xr"..."` is not Python anyway).
        let triple = rest.len() >= p + 3 && rest[p + 1] == q && rest[p + 2] == q;
        let (open, close): (usize, Vec<char>) = if triple { (3, vec![q, q, q]) } else { (1, vec![q]) };
        let raw = rest[..p].iter().any(|c| *c == 'r' || *c == 'R');
        let mut i = p + open;
        while i < rest.len() {
            if !raw && rest[i] == '\\' {
                i += 2;
                continue;
            }
            if rest[i..].starts_with(&close) {
                return Some(i + close.len());
            }
            i += 1;
        }
        return Some(rest.len());
    }
    // Rust: "..", b"..", r#".."#, br".."; and char literals 'x', '\n' (not lifetimes 'a).
    if rest[0] == '\'' {
        if rest.get(1) == Some(&'\\') {
            return rest.iter().skip(2).position(|&c| c == '\'').map(|q| q + 3);
        }
        return (rest.get(2) == Some(&'\'')).then_some(3);
    }
    if rest[p] == 'b' {
        p += 1;
    }
    let raw = rest.get(p) == Some(&'r');
    if raw {
        p += 1;
        let hashes = rest[p..].iter().take_while(|&&c| c == '#').count();
        p += hashes;
        if rest.get(p) != Some(&'"') {
            return None;
        }
        let mut close = vec!['"'];
        close.extend(std::iter::repeat('#').take(hashes));
        return Some(find(&rest[p + 1..], &close).map_or(rest.len(), |e| p + 1 + e + close.len()));
    }
    if rest.get(p) != Some(&'"') {
        return None;
    }
    let mut i = p + 1;
    while i < rest.len() {
        match rest[i] {
            '\\' => i += 2,
            '"' => return Some(i + 1),
            _ => i += 1,
        }
    }
    Some(rest.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn descriptors_of_files_and_modules() {
        assert_eq!(rust_file("src/lib.rs"), "");
        assert_eq!(rust_file("src/matrix.rs"), "matrix/");
        assert_eq!(rust_file("src/a/mod.rs"), "a/");
        assert_eq!(rust_file("src/a/b.rs"), "a/b/");
        assert_eq!(rust_file("src/bin/cena_video.rs"), "`src/bin/cena_video.rs`/");
        assert_eq!(rust_file("src/main.rs"), "`src/main.rs`/");
        assert_eq!(rust_file("tests/equivalence_boundary.rs"), "`tests/equivalence_boundary.rs`/");
        assert_eq!(rust_file("caps/cap1.rs"), "`caps/cap1.rs`/");
        assert_eq!(python_file("hc/api/models.py"), "`hc.api.models`/");
        assert_eq!(python_file("hc/api/__init__.py"), "`hc.api`/");
        assert_eq!(python_file("manage.py"), "manage/");
        assert_eq!(python_file("hc/accounts/migrations/0018_auto.py"), "`hc.accounts.migrations.0018_auto`/");
        // RD-58, RD-113: the owner of a call with no declaration around it.
        assert_eq!(module("python", "hc/api/urls.py"), "`hc.api.urls`/");
        assert_eq!(module("rust", "src/lib.rs"), "crate/");
        assert_eq!(module("rust", "src/world.rs"), "world/");
        assert_eq!(module("rust", "src/bin/cena_video.rs"), "`src/bin/cena_video.rs`/");
        assert_eq!(full("python", "healthchecks", "`hc.api.models`/Check#ping()."),
            "librarian python healthchecks . `hc.api.models`/Check#ping().");
    }

    #[test]
    fn traits_as_rust_analyzer_writes_them() {
        let s = |a: &[&str]| a.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(rust_trait("Mul", None, "Matrix<4>"), "Mul<Self>");
        assert_eq!(rust_trait("Mul", Some(&s(&["Tuple"])), "Matrix<4>"), "Mul<Tuple>");
        assert_eq!(rust_trait("Equivalence", Some(&s(&["Matrix<2>"])), "Matrix<2>"), "Equivalence<Self>");
        assert_eq!(rust_trait("Neg", None, "Tuple"), "Neg");
        assert_eq!(rust_trait("Default", None, "Stripe"), "Default");
        assert_eq!(escape("Mul<Self>"), "`Mul<Self>`");
        assert_eq!(escape("a`b"), "`a``b`");
    }

    #[test]
    fn repeated_names_go_by_order() {
        let mut items = vec![
            ("`hc.settings`/envsecret().".to_string(), false),
            ("`hc.settings`/other().".to_string(), false),
            ("`hc.settings`/envsecret().".to_string(), false),
            ("`hc.settings`/envsecret().".to_string(), false),
            ("tuple/impl#[Tuple]".to_string(), false),
            ("tuple/impl#[Tuple]".to_string(), false),
        ];
        number(&mut items);
        let got: Vec<_> = items.iter().map(|(d, o)| format!("{d} {o}")).collect();
        assert_eq!(got, [
            "`hc.settings`/envsecret(). true",
            "`hc.settings`/other(). false",
            "`hc.settings`/envsecret(+1). true",
            "`hc.settings`/envsecret(+2). true",
            "tuple/impl#[Tuple] true",
            "tuple/impl#[Tuple](+1) true",
        ]);
    }

    /// RD-114: spaces and line breaks go only outside strings and comments.
    #[test]
    fn callee_text_keeps_strings_and_comments() {
        let py = |l: &str| callee_text(l, "python", true);
        assert_eq!(py("check.ping(remote_addr, scheme)"), "check.ping");
        assert_eq!(py("\"\".join(parts)"), "\"\".join");
        assert_eq!(py("\" \".join(parts)"), "\" \".join");
        assert_eq!(py("\", \".join(parts)"), "\", \".join");
        assert_eq!(py("\",\".join(parts)"), "\",\".join");
        assert_ne!(py("\"\".join(x)"), py("\" \".join(x)"));
        assert_ne!(py("\", \".join(x)"), py("\",\".join(x)"));
        assert_eq!(py("'''a  b'''.split()"), "'''a  b'''.split");
        assert_eq!(py("self.cleaned_data\n    .get(\"x\")"), "self.cleaned_data.get");
        assert_eq!(py("x  # a  comment\n  .y()"), "x# a  comment.y");
        assert_eq!(py("f(a)(b)"), "f(a)");
        assert_eq!(py("path"), "path");
        let rs = |l: &str| callee_text(l, "rust", true);
        assert_eq!(rs("((x - ox).powi(2) + (z - oz).powi(2)).sqrt()"), "((x-ox).powi(2)+(z-oz).powi(2)).sqrt");
        assert_eq!(rs("v.iter()\n    .collect::<Vec<_>>()"), "v.iter().collect::<Vec<_>>");
        assert_eq!(rs("\" \".repeat(n)"), "\" \".repeat");
        assert_eq!(rs("r#\"a ( b\"#.len()"), "r#\"a ( b\"#.len");
        assert_eq!(rs("a /* x ( y */ .b()"), "a/* x ( y */.b");
        assert_eq!(rs("' '.to_string()"), "' '.to_string");
        assert_eq!(rs("s.trim_matches('(')"), "s.trim_matches");
        assert_eq!(callee_text("for x  in
  y", "python", false), "for x in y");
    }

    /// Step 5f2: `t` and `rt` open a Python string; before, the `t` was not a prefix.
    #[test]
    fn t_string_prefix() {
        let len = |l: &str| string_len(&l.chars().collect::<Vec<_>>(), "python");
        assert_eq!(len("t'a b'.x"), Some(6));
        assert_eq!(len("T\"a\".x"), Some(4));
        assert_eq!(len("rt'a b'.x"), Some(7));
        assert_eq!(len("Tr\"\"\"a\"\"\"x"), Some(9));
        assert_eq!(len("tx'a'"), None);
        assert_eq!(len("t"), None);
        assert_eq!(len("t'a\\' b'.x"), Some(8));
        assert_eq!(string_len(&"t'a'".chars().collect::<Vec<_>>(), "rust"), None);
    }
}
