use librarian_llm_engine::claims::{self, Context};
use serde_json::{json, Value};

#[test]
fn the_response_schema_follows_the_policy() {
    // Step 1 (RD-5, RD-11): the transport to a model left; what stays is the query's own schema.
    let q = claims::query(&context(), "Where?").unwrap();
    let value: Value = serde_json::from_str(&q).unwrap();
    assert_eq!(
        value["response_schema"]["properties"]["claims"]["items"]["properties"]["kind"]["enum"],
        json!(["FACT", "LACUNA"])
    );
    let mut c = context();
    c.policy.allow_hypothesis = true;
    let schema = claims::response_schema(&c.policy);
    assert_eq!(
        schema["properties"]["claims"]["items"]["properties"]["kind"]["enum"],
        json!(["FACT", "LACUNA", "HYPOTHESIS"])
    );
}

#[test]
fn cli_rejects_original_prose_preserves_input_and_refuses_overwrite() {
    use std::{fs, process::Command};
    let dir = std::env::temp_dir().join(format!(
        "claims-cli-{}-{}",
        std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis()
    ));
    fs::create_dir(&dir).unwrap();
    let context_path = dir.join("context.json");
    let response_path = dir.join("response.txt");
    let report_path = dir.join("report.json");
    fs::write(
        &context_path,
        include_bytes!("fixtures/camera-context.json"),
    )
    .unwrap();
    let original = include_bytes!("fixtures/camera-legacy-02.txt");
    fs::write(&response_path, original).unwrap();
    let invoke = || {
        Command::new(env!("CARGO_BIN_EXE_claims"))
            .arg("check")
            .arg(&context_path)
            .arg(&response_path)
            .arg(&report_path)
            .output()
            .unwrap()
    };
    assert_eq!(invoke().status.code(), Some(2));
    let report = fs::read(&report_path).unwrap();
    let value: Value = serde_json::from_slice(&report).unwrap();
    assert_eq!(
        value["response_sha256"],
        format!("{:x}", <sha2::Sha256 as sha2::Digest>::digest(original))
    );
    assert_eq!(value["report"]["accepted"], false);
    assert_eq!(invoke().status.code(), Some(1));
    assert_eq!(fs::read(&report_path).unwrap(), report);
    assert_eq!(fs::read(&response_path).unwrap(), original);
    fs::remove_dir_all(&dir).unwrap();
}

fn context() -> Context {
    serde_json::from_value(json!({"schema_version":1,"policy":{"allow_inference":false,"allow_hypothesis":false},"evidence":[{"id":"E1","path":"sample.rs","start_line":5,"end_line":6,"excerpt":"let x = 1;\r\nuse_value(x);\r\n"}]})).unwrap()
}

fn located() -> (Context, Value) {
    let c = serde_json::from_value(json!({
        "schema_version":1,"require_location":true,
        "policy":{"allow_inference":false,"allow_hypothesis":false},
        "evidence":[{"id":"S","path":"other.lang","start_line":10,"end_line":14,
            "excerpt":"function first() {\n  act();\n}\nfunction second() {\n}",
            "symbols":[{"name":"first","declaration_line":10,"name_column":10,"end_line":12},
                       {"name":"second","declaration_line":13,"name_column":10,"end_line":14}]}]
    }))
    .unwrap();
    let r = json!({"schema_version":1,"claims":[{
        "id":"C1","kind":"FACT","text":"first calls act.","premises":[],"verification_plan":null,
        "location":{"evidence_id":"S","path":"other.lang","symbol_name":"first","declaration_line":10,"operation_start_line":11,"operation_end_line":11},
        "citations":[{"evidence_id":"S","path":"other.lang","start_line":10,"end_line":11,"quote":"function first() {\n  act();"}]
    }]});
    (c, r)
}

#[test]
fn location_is_generic_and_still_not_semantic_approval() {
    let (c, r) = located();
    let report = claims::check(&c, &r.to_string()).unwrap();
    assert_eq!(report.mechanical_status, "passed");
    assert!(!report.accepted);
    assert_eq!(report.semantic_status, "pending");
    let query: Value = serde_json::from_str(&claims::query(&c, "Where?").unwrap()).unwrap();
    assert_eq!(query["require_location"], true);
    assert!(
        query["response_schema"]["properties"]["claims"]["items"]["required"]
            .as_array()
            .unwrap()
            .contains(&json!("location"))
    );
}

#[test]
fn rejects_missing_or_fabricated_location_and_other_function_body() {
    let (c, r) = located();
    for (field, value, expected) in [
        ("evidence_id", json!("unknown"), "LOCATION_UNKNOWN_EVIDENCE"),
        ("path", json!("wrong"), "LOCATION_WRONG_PATH"),
        ("symbol_name", json!("fir"), "LOCATION_UNKNOWN_SYMBOL"),
        ("declaration_line", json!(13), "LOCATION_UNKNOWN_SYMBOL"),
        (
            "operation_start_line",
            json!(0),
            "LOCATION_OPERATION_OUT_OF_RANGE",
        ),
        (
            "operation_end_line",
            json!(usize::MAX),
            "LOCATION_OPERATION_OUT_OF_RANGE",
        ),
        (
            "operation_end_line",
            json!(13),
            "LOCATION_OPERATION_OUT_OF_RANGE",
        ),
    ] {
        let mut bad = r.clone();
        bad["claims"][0]["location"][field] = value;
        assert!(codes(&c, &bad).contains(&expected.to_owned()), "{field}");
    }
    for missing in [true, false] {
        let mut bad = r.clone();
        if missing {
            bad["claims"][0].as_object_mut().unwrap().remove("location");
        } else {
            bad["claims"][0]["location"] = Value::Null;
        }
        assert!(codes(&c, &bad).contains(&"MISSING_LOCATION".into()));
    }
}

