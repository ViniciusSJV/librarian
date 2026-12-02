const rep = require('./rep.js');
const T = process.argv[2] + '/crates/librarian-ingest/tests/resolve.rs';
rep(T, `    // Generic arguments are not compared: M<3> names both impls of M.
    // A known limit (A-muda 9; RD-127): only one of the two runs. Not corrected by step 4, which does
    // not compare generic arguments; the two are answered as a dashed link (more than one target).
    assert_eq!(resolved(&s, "n_generic", "m.det()", None), r("type", &["impl M<2>::det", "impl M<3>::det"]));`,
`    // A-muda 9 (RD-127): until step 4b the generic arguments were not compared, and M<3> named both impls
    // of M, answered as a dashed link. Step 4b (P4): the literal argument written for \`m: &M<3>\` leaves out
    // \`impl M<2>\`.
    assert_eq!(resolved(&s, "n_generic", "m.det()", None), r("type", &["impl M<3>::det"]));`);
rep(T, `    // Several targets (trait, a generic type): every candidate as homonym, none followed.
    let trait_links = reported(&s, "n_trait", "ch.rotulo()");
    assert!(trait_links.len() == 3 && trait_links.iter().all(|l| l.0 == "homonym" && l.2 == "name"), "{trait_links:?}");
    let generic = reported(&s, "n_generic", "m.det()");
    assert!(generic.len() == 3 && generic.iter().all(|l| l.0 == "homonym"), "{generic:?}");`,
`    // Several targets (a trait): every candidate as homonym, none followed.
    let trait_links = reported(&s, "n_trait", "ch.rotulo()");
    assert!(trait_links.len() == 3 && trait_links.iter().all(|l| l.0 == "homonym" && l.2 == "name"), "{trait_links:?}");
    // A generic type, since step 4b (P4): the written argument settles it (until then, every impl as homonym).
    assert_eq!(reported(&s, "n_generic", "m.det()"), [link("type", 3, "type", true, "impl M<3>::det")]);`);
console.log('ok');
