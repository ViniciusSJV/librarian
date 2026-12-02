const rep = require('./rep.js');
const T = process.argv[2] + '/crates/librarian-ingest/tests/resolve_forma.rs';
rep(T, `    // \`impl Quase for f64\`: the project adds methods to f64.
    assert_eq!(resolved(&s, "n_trait_externo", "x.len()"), r("unique", &["impl Groups::len"], 1));`,
`    // \`impl Quase for f64\`: the project adds methods to f64, so a type from outside alone (step 2.2) rules
    // nothing out. Step 4b (P1): \`f64\` is read as the receiver's type, with its trait of the project, and
    // \`Groups::len\`, a method of \`Groups\` itself, does not fit it: the call goes out of the project, by the
    // type (until then, \`unique\` to \`Groups::len\`, which never runs on an \`f64\`).
    assert_eq!(resolved(&s, "n_trait_externo", "x.len()"), r("out_of_project type", &[], 1));`);
console.log('ok');