#[test]
fn location_needs_both_citations_and_literal_quotes() {
    let (c, mut r) = located();
    r["claims"][0]["citations"][0] = json!({"evidence_id":"S","path":"other.lang","start_line":11,"end_line":11,"quote":"  act();"});
    assert_eq!(codes(&c, &r), vec!["LOCATION_DECLARATION_NOT_CITED"]);
    r["claims"][0]["citations"][0] = json!({"evidence_id":"S","path":"other.lang","start_line":10,"end_line":10,"quote":"function first() {"});
    assert_eq!(codes(&c, &r), vec!["LOCATION_OPERATION_NOT_CITED"]);
    r["claims"][0]["citations"][0]["end_line"] = json!(11);
    assert_eq!(codes(&c, &r), vec!["QUOTE_MISMATCH"]);
}

#[test]
fn resolve_completes_the_cited_positions_and_records_each_change() {
    let (c, mut r) = located();
    // A passing answer comes back byte for byte.
    assert_eq!(claims::resolve(&c, &r.to_string()), (r.to_string(), vec![]));
    // Location given, citations missing: both are quoted from the evidence.
    r["claims"][0]["citations"] = json!([]);
    let (body, resolutions) = claims::resolve(&c, &r.to_string());
    assert_eq!(codes(&c, &serde_json::from_str(&body).unwrap()), Vec::<String>::new());
    let added: Vec<_> = resolutions.iter().map(|x| (x.code, x.start_line, x.end_line)).collect();
    assert_eq!(added, vec![("declaration_citation_added", 10, 10), ("operation_citation_added", 11, 11)]);
    // The model's numbers are off by one, its quote is right: the lines follow the quote.
    r["claims"][0]["location"]["operation_start_line"] = json!(12);
    r["claims"][0]["location"]["operation_end_line"] = json!(12);
    r["claims"][0]["citations"] = json!([{"evidence_id":"S","path":"other.lang","start_line":12,"end_line":12,"quote":"  act();"}]);
    assert_eq!(codes(&c, &r), vec!["LOCATION_DECLARATION_NOT_CITED", "QUOTE_MISMATCH"]);
    let (body, resolutions) = claims::resolve(&c, &r.to_string());
    let fixed: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(fixed["claims"][0]["location"]["operation_start_line"], 11);
    assert_eq!(codes(&c, &fixed), Vec::<String>::new());
    assert_eq!(resolutions[0].code, "citation_range_from_quote");
    assert_eq!(resolutions[0].original, Some([12, 12]));
    assert_eq!(resolutions[1].code, "operation_range_from_quote");
}

#[test]
fn resolve_relaxes_no_rule() {
    let (c, mut r) = located();
    // The whole function is still the whole function.
    r["claims"][0]["location"]["operation_start_line"] = json!(10);
    r["claims"][0]["location"]["operation_end_line"] = json!(12);
    r["claims"][0]["citations"] = json!([]);
    let mut c = c;
    c.precise_location = true;
    let (body, _) = claims::resolve(&c, &r.to_string());
    assert!(codes(&c, &serde_json::from_str(&body).unwrap()).contains(&"LOCATION_OPERATION_INCLUDES_DECLARATION".to_owned()));
    // A quote that is nowhere, or a brace that is everywhere, is not moved.
    let (c, mut r) = located();
    for quote in ["  invented();", "}"] {
        r["claims"][0]["citations"][0] = json!({"evidence_id":"S","path":"other.lang","start_line":10,"end_line":11,"quote":quote});
        let (body, _) = claims::resolve(&c, &r.to_string());
        assert!(codes(&c, &serde_json::from_str(&body).unwrap()).contains(&"QUOTE_MISMATCH".to_owned()), "{quote}");
    }
    // Text that names a line outside every citation still fails; not a JSON answer is untouched.
    let (mut c, mut r) = located();
    c.strict_text = true;
    r["claims"][0]["text"] = json!("first calls act on line 14.");
    let (body, _) = claims::resolve(&c, &r.to_string());
    assert!(codes(&c, &serde_json::from_str(&body).unwrap()).contains(&"TEXT_CITES_UNCITED_LINE".to_owned()));
    assert_eq!(claims::resolve(&c, "not json"), ("not json".to_owned(), vec![]));
}

#[test]
fn missing_symbols_allow_lacuna_without_fabricating_location() {
    let (mut c, mut r) = located();
    c.evidence[0].symbols.clear();
    assert_eq!(codes(&c, &r), vec!["LOCATION_UNKNOWN_SYMBOL"]);
    r["claims"][0]["kind"] = json!("LACUNA");
    assert_eq!(codes(&c, &r), vec!["LOCATION_REQUIRES_FACT"]);
    r["claims"][0]["location"] = Value::Null;
    r["claims"][0]["citations"] = json!([]);
    assert!(codes(&c, &r).is_empty()); // Pertinence remains a semantic decision.
}

#[test]
fn symbol_metadata_is_checked_against_source_without_parsing_a_language() {
    for (field, value) in [
        ("name", json!("invented")),
        ("name_column", json!(0)),
        ("name_column", json!(usize::MAX)),
        ("declaration_line", json!(9)),
        ("end_line", json!(15)),
        ("end_line", json!(9)),
    ] {
        let (c, _) = located();
        let mut v = serde_json::to_value(c).unwrap();
        v["evidence"][0]["symbols"][0][field] = value;
        let bad: Context = serde_json::from_value(v).unwrap();
        assert!(bad.validate().is_err(), "{field}");
    }
    let (mut c, _) = located();
    c.evidence[0].excerpt = "é function first() {\n  act();\n}\nfunction second() {\n}".into();
    c.evidence[0].symbols[0].name_column = 12;
    assert!(c.validate().is_ok());
    let mut v = serde_json::to_value(c).unwrap();
    let duplicate = v["evidence"][0]["symbols"][0].clone();
    v["evidence"][0]["symbols"]
        .as_array_mut()
        .unwrap()
        .push(duplicate);
    assert!(serde_json::from_value::<Context>(v)
        .unwrap()
        .validate()
        .is_err());
}

#[test]
fn old_camera_answer_is_now_incomplete_under_location_profile() {
    let mut camera: Context =
        serde_json::from_str(include_str!("fixtures/camera-context.json")).unwrap();
    camera.require_location = true;
    let original =
        include_str!("../../../experiments/claims-camera-20260928-04/attempt-1/response.txt");
    let report = claims::check(&camera, original).unwrap();
    assert!(report.issues.iter().any(|i| i.code == "MISSING_LOCATION"));
}
fn response() -> Value {
    json!({"schema_version":1,"claims":[{"id":"C1","kind":"FACT","text":"The source assigns 1 to x.","citations":[{"evidence_id":"E1","path":"sample.rs","start_line":5,"end_line":5,"quote":"let x = 1;"}],"premises":[],"verification_plan":null}]})
}
fn codes(context: &Context, value: &Value) -> Vec<String> {
    claims::check(context, &value.to_string())
        .unwrap()
        .issues
        .into_iter()
        // A permission refusal names the permission (RD-104).
        .map(|i| match i.details { Some(d) => format!("{}:{}", i.code, d["permission"].as_str().unwrap_or("?")), None => i.code })
        .collect()
}

#[test]
fn exact_citation_passes_without_semantic_approval() {
    let report = claims::check(&context(), &response().to_string()).unwrap();
    assert_eq!(report.mechanical_status, "passed");
    assert_eq!(report.semantic_status, "pending");
    assert!(!report.accepted);
}

#[test]
fn rejects_wrong_identity_path_range_and_quote() {
    for (field, value, expected) in [
        ("evidence_id", json!("E2"), "UNKNOWN_EVIDENCE"),
        ("path", json!("other.rs"), "WRONG_PATH"),
        ("start_line", json!(0), "CITATION_OUT_OF_RANGE"),
        ("end_line", json!(usize::MAX), "CITATION_OUT_OF_RANGE"),
        ("quote", json!("let x = 2;"), "QUOTE_MISMATCH"),
    ] {
        let mut r = response();
        r["claims"][0]["citations"][0][field] = value;
        assert!(codes(&context(), &r).contains(&expected.to_owned()));
    }
}

#[test]
fn permissions_are_independent_and_require_supporting_fields() {
    let mut r = response();
    r["claims"][0]["kind"] = json!("INFERENCE");
    assert!(codes(&context(), &r).contains(&"PERMISSION_NOT_GRANTED:inference".into()));
    let mut c = context();
    c.policy.allow_inference = true;
    assert_eq!(codes(&c, &r), vec!["MISSING_PREMISES"]);
    r["claims"][0]["premises"] = json!(["Explicit premise"]);
    assert!(codes(&c, &r).is_empty());
    r["claims"][0]["kind"] = json!("HYPOTHESIS");
    r["claims"][0]["premises"] = json!([]);
    assert!(codes(&c, &r).contains(&"PERMISSION_NOT_GRANTED:hypothesis".into()));
    c.policy.allow_hypothesis = true;
    assert_eq!(codes(&c, &r), vec!["MISSING_VERIFICATION_PLAN"]);
    r["claims"][0]["verification_plan"] = json!("Inspect another selected source.");
    assert!(codes(&c, &r).is_empty());
}

#[test]
fn lacuna_only_is_valid_but_fact_requires_citation() {
    let mut r = response();
    r["claims"][0]["citations"] = json!([]);
    assert_eq!(codes(&context(), &r), vec!["MISSING_CITATION"]);
    r["claims"][0]["kind"] = json!("LACUNA");
    assert!(codes(&context(), &r).is_empty());
}

#[test]
fn rejects_prose_extra_fields_empty_and_duplicate_claims() {
    for text in ["FACT: plausible text", "```json\n{}\n```", "{}"] {
        assert_eq!(
            claims::check(&context(), text).unwrap().mechanical_status,
            "rejected"
        );
    }
    let mut r = response();
    r["conclusion"] = json!("An uncited addition");
    assert_eq!(codes(&context(), &r), vec!["INVALID_RESPONSE_SCHEMA"]);
    let mut r = response();
    let duplicate = r["claims"][0].clone();
    r["claims"].as_array_mut().unwrap().push(duplicate);
    assert!(codes(&context(), &r).contains(&"INVALID_OR_DUPLICATE_CLAIM".into()));
    r["claims"] = json!([]);
    assert_eq!(
        codes(&context(), &r),
        vec!["INVALID_VERSION_OR_EMPTY_CLAIMS"]
    );
}

#[test]
fn rejects_invalid_context_and_preserves_query_selection() {
    let mut c = context();
    c.evidence[0].end_line = 8;
    assert!(claims::check(&c, "{}").is_err());
    assert!(claims::query(&c, "Where?").is_err());
    let c = context();
    let query = claims::query(&c, "Where?").unwrap();
    let q: Value = serde_json::from_str(&query).unwrap();
    assert_eq!(q["evidence"]["items"][0]["excerpt"], c.evidence[0].excerpt);
    assert_eq!(q["policy"]["allow_inference"], false);
    assert_eq!(
        q["evidence"]["line_map"][0]["lines"],
        json!([
            {"number":5,"text":"let x = 1;"},
            {"number":6,"text":"use_value(x);"}
        ])
    );
    assert!(q["response_schema"].is_object());
}

#[test]
fn historical_camera_failures_remain_semantically_unapproved_even_with_valid_citations() {
    let camera: Context =
        serde_json::from_str(include_str!("fixtures/camera-context.json")).unwrap();
    for original in [
        include_str!("fixtures/camera-legacy-01.txt"),
        include_str!("fixtures/camera-legacy-02.txt"),
    ] {
        assert_eq!(
            claims::check(&camera, original).unwrap().mechanical_status,
            "rejected"
        );
    }
    // These assertions model the documented failures, not a semantic classifier.
    for unsupported in [
        "Converte para coordenadas no mundo.",
        "Obtém a origem no espaço da câmera.",
    ] {
        let mut r = response();
        r["claims"][0]["citations"] = json!([{"evidence_id":"E1","path":"src/camera.rs","start_line":86,"end_line":86,"quote":"        let direction = (pixel - origin).normalize();"}]);
        r["claims"][0]["text"] = json!(unsupported);
        let report = claims::check(&camera, &r.to_string()).unwrap();
        assert_eq!(report.mechanical_status, "passed");
        assert_eq!(report.semantic_status, "pending");
        assert!(!report.accepted);
    }
}

#[test]
fn limits_and_project_instructions_are_added_only_when_present() {
    let plain: Value = serde_json::from_str(&claims::query(&context(), "Where?").unwrap()).unwrap();
    assert!(plain["evidence"].get("limits").is_none());
    assert!(plain.get("project_instructions").is_none());
    let mut c = context();
    c.limits = vec!["Edition com 2 diagnósticos.".into()];
    c.project_instructions = vec!["Cite o arquivo.".into()];
    let q: Value = serde_json::from_str(&claims::query(&c, "Where?").unwrap()).unwrap();
    assert_eq!(q["evidence"]["limits"], json!(["Edition com 2 diagnósticos."]));
    assert_eq!(q["project_instructions"], json!(["Cite o arquivo."]));
    // The fixed contract keeps its order; the notes about the extra parts come after it.
    let fixed = plain["instructions"].as_array().unwrap();
    let extended = q["instructions"].as_array().unwrap();
    assert_eq!(&extended[..fixed.len()], &fixed[..]);
    assert_eq!(extended.len(), fixed.len() + 2);
    // A context round-trips with its new fields and stays valid.
    let back: Context = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
    assert_eq!(back.project_instructions, c.project_instructions);
}

#[test]
fn only_a_single_plain_or_json_fence_is_extracted() {
    assert_eq!(claims::extract_fenced("```json\n{\"a\":1}\n```"), Some("{\"a\":1}\n"));
    assert_eq!(claims::extract_fenced("  ```\n{}\n```\n"), Some("{}\n"));
    for refused in [
        "{}",
        "Aqui está:\n```json\n{}\n```",
        "```json\n{}\n```\nPronto.",
        "```rust\n{}\n```",
        "```json\n{}\n```\n```json\n{}\n```",
        "```json {}```",
    ] {
        assert_eq!(claims::extract_fenced(refused), None, "{refused:?}");
    }
    // check stays strict: a fenced answer is rejected unless the caller extracts it first.
    let fenced = format!("```json\n{}\n```", response());
    assert_eq!(claims::check(&context(), &fenced).unwrap().mechanical_status, "rejected");
    let body = claims::extract_fenced(&fenced).unwrap();
    assert_eq!(claims::check(&context(), body).unwrap().mechanical_status, "passed");
}

#[test]
fn strict_text_rejects_lines_and_code_the_claim_does_not_cite() {
    // A real Sonnet answer: line 88 and `Ray::new(origin, direction)` are stated, never cited.
    let strict: Context = serde_json::from_str(include_str!("fixtures/camera-studio-context.json")).unwrap();
    let sonnet = include_str!("fixtures/camera-studio-sonnet.txt");
    let report = claims::check(&strict, sonnet).unwrap();
    let issues: Vec<_> = report.issues.iter().map(|i| i.code.as_str()).collect();
    assert_eq!(issues, ["TEXT_CITES_UNCITED_LINE", "TEXT_QUOTES_UNCITED_CODE"]);
    // Without strict_text the same answer passes, as it did in the studio.
    let mut lenient: Context = serde_json::from_str(include_str!("fixtures/camera-studio-context.json")).unwrap();
    lenient.strict_text = false;
    assert_eq!(claims::check(&lenient, sonnet).unwrap().mechanical_status, "passed");

    // Citing line 88 fixes both: the line is covered and the call appears in the cited lines.
    let mut fixed: Value = serde_json::from_str(sonnet).unwrap();
    fixed["claims"][0]["citations"].as_array_mut().unwrap().push(json!({
        "evidence_id": "E1", "path": "src/camera.rs", "start_line": 88, "end_line": 88,
        "quote": "        Ray::new(origin, direction)"}));
    assert_eq!(claims::check(&strict, &fixed.to_string()).unwrap().mechanical_status, "passed");

    // The cited source decides, not the model's quote: a wrong quote cannot vouch for the text.
    let mut r = response();
    r["claims"][0]["text"] = json!("A linha 5 faz `let x = 2;`.");
    r["claims"][0]["citations"][0]["quote"] = json!("let x = 2;");
    let mut c = context();
    c.strict_text = true;
    assert_eq!(codes(&c, &r), ["TEXT_QUOTES_UNCITED_CODE", "QUOTE_MISMATCH"]);
    // The query announces the rule only when it applies.
    let q: Value = serde_json::from_str(&claims::query(&c, "Where?").unwrap()).unwrap();
    assert_eq!(q["strict_text"], true);
    assert!(q["instructions"].as_array().unwrap().last().unwrap().as_str().unwrap().starts_with("Com strict_text=true"));
    assert!(serde_json::from_str::<Value>(&claims::query(&context(), "Where?").unwrap()).unwrap().get("strict_text").is_none());
}

#[test]
fn strict_text_lets_a_lacuna_name_in_backticks_what_the_evidence_calls() {
    // A real Sonnet answer (studio, chain turn): the LACUNAs follow name_gaps and write
    // `World::intersect_world`, `Material::lighting`... in backticks. They cite nothing, yet the
    // names are in the evidence, where shade_hit and color_at call them.
    let c: Context = serde_json::from_str(include_str!("fixtures/world-chain-context.json")).unwrap();
    assert!(c.strict_text && c.name_gaps);
    let sonnet = include_str!("fixtures/world-chain-sonnet.txt");
    assert_eq!(claims::check(&c, sonnet).unwrap().mechanical_status, "passed");

    // Still rejected in a LACUNA: a name the evidence never shows, and code that is not a name.
    let mut r: Value = serde_json::from_str(sonnet).unwrap();
    let lacuna = r["claims"].as_array().unwrap().iter().position(|c| c["kind"] == "LACUNA").unwrap();
    for text in [
        "Falta a declaração de `World::invented_function`.",
        "Falta ver se `self.inverses[i]` é usado.",
        "Falta ver `intersect_world(ray)`.",
    ] {
        r["claims"][lacuna]["text"] = json!(text);
        assert_eq!(codes(&c, &r), ["TEXT_QUOTES_UNCITED_CODE"], "{text}");
    }
    // Names seen in the evidence, with or without owner and call parentheses.
    r["claims"][lacuna]["text"] = json!("Faltam `intersect_world`, `comps.schlick()` e `World::reflected_color`.");
    assert!(codes(&c, &r).is_empty());
    // A FACT must still cite what it quotes, even a name seen elsewhere in the evidence.
    r["claims"][0]["text"] = json!("shade_hit chama `reflected_color` na linha 48.");
    assert_eq!(codes(&c, &r), ["TEXT_QUOTES_UNCITED_CODE"]);
}

#[test]
fn strict_text_rejects_a_line_that_does_not_hold_the_code_the_sentence_names() {
    // The qwen answer of the 30/10 rehearsal: the whole loop is cited (44–57), so line 46 is
    // covered, but `zone_of` is on line 51, not on line 46.
    let excerpt = "def daily_report(\n    for delivery in deliveries:\n        address = address_of(delivery)\n        rows.append(\n            zone=zone_of(address),\n            driver_name=driver_name(drivers, delivery.driver_id),\n        )";
    let c: Context = serde_json::from_value(json!({
        "schema_version": 1, "policy": {"allow_inference": false, "allow_hypothesis": false}, "strict_text": true,
        "evidence": [{"id": "E", "path": "app/report.py", "start_line": 43, "end_line": 49, "excerpt": excerpt,
            "symbols": [{"name": "daily_report", "declaration_line": 43, "name_column": 5, "end_line": 49}]}]
    }))
    .unwrap();
    let claim = |text: &str| json!({"schema_version": 1, "claims": [{"id": "C1", "kind": "FACT", "text": text,
        "citations": [{"evidence_id": "E", "path": "app/report.py", "start_line": 43, "end_line": 49,
            "quote": excerpt}], "premises": [], "verification_plan": null}]});
    let rejected = |text: &str| codes(&c, &claim(text)) == ["TEXT_LINE_LACKS_NAMED_CODE"];
    assert!(rejected("Em seguida, zone_of é chamada para obter a zona (app/report.py:46)."));
    assert!(rejected("A linha 46 chama `driver_name`."));
    // Passing: the named code is on the line, or on one of the sentence's lines.
    assert!(codes(&c, &claim("Na linha 47, zone_of(address) lê a zona.")).is_empty());
    assert!(codes(&c, &claim("A linha 45 chama address_of, dentro do laço da linha 44.")).is_empty());
    // Not judged: the subject on other lines, plain words that are also names, no line at all.
    assert!(codes(&c, &claim("daily_report percorre as entregas nas linhas 44 a 46.")).is_empty());
    assert!(codes(&c, &claim("Na linha 46, cada address vira uma linha do relatório.")).is_empty());
    assert!(codes(&c, &claim("zone_of é chamada a cada volta.")).is_empty());
    // A sentence is judged on its own: the next one's line does not vouch for this one.
    assert!(rejected("A linha 47 chama zone_of. A linha 46 chama driver_name."));
}

#[test]
fn precise_location_refuses_the_whole_function_as_the_operation() {
    // The sphere case: the answer named the function and called all of it the operation.
    let (mut c, mut r) = located();
    r["claims"][0]["location"]["operation_start_line"] = json!(10);
    r["claims"][0]["location"]["operation_end_line"] = json!(12);
    r["claims"][0]["citations"] = json!([{"evidence_id":"S","path":"other.lang","start_line":10,"end_line":12,
        "quote":"function first() {\n  act();\n}"}]);
    assert!(codes(&c, &r).is_empty(), "without the rule the whole function passes");
    c.precise_location = true;
    assert_eq!(codes(&c, &r), ["LOCATION_OPERATION_INCLUDES_DECLARATION"]);
    // Dropping only the declaration line is still the whole function (the real qwen retry).
    r["claims"][0]["location"]["operation_start_line"] = json!(11);
    assert_eq!(codes(&c, &r), ["LOCATION_OPERATION_IS_WHOLE_BODY"]);
    // Pointing at the body passes.
    let (mut c, r) = located();
    c.precise_location = true;
    assert!(codes(&c, &r).is_empty());
    // A one-line symbol has no body apart from its declaration line.
    let one_line: Context = serde_json::from_value(json!({
        "schema_version":1,"require_location":true,"precise_location":true,
        "policy":{"allow_inference":false,"allow_hypothesis":false},
        "evidence":[{"id":"S","path":"o.lang","start_line":1,"end_line":1,"excerpt":"function f() { return 1; }",
            "symbols":[{"name":"f","declaration_line":1,"name_column":10,"end_line":1}]}]})).unwrap();
    let answer = json!({"schema_version":1,"claims":[{"id":"C1","kind":"FACT","text":"f returns 1.","premises":[],"verification_plan":null,
        "location":{"evidence_id":"S","path":"o.lang","symbol_name":"f","declaration_line":1,"operation_start_line":1,"operation_end_line":1},
        "citations":[{"evidence_id":"S","path":"o.lang","start_line":1,"end_line":1,"quote":"function f() { return 1; }"}]}]});
    assert!(codes(&one_line, &answer).is_empty());
    // A one-line body (Python `def f():` then `return 1`) is the only possible operation.
    let short: Context = serde_json::from_value(json!({
        "schema_version":1,"require_location":true,"precise_location":true,
        "policy":{"allow_inference":false,"allow_hypothesis":false},
        "evidence":[{"id":"S","path":"f.py","start_line":1,"end_line":2,"excerpt":"def f():\n    return 1",
            "symbols":[{"name":"f","declaration_line":1,"name_column":5,"end_line":2}]}]})).unwrap();
    let answer = json!({"schema_version":1,"claims":[{"id":"C1","kind":"FACT","text":"f returns 1.","premises":[],"verification_plan":null,
        "location":{"evidence_id":"S","path":"f.py","symbol_name":"f","declaration_line":1,"operation_start_line":2,"operation_end_line":2},
        "citations":[{"evidence_id":"S","path":"f.py","start_line":1,"end_line":2,"quote":"def f():\n    return 1"}]}]});
    assert!(codes(&short, &answer).is_empty());
    // The query announces the rule only when it applies.
    let q: Value = serde_json::from_str(&claims::query(&one_line, "Where?").unwrap()).unwrap();
    assert_eq!(q["precise_location"], true);
    assert!(q["instructions"].as_array().unwrap().iter().any(|i| i.as_str().unwrap().starts_with("Com precise_location=true")));
    assert!(serde_json::from_str::<Value>(&claims::query(&located().0, "Where?").unwrap()).unwrap().get("precise_location").is_none());
}

fn patching() -> (Context, Value) {
    let c: Context = serde_json::from_value(json!({
        "schema_version": 1, "allow_patch": true,
        "policy": {"allow_inference": false, "allow_hypothesis": true},
        "evidence": [{"id": "E1", "path": "src/a.rs", "start_line": 10, "end_line": 13,
            "excerpt": "fn total(xs: &[u64]) -> u64 {\n    let v: Vec<u64> = xs.to_vec();\n    v.iter().sum()\n}"}]
    }))
    .unwrap();
    let r = json!({"schema_version": 1, "claims": [{
        "id": "H1", "kind": "HYPOTHESIS", "text": "Somar direto em xs evita a cópia de to_vec.",
        "citations": [{"evidence_id": "E1", "path": "src/a.rs", "start_line": 11, "end_line": 12,
            "quote": "    let v: Vec<u64> = xs.to_vec();\n    v.iter().sum()"}],
        "premises": [], "verification_plan": "cargo bench --bench total, antes e depois",
        "patch": "--- a/src/a.rs\n+++ b/src/a.rs\n@@ -10,4 +10,3 @@\n fn total(xs: &[u64]) -> u64 {\n-    let v: Vec<u64> = xs.to_vec();\n-    v.iter().sum()\n+    xs.iter().sum()\n }\n"}]});
    (c, r)
}

#[test]
fn a_patch_is_checked_line_by_line_against_the_evidence_and_never_approved() {
    let (c, r) = patching();
    let report = claims::check(&c, &r.to_string()).unwrap();
    assert_eq!((report.mechanical_status, report.accepted, report.semantic_status), ("passed", false, "pending"));
    let edit = |f: &dyn Fn(&mut Value)| {
        let mut v = r.clone();
        f(&mut v);
        codes(&c, &v)
    };
    let patch = |v: &mut Value, from: &str, to: &str| {
        let p = v["claims"][0]["patch"].as_str().unwrap().replace(from, to);
        v["claims"][0]["patch"] = json!(p);
    };
    // An old line that is not the evidence text, a hunk beyond the evidence, another file,
    // counts that disagree with the header and text that is not a diff.
    assert_eq!(edit(&|v| patch(v, "-    v.iter().sum()", "-    v.iter().sum::<u64>()")), ["PATCH_DOES_NOT_APPLY"]);
    assert_eq!(edit(&|v| patch(v, "@@ -10,4 +10,3 @@", "@@ -11,4 +11,3 @@")), ["PATCH_OUTSIDE_EVIDENCE"]);
    assert_eq!(edit(&|v| patch(v, "src/a.rs", "src/b.rs")), ["PATCH_UNKNOWN_PATH"]);
    assert_eq!(edit(&|v| patch(v, "@@ -10,4 +10,3 @@", "@@ -10,5 +10,3 @@")), ["PATCH_MALFORMED"]);
    assert_eq!(edit(&|v| v["claims"][0]["patch"] = json!("troque to_vec por iter")), ["PATCH_MALFORMED"]);
    // Removed lines must be cited by the same claim.
    assert_eq!(edit(&|v| {
        v["claims"][0]["citations"][0]["end_line"] = json!(11);
        v["claims"][0]["citations"][0]["quote"] = json!("    let v: Vec<u64> = xs.to_vec();");
    }), ["PATCH_CHANGES_UNCITED_LINES"]);
    // Only a HYPOTHESIS proposes a change, and only when the context allows it.
    assert_eq!(edit(&|v| { v["claims"][0]["kind"] = json!("FACT"); v["claims"][0]["verification_plan"] = Value::Null; }), ["PATCH_REQUIRES_HYPOTHESIS"]);
    let mut closed = patching().0;
    closed.allow_patch = false;
    assert_eq!(codes(&closed, &r), ["PERMISSION_NOT_GRANTED:patch"]);
    // The query announces the field only when allowed; otherwise it stays as before.
    let open: Value = serde_json::from_str(&claims::query(&c, "Como evitar a cópia?").unwrap()).unwrap();
    assert_eq!(open["allow_patch"], true);
    assert_eq!(open["response_schema"]["properties"]["claims"]["items"]["properties"]["patch"]["type"], json!(["string", "null"]));
    let plain: Value = serde_json::from_str(&claims::query(&closed, "Como evitar a cópia?").unwrap()).unwrap();
    assert!(plain.get("allow_patch").is_none());
    assert!(plain["response_schema"]["properties"]["claims"]["items"]["properties"].get("patch").is_none());
}

/// A field cached in a struct: one insertion in the struct, one replacement in the method.
fn editing() -> (Context, Value) {
    let c: Context = serde_json::from_value(json!({
        "schema_version": 1, "allow_edits": true,
        "policy": {"allow_inference": false, "allow_hypothesis": true},
        "evidence": [
            {"id": "E1", "path": "src/a.rs", "start_line": 1, "end_line": 3,
                "excerpt": "pub struct Cam {\n    pub m: f64,\n}"},
            {"id": "E2", "path": "src/a.rs", "start_line": 10, "end_line": 12,
                "excerpt": "    fn ray(&self) -> f64 {\n        1.0 / self.m\n    }"}]
    }))
    .unwrap();
    let r = json!({"schema_version": 1, "claims": [{
        "id": "H1", "kind": "HYPOTHESIS", "text": "Guardar o inverso num campo evita a divisão a cada chamada.",
        "citations": [{"evidence_id": "E2", "path": "src/a.rs", "start_line": 11, "end_line": 11, "quote": "        1.0 / self.m"}],
        "premises": [], "verification_plan": "Medir ray antes e depois e comparar os resultados.",
        "edits": [
            {"path": "src/a.rs", "op": "replace", "start_line": 11, "end_line": 11, "new_lines": ["        self.inv"]},
            {"path": "src/a.rs", "op": "insert_after", "start_line": 2, "end_line": 2, "new_lines": ["    pub inv: f64,"]}]}]});
    (c, r)
}

#[test]
fn a_diff_reaching_the_end_of_a_file_without_a_final_line_break_says_so() {
    let (mut c, r) = editing();
    // E2 (lines 10-12) is the end of src/a.rs, and the file has no line break after `}`.
    c.evidence[1].ends_file = true;
    let response: claims::Response = serde_json::from_value(r).unwrap();
    let diff = claims::edits_diff(&c, &response.claims[0]).unwrap();
    assert!(diff.ends_with("@@ -10,3 +11,3 @@\n     fn ray(&self) -> f64 {\n-        1.0 / self.m\n+        self.inv\n     }\n\\ No newline at end of file\n"), "{diff}");
    // The first block is not the end of the file: no marker there.
    assert_eq!(diff.matches("No newline").count(), 1);
}

#[test]
fn edits_are_checked_against_the_evidence_and_derive_a_diff() {
    let (c, r) = editing();
    let report = claims::check(&c, &r.to_string()).unwrap();
    assert_eq!((report.mechanical_status, report.accepted), ("passed", false));
    // The diff follows file order, shifting new line numbers by the edits above.
    let response: claims::Response = serde_json::from_value(r.clone()).unwrap();
    let diff = claims::edits_diff(&c, &response.claims[0]).unwrap();
    // Hunks carry up to three context lines on both sides, within the evidence block, as
    // `git apply` expects.
    assert_eq!(diff, "--- a/src/a.rs\n+++ b/src/a.rs\n@@ -1,3 +1,4 @@\n pub struct Cam {\n     pub m: f64,\n+    pub inv: f64,\n }\n@@ -10,3 +11,3 @@\n     fn ray(&self) -> f64 {\n-        1.0 / self.m\n+        self.inv\n     }\n");
    // The derived diff is one the patch checker accepts against the same evidence.
    let mut as_patch = r.clone();
    as_patch["claims"][0].as_object_mut().unwrap().remove("edits");
    as_patch["claims"][0]["patch"] = json!(diff);
    as_patch["claims"][0]["citations"].as_array_mut().unwrap().push(json!(
        {"evidence_id": "E1", "path": "src/a.rs", "start_line": 2, "end_line": 2, "quote": "    pub m: f64,"}));
    let mut patching = editing().0;
    patching.allow_patch = true;
    assert_eq!(codes(&patching, &as_patch), Vec::<String>::new());

    let edit = |f: &dyn Fn(&mut Value)| {
        let mut v = r.clone();
        f(&mut v);
        codes(&c, &v)
    };
    let e = |v: &mut Value, i: usize, field: &str, value: Value| v["claims"][0]["edits"][i][field] = value;
    assert_eq!(edit(&|v| e(v, 0, "op", json!("swap"))), ["EDITS_MALFORMED"]);
    assert_eq!(edit(&|v| e(v, 1, "end_line", json!(3))), ["EDITS_MALFORMED"]);
    assert_eq!(edit(&|v| e(v, 0, "new_lines", json!(["a\nb"]))), ["EDITS_MALFORMED"]);
    assert_eq!(edit(&|v| { e(v, 0, "start_line", json!(5)); e(v, 0, "end_line", json!(5)); }), ["EDITS_OUTSIDE_EVIDENCE"]);
    assert_eq!(edit(&|v| e(v, 1, "path", json!("src/b.rs"))), ["EDITS_UNKNOWN_PATH"]);
    // Replaced lines must be cited; a replacement must change something; edits do not overlap.
    assert_eq!(edit(&|v| { e(v, 0, "start_line", json!(10)); }), ["EDITS_CHANGE_UNCITED_LINES", "EDITS_UNBALANCED"]);
    // Replacing the line that closes a block with a field, a slip a local model made: the brace
    // goes missing and the edit is refused even when the line is cited.
    assert_eq!(edit(&|v| {
        e(v, 0, "start_line", json!(12)); e(v, 0, "end_line", json!(12)); e(v, 0, "new_lines", json!(["        inv: 1.0,"]));
        v["claims"][0]["citations"][0] = json!({"evidence_id": "E2", "path": "src/a.rs", "start_line": 12, "end_line": 12, "quote": "    }"});
    }), ["EDITS_UNBALANCED"]);
    // insert_before puts the lines above the anchor, which stays.
    let mut before = r.clone();
    before["claims"][0]["edits"][1] = json!({"path": "src/a.rs", "op": "insert_before", "start_line": 3, "end_line": 3, "new_lines": ["    pub inv: f64,"]});
    let response: claims::Response = serde_json::from_value(before).unwrap();
    // Before the closing brace is the same place as after the last field: the same diff.
    assert_eq!(claims::edits_diff(&c, &response.claims[0]).unwrap(), diff);
    assert_eq!(edit(&|v| e(v, 0, "new_lines", json!(["        1.0 / self.m"]))), ["EDITS_NO_CHANGE"]);
    assert_eq!(edit(&|v| { e(v, 1, "start_line", json!(11)); e(v, 1, "end_line", json!(11)); }), ["EDITS_OVERLAP"]);
    // Only a HYPOTHESIS proposes edits, and only when the context allows them.
    assert_eq!(edit(&|v| { v["claims"][0]["kind"] = json!("FACT"); v["claims"][0]["verification_plan"] = Value::Null; }), ["EDITS_REQUIRE_HYPOTHESIS"]);
    let mut closed = editing().0;
    closed.allow_edits = false;
    assert_eq!(codes(&closed, &r), ["PERMISSION_NOT_GRANTED:edits"]);
    // The query announces edits, and that they count as the explicit request for a hypothesis.
    let open: Value = serde_json::from_str(&claims::query(&c, "Como evitar a divisão?").unwrap()).unwrap();
    assert_eq!(open["allow_edits"], true);
    assert_eq!(open["response_schema"]["properties"]["claims"]["items"]["properties"]["edits"]["items"]["properties"]["op"]["enum"], json!(["replace", "rewrite", "insert_before", "insert_after"]));
    assert!(open["instructions"].as_array().unwrap().iter().any(|i| i.as_str().unwrap().contains("vale como o pedido explícito de hipótese")));
    let plain: Value = serde_json::from_str(&claims::query(&closed, "Como evitar a divisão?").unwrap()).unwrap();
    assert!(plain.get("allow_edits").is_none());
}

#[test]
fn a_rewrite_restates_a_declaration_and_shows_only_what_changed() {
    let (c, mut r) = editing();
    // The whole method restated, with one line changed; only its first line is cited.
    r["claims"][0]["citations"] = json!([{"evidence_id": "E2", "path": "src/a.rs", "start_line": 10, "end_line": 10, "quote": "    fn ray(&self) -> f64 {"}]);
    r["claims"][0]["edits"] = json!([{"path": "src/a.rs", "op": "rewrite", "start_line": 10, "end_line": 12,
        "new_lines": ["    fn ray(&self) -> f64 {", "        self.inv", "    }"]}]);
    assert_eq!(codes(&c, &r), Vec::<String>::new());
    let response: claims::Response = serde_json::from_value(r.clone()).unwrap();
    assert_eq!(claims::edits_diff(&c, &response.claims[0]).unwrap(),
        "--- a/src/a.rs\n+++ b/src/a.rs\n@@ -10,3 +10,3 @@\n     fn ray(&self) -> f64 {\n-        1.0 / self.m\n+        self.inv\n     }\n");
    // The claim still cites something, as any hypothesis, but not each rewritten line.
    let mut elsewhere = r.clone();
    elsewhere["claims"][0]["citations"] = json!([{"evidence_id": "E2", "path": "src/a.rs", "start_line": 11, "end_line": 11, "quote": "        1.0 / self.m"}]);
    assert_eq!(codes(&c, &elsewhere), Vec::<String>::new());
    // A rewrite that drops the closing brace is refused.
    let mut open = r.clone();
    open["claims"][0]["edits"][0]["new_lines"] = json!(["    fn ray(&self) -> f64 {", "        self.inv"]);
    assert_eq!(codes(&c, &open), ["EDITS_UNBALANCED"]);
    // A rewrite that changes nothing proposes nothing.
    let mut same = r.clone();
    same["claims"][0]["edits"][0]["new_lines"] = json!(["    fn ray(&self) -> f64 {", "        1.0 / self.m", "    }"]);
    assert_eq!(codes(&c, &same), ["EDITS_NO_CHANGE"]);
    // With the caller's symbol records, a rewrite must end where the declaration ends. A local
    // model rewrote only the signature line with the new body: the old body stayed after it,
    // the delimiters still balanced, and the change did not compile.
    let mut v = serde_json::to_value(&c).unwrap();
    v["evidence"][1]["symbols"] = json!([{"name": "ray", "declaration_line": 10, "name_column": 8, "end_line": 12}]);
    let located: Context = serde_json::from_value(v).unwrap();
    assert_eq!(codes(&located, &r), Vec::<String>::new());
    let mut short = r.clone();
    short["claims"][0]["edits"][0]["end_line"] = json!(10);
    short["claims"][0]["edits"][0]["new_lines"] = json!(["    fn ray(&self) -> f64 {", "        self.inv"]);
    assert_eq!(codes(&located, &short), ["EDITS_REWRITE_NOT_WHOLE_DECLARATION"]);
}

#[test]
fn compact_items_carry_each_excerpt_once() {
    let context = |compact: bool| {
        let mut context: Context = serde_json::from_value(serde_json::json!({
            "schema_version": 1,
            "policy": { "allow_inference": false, "allow_hypothesis": false },
            "evidence": [{ "id": "E1", "path": "a.rs", "start_line": 3, "end_line": 4, "excerpt": "fn a() {\n}" }],
        })).unwrap();
        context.compact_items = compact;
        context
    };
    let parsed = |compact: bool| -> serde_json::Value { serde_json::from_str(&claims::query(&context(compact), "Onde?").unwrap()).unwrap() };
    assert_eq!(parsed(false)["evidence"]["items"][0]["excerpt"], "fn a() {\n}");
    let compact = parsed(true);
    assert_eq!(compact["evidence"]["items"][0].get("excerpt"), None);
    assert_eq!(compact["evidence"]["items"][0]["path"], "a.rs");
    assert_eq!(compact["evidence"]["line_map"][0]["lines"][1]["text"], "}");
    assert_eq!(compact["evidence"]["line_map"][0]["lines"][1]["number"], 4);
}

/// Every code the mechanical check gives goes out as a refusal of the catalog (RD-54, RD-60);
/// the four permission codes are one, with the permission in the details (RD-104).
#[test]
fn every_check_code_is_a_refusal_of_the_catalog() {
    use librarian_core::catalog::{Id, Kind};
    const CODES: [&str; 44] = ["invalid_response_schema", "invalid_version_or_empty_claims", "invalid_or_duplicate_claim",
        "inference_not_allowed", "hypothesis_not_allowed", "edits_not_allowed", "patch_not_allowed",
        "missing_premises", "missing_verification_plan", "unexpected_premises", "unexpected_verification_plan",
        "missing_citation", "unknown_evidence", "wrong_path", "citation_out_of_range", "quote_mismatch",
        "missing_location", "location_requires_fact", "location_unknown_evidence", "location_wrong_path", "location_unknown_symbol",
        "location_operation_out_of_range", "location_operation_includes_declaration", "location_operation_is_whole_body",
        "location_declaration_not_cited", "location_operation_not_cited",
        "edits_malformed", "edits_outside_evidence", "edits_unknown_path", "edits_require_hypothesis", "edits_change_uncited_lines",
        "edits_no_change", "edits_rewrite_not_whole_declaration", "edits_unbalanced", "edits_overlap",
        "patch_requires_hypothesis", "patch_malformed", "patch_outside_evidence", "patch_unknown_path", "patch_does_not_apply",
        "patch_changes_uncited_lines", "text_cites_uncited_line", "text_quotes_uncited_code", "text_line_lacks_named_code"];
    for code in CODES {
        let issue = claims::Issue::new(None, code);
        let id = Id::parse(&issue.code).unwrap_or_else(|| panic!("{code}: {} is not in the catalog", issue.code));
        assert_eq!(id.kind(), Kind::Refusal, "{code}");
        assert_eq!(issue.details.is_some(), code.ends_with("_not_allowed"), "{code}");
    }
}
