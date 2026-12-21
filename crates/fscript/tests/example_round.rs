#![cfg(test)]

//! CLI regressions derived from docs/EXAMPLE_ROUND_FINDINGS.md.
//! Run the outstanding defect probes with `cargo test -p fscript --test example_round -- --ignored`.

#[path = "../../../tests/support/std_dir.rs"]
mod std_dir;

use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

struct Studio(PathBuf);

impl Studio {
    fn new(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("fscript-example-round-{tag}-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }

    fn write(&self, name: &str, contents: impl AsRef<[u8]>) {
        fs::write(self.0.join(name), contents).unwrap();
    }

    fn invoke(&self, args: &[&str]) -> std::process::Output {
        Command::new(env!("CARGO_BIN_EXE_fscript"))
            .current_dir(&self.0)
            .env_remove("FS_STD_DIR")
            .env_remove("FS_STD_CORPUS")
            .args(args)
            .output()
            .unwrap()
    }

    fn run(&self, args: &[&str], exit: i32) -> String {
        let out = self.invoke(args);
        let stdout = String::from_utf8(out.stdout).unwrap();
        assert_eq!(out.status.code(), Some(exit), "{args:?}\n{stdout}\n{}", String::from_utf8_lossy(&out.stderr));
        stdout
    }

    fn json(&self, args: &[&str], exit: i32) -> Value {
        serde_json::from_str(&self.run(args, exit)).unwrap()
    }

    fn bounds_report(&self, source: &str, exit: i32) -> Value {
        self.write("studio.fs", source);
        let r = self.json(&["lint", "--no-std", "--format", "json", "studio.fs"], exit);
        assert_eq!(r["file_errors"], json!([]));
        assert_eq!(r["truncated_files"], json!([]));
        assert_eq!(r["summary"]["recovered_files"], 0, "{r}");
        r
    }
}

impl Drop for Studio {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const HEADER: &str = "FeatureScript 3132;\nimport(path : \"onshape/std/common.fs\", version : \"3132.0\");";
const DIALOG: &str = r#"annotation { "Feature Type Name" : "Probe" }"#;
const BAD: &str = "{ (meter) : [0, 1, 2], (inch) : [1, 2, 3] } as LengthBoundSpec";
const GOOD: &str = "{ (meter) : [0, 1, 2], (inch) : 1 } as LengthBoundSpec";

fn studio_source(declarations: &str, annotation: &str, params: &[(&str, &str)]) -> String {
    let mut pre = String::new();
    for (name, bounds) in params {
        pre.push_str(&format!("        annotation {{ \"Name\" : \"{name}\" }}\n        isLength(definition.{name}, {bounds});\n"));
    }
    format!(
        "{HEADER}
{declarations}
{annotation}
export const probe = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {{
{pre}    }}
    {{}});"
    )
}

fn findings<'a>(r: &'a Value, rule: &str, severity: &str) -> Vec<&'a Value> {
    r["diagnostics"].as_array().unwrap().iter().filter(|d| d["rule"] == rule && d["severity"] == severity).collect()
}

// F2/F3. Hold the map entries fixed and vary each of the three syntactic
// differences independently. Only tagged literals can get a value-only info.
#[test]
fn quantity_shape_errors_depend_on_dialog_context() {
    let s = Studio::new("dialog");
    let raw_map = BAD.strip_suffix(" as LengthBoundSpec").unwrap();
    for (spec, tagged) in [(BAD, true), (raw_map, false)] {
        for (declaration, arg) in [(String::new(), spec), (format!("const B = {spec};"), "B")] {
            for (annotation, exit) in [("", 0), (DIALOG, 1)] {
                let src = studio_source(&declaration, annotation, &[("bore", arg)]);
                let r = s.bounds_report(&src, exit);
                let errors = findings(&r, "bound-spec-shape", "error");
                assert_eq!(errors.len(), usize::from(exit == 1), "{src}\n{r}");
                assert_eq!(findings(&r, "precondition-analysis-failed", "error").len(), errors.len(), "{r}");
                if let Some(d) = errors.first() {
                    assert!(d["message"].as_str().unwrap().starts_with("definition.bore:"), "{d}");
                    assert_eq!(d["byte_start"], src.find("[1, 2, 3]").unwrap(), "{d}");
                } else {
                    assert_eq!(findings(&r, "bound-spec-shape", "info").len(), usize::from(tagged), "{r}");
                }
            }
        }
    }
}

#[test]
fn a_spec_used_only_as_a_value_keeps_its_advisory() {
    let s = Studio::new("value-only");
    let src = studio_source(&format!("export const VALUE = {BAD};"), DIALOG, &[("bore", GOOD)]);
    let r = s.bounds_report(&src, 0);
    let infos = findings(&r, "bound-spec-shape", "info");
    assert_eq!(infos.len(), 1, "{r}");
    assert_eq!(infos[0]["byte_start"], src.find("[1, 2, 3]").unwrap());
}

#[test]
fn parentheses_do_not_add_a_second_diagnosis() {
    let s = Studio::new("parentheses");
    for arg in [BAD.to_owned(), format!("({BAD})"), format!("(({BAD}))")] {
        let r = s.bounds_report(&studio_source("", DIALOG, &[("bore", &arg)]), 1);
        assert_eq!(findings(&r, "bound-spec-shape", "error").len(), 1, "{r}");
        assert!(findings(&r, "bound-spec-shape", "info").is_empty(), "{arg}\n{r}");
    }
}

fn shared_spec() -> String {
    studio_source(&format!("const B = {BAD};\nconst ALIAS = B;"), DIALOG, &[("bore", "B"), ("outer", "ALIAS")])
}

#[test]
fn direct_and_aliased_uses_keep_each_parameter_error() {
    let s = Studio::new("aliases");
    let src = shared_spec();
    let r = s.bounds_report(&src, 1);
    let errors = findings(&r, "bound-spec-shape", "error");
    assert_eq!(errors.len(), 2, "{r}");
    for parameter in ["bore", "outer"] {
        assert!(
            errors.iter().any(|d| d["message"].as_str().unwrap().starts_with(&format!("definition.{parameter}:"))
                && d["byte_start"] == src.find("[1, 2, 3]").unwrap()),
            "{r}"
        );
    }
    assert_eq!(findings(&r, "precondition-analysis-failed", "error").len(), 1, "{r}");
    assert!(findings(&r, "bound-spec-shape", "info").is_empty(), "{r}");
}

#[test]
fn sarif_can_track_each_parameter_using_a_shared_spec() {
    let s = Studio::new("fingerprints");
    s.write("studio.fs", shared_spec());
    let r = s.json(&["lint", "studio.fs", "--no-std", "--format", "sarif"], 1);
    let results = r["runs"][0]["results"].as_array().unwrap();
    let fingerprint = |name: &str| {
        let d = results
            .iter()
            .find(|d| {
                d["level"] == "error"
                    && d["ruleId"] == "bound-spec-shape"
                    && d["message"]["text"].as_str().unwrap().starts_with(&format!("definition.{name}:"))
            })
            .unwrap();
        d["partialFingerprints"]["fscript/v1"].as_str().unwrap()
    };
    assert_ne!(fingerprint("bore"), fingerprint("outer"));
}

// F4. Use the conflicting value in a dialog so wrong resolution changes an
// observable error, independently of the policy for the collision itself.
#[test]
fn bounds_analysis_uses_the_last_declaration_in_both_orders() {
    let s = Studio::new("duplicates");
    let mut observations = Vec::new();
    for (first, last) in [(BAD, GOOD), (GOOD, BAD)] {
        let src = studio_source(&format!("const B = {first};\nconst B = {last};"), DIALOG, &[("bore", "B")]);
        s.write("studio.fs", src);
        // Both statuses are possible while this defect is outstanding. Collect both
        // reports before checking which order produced the error.
        let out = s.invoke(&["lint", "--no-std", "--format", "json", "studio.fs"]);
        let r: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(r["summary"]["recovered_files"], 0, "{r}");
        let ds = r["diagnostics"].as_array().unwrap();
        assert!(ds.iter().any(|d| d["rule"] == "duplicate-top-level" && d["line"] == 4), "{r}");
        let lines: Vec<_> = findings(&r, "bound-spec-shape", "error").iter().map(|d| d["line"].as_u64().unwrap()).collect();
        observations.push((out.status.code(), lines, findings(&r, "precondition-analysis-failed", "error").len()));
    }
    assert_eq!(observations, [(Some(0), vec![], 0), (Some(1), vec![4], 1)]);
}

const RIBS: &str = include_str!("example_round/patterned_union.fs");
const UNION_TOOLS: &str = r#""tools" : qUnion([base, ribs])"#;
const SPLIT_TOOLS: &str = r#""tools" : ribs, "targets" : base"#;

fn change_once(src: &str, before: &str, after: &str) -> String {
    assert_eq!(src.matches(before).count(), 1, "expected exactly one fixture fragment: {before}");
    src.replacen(before, after, 1)
}

fn operation_report(s: &Studio, source: &str) -> Value {
    let std = std_dir::std_dir().expect("the std copy required by the workspace").canonicalize().unwrap();
    s.write("ribs.fs", source);
    let out = s.invoke(&["lint", "ribs.fs", "--format", "json", "--std", std.to_str().unwrap()]);
    assert!(matches!(out.status.code(), Some(0 | 1)), "{out:?}");
    let r: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(r["file_errors"], json!([]));
    assert_eq!(r["truncated_files"], json!([]));
    assert_eq!(r["summary"]["recovered_files"], 0, "{r}");
    r
}

/// A local function named like a library operation duplicates the import
/// (Onshape says so: "Duplicate top level symbol name", check 54c), nothing
/// references it, and the operation rules do not read its calls: the report
/// holds the duplicate and the unused declaration, at line 4, and nothing else.
/// (Onshape also warns "Multiple declarations for X." at each call, check 54j;
/// that is not reported here.)
fn duplicate_of_import_only(r: &Value, name: &str) {
    let got: Vec<String> = r["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| {
            format!("{} {} {} {}", d["line"], d["severity"].as_str().unwrap(), d["rule"].as_str().unwrap(), d["message"].as_str().unwrap())
        })
        .collect();
    assert_eq!(
        got,
        [
            format!("4 error duplicate-imported-top-level Duplicate top level symbol name '{name}'"),
            format!("4 warning unused-declaration Unused declaration: {name}"),
        ],
        "{r}"
    );
}

// No rule ID exists for these gaps. Require a finding on the relevant call
// and a message about its inputs so an unrelated diagnostic cannot pass a probe.
fn operation_span(src: &str, call: &str) -> std::ops::Range<usize> {
    let start = src.find(call).unwrap();
    start..start.checked_add(src[start..].find("});").unwrap()).unwrap()
}

fn expect_operation_finding(src: &str, report: &Value, call: &str, terms: &[&str]) {
    let span = operation_span(src, call);
    let found = report["diagnostics"].as_array().unwrap().iter().any(|d| {
        let offset = usize::try_from(d["byte_start"].as_u64().unwrap()).unwrap();
        let message = d["message"].as_str().unwrap().to_lowercase();
        span.contains(&offset) && terms.iter().any(|term| message.contains(term))
    });
    assert!(found, "expected a diagnostic for {call} in\n{src}\n{report}");
}

#[test]
fn patterned_tools_are_valid_for_a_union_and_a_scoped_cut() {
    let s = Studio::new("boolean-controls");
    let scoped = change_once(RIBS, UNION_TOOLS, SPLIT_TOOLS);
    let cut = change_once(&scoped, "BooleanOperationType.UNION", "BooleanOperationType.SUBTRACTION");
    for src in [RIBS, &cut] {
        let r = operation_report(&s, src);
        assert_eq!(r["diagnostics"], json!([]), "{r}");
    }
}

#[test]
fn patterned_union_flags_the_base_left_out_of_its_tools() {
    let s = Studio::new("union");
    let src = change_once(RIBS, UNION_TOOLS, SPLIT_TOOLS);
    let r = operation_report(&s, &src);
    expect_operation_finding(&src, &r, "opBoolean(", &["target", "base", "union", "tools"]);
}

#[test]
fn each_literal_pattern_transform_needs_an_instance_name() {
    let s = Studio::new("pattern-names");
    let src = change_once(RIBS, r#"["a", "b"]"#, r#"["a"]"#);
    let r = operation_report(&s, &src);
    expect_operation_finding(&src, &r, "opPattern(", &["instancename", "transform"]);
}

#[test]
fn fused_ribs_use_the_id_of_the_operation_that_created_the_copies() {
    let s = Studio::new("pattern-id");
    let correct = r#"qCreatedBy(id + "copies", EntityType.BODY)"#;
    let typo = r#"qCreatedBy(id + "copy", EntityType.BODY)"#;
    let src = change_once(RIBS, correct, typo);
    let r = operation_report(&s, &src);
    // An implementation may flag either the unused producer or the empty query.
    let producer = operation_span(&src, "opPattern(");
    let start = src.find(typo).unwrap();
    let consumer = start..start.checked_add(typo.len()).unwrap();
    let ds = r["diagnostics"].as_array().unwrap();
    assert!(
        ds.iter().any(|d| {
            let pos = usize::try_from(d["byte_start"].as_u64().unwrap()).unwrap();
            producer.contains(&pos) || consumer.contains(&pos)
        }),
        "{src}\n{r}"
    );
}

#[test]
fn union_targets_included_or_unknown_stay_clean() {
    let s = Studio::new("union-target-controls");
    let included = change_once(RIBS, UNION_TOOLS, r#""tools" : qUnion([base, ribs]), "targets" : base"#);
    let unknown = change_once(&included, r#""targets" : base"#, r#""targets" : qEverything(EntityType.BODY)"#);
    for src in [&included, &unknown] {
        let r = operation_report(&s, src);
        assert_eq!(r["diagnostics"], json!([]), "{r}");
    }
}

#[test]
fn dynamic_arrays_ids_and_helper_producers_stay_unknown() {
    let s = Studio::new("operation-unknowns");
    let names = change_once(RIBS, r#"["a", "b"]"#, "names");
    let names = change_once(&names, "        opPattern(", "        const names = [\"a\"];\n        opPattern(");
    let dynamic_id = change_once(RIBS, r#"qCreatedBy(id + "copies", EntityType.BODY)"#, r#"qCreatedBy(id + suffix, EntityType.BODY)"#);
    let dynamic_id = change_once(&dynamic_id, "        const base =", "        const suffix = toString(1);\n        const base =");
    let helper = change_once(RIBS, "opPattern(context", "customPattern(context");
    let helper = change_once(
        &helper,
        "annotation { \"Feature Type Name\"",
        "function customPattern(context is Context, id is Id, definition is map) { opPattern(context, id, definition); }\n\nannotation { \"Feature Type Name\"",
    );
    for src in [&names, &dynamic_id, &helper] {
        let r = operation_report(&s, src);
        assert_eq!(r["diagnostics"], json!([]), "{r}");
    }
}

#[test]
fn literal_pattern_mismatch_is_diagnosed_inside_control_flow() {
    let s = Studio::new("operation-control-flow");
    let mismatched = change_once(RIBS, r#"["a", "b"]"#, r#"["a"]"#);
    for (src_base, expect_finding) in [(mismatched.as_str(), true), (RIBS, false)] {
        for prefix in ["if (true) {", "for (var i = 0; i < 1; i += 1) {"] {
            let src = change_once(src_base, "        opPattern(context", &format!("        {prefix}\n        opPattern(context"));
            let src = change_once(&src, "        const base =", "        }\n        const base =");
            let r = operation_report(&s, &src);
            let hits = findings(&r, "pattern-instance-name-count", "warning");
            if expect_finding {
                assert_eq!(hits.len(), 1, "{src}\n{r}");
                expect_operation_finding(&src, &r, "opPattern(", &["instancename", "transform"]);
            } else {
                assert_eq!(r["diagnostics"], json!([]), "{src}\n{r}");
            }
        }
    }
}

#[test]
fn conditional_queries_and_producers_stay_unknown() {
    let s = Studio::new("operation-conditionals");
    let scoped = change_once(RIBS, UNION_TOOLS, SPLIT_TOOLS);
    let dominating_conditional_tools = change_once(&scoped, "        const ribs =", "        if (true) {\n            const ribs =");
    let dominating_conditional_tools = change_once(&dominating_conditional_tools, "        });\n    });", "        });\n    }\n    });");
    let r = operation_report(&s, &dominating_conditional_tools);
    assert_eq!(findings(&r, "boolean-union-tools", "warning").len(), 1, "{r}");

    // Known var query accumulation still proves upper-bound exclusion, while
    // genuinely unknown var provenance or a non-dominating producer stays silent.
    let bounded_var_tools =
        change_once(&scoped, "        const ribs =", "        var ribs = qNothing();\n        if (true) {\n            ribs =");
    let bounded_var_tools = change_once(&bounded_var_tools, "        opBoolean(context", "        }\n        opBoolean(context");
    let r_bounded = operation_report(&s, &bounded_var_tools);
    assert_eq!(findings(&r_bounded, "boolean-union-tools", "warning").len(), 1, "{r_bounded}");

    let unknown_var_tools = change_once(
        &scoped,
        "        const ribs =",
        "        var ribs = qEverything(EntityType.BODY);\n        if (true) {\n            ribs =",
    );
    let unknown_var_tools = change_once(&unknown_var_tools, "        opBoolean(context", "        }\n        opBoolean(context");
    let conditional_producer =
        change_once(RIBS, r#"qCreatedBy(id + "copies", EntityType.BODY)"#, r#"qCreatedBy(id + "copy", EntityType.BODY)"#);
    let conditional_producer =
        change_once(&conditional_producer, "        opPattern(context", "        if (true) {\n        opPattern(context");
    let conditional_producer = change_once(&conditional_producer, "        const base =", "        }\n        const base =");
    for src in [&unknown_var_tools, &conditional_producer] {
        let r = operation_report(&s, src);
        assert_eq!(r["diagnostics"], json!([]), "{r}");
    }
}

#[test]
fn dynamic_consumer_ids_and_block_local_aliases_are_still_checked() {
    let s = Studio::new("dynamic-consumer-id");
    // Dynamic opPattern id inside a loop still checks literal array cardinality.
    let pat = change_once(RIBS, r#"["a", "b"]"#, r#"["a"]"#);
    let pat = change_once(
        &pat,
        r#"        opPattern(context, id + "copies", {"#,
        "        for (var i = 0; i < 1; i += 1) {\n        opPattern(context, id + i + \"copies\", {",
    );
    let pat = change_once(&pat, "        const base =", "        }\n        const base =");
    let r_pat = operation_report(&s, &pat);
    assert_eq!(findings(&r_pat, "pattern-instance-name-count", "warning").len(), 1, "{r_pat}");

    // Block-local union id alias consumed inside the same if block by a dynamic-id opTransform.
    let union_in_if = change_once(
        RIBS,
        r#"        opBoolean(context, id + "fuse", {"#,
        "        if (true) {\n            const fuseId = id + \"fuse\";\n            opBoolean(context, fuseId, {",
    );
    let union_in_if = change_once(
        &union_in_if,
        "        });\n    });",
        "            });\n            for (var i = 0; i < 1; i += 1) {\n                opTransform(context, id + i + \"move\", {\n                    \"bodies\" : qCreatedBy(fuseId, EntityType.BODY),\n                    \"transform\" : transform(vector(0, 0, 1) * millimeter)\n                });\n            }\n        }\n    });",
    );
    let r_union = operation_report(&s, &union_in_if);
    assert_eq!(findings(&r_union, "invalid-operation-body-query", "warning").len(), 1, "{r_union}");
}

#[test]
fn opaque_and_conditional_producers_do_not_prove_union_membership() {
    let s = Studio::new("operation-opaque-producers");
    let conditional = change_once(RIBS, UNION_TOOLS, SPLIT_TOOLS);
    let conditional =
        change_once(&conditional, "        fCuboid(context, id + \"base\"", "        if (true) {\n        fCuboid(context, id + \"base\"");
    let conditional =
        change_once(&conditional, "        fCuboid(context, id + \"rib\"", "        }\n        fCuboid(context, id + \"rib\"");
    let opaque = change_once(RIBS, "opPattern(context", "customPattern(context");
    let opaque = change_once(
        &opaque,
        "annotation { \"Feature Type Name\"",
        "function customPattern(context is Context, id is Id, definition is map) { opPattern(context, id, definition); }\n\nannotation { \"Feature Type Name\"",
    );
    let opaque = change_once(&opaque, UNION_TOOLS, SPLIT_TOOLS);
    for src in [&conditional, &opaque] {
        let r = operation_report(&s, src);
        assert_eq!(r["diagnostics"], json!([]), "{r}");
    }
}

#[test]
fn tied_operation_id_suggestions_stay_unknown() {
    let s = Studio::new("operation-tied-suggestions");
    let src = RIBS.replace("id + \"copies\"", "id + \"copy\"");
    let src = change_once(&src, r#"qCreatedBy(id + "copy", EntityType.BODY)"#, r#"qCreatedBy(id + "copx", EntityType.BODY)"#);
    let src = change_once(
        &src,
        "        const rib =",
        "        fCuboid(context, id + \"copa\", {\n            \"corner1\" : vector(0, 0, 0) * millimeter,\n            \"corner2\" : vector(1, 1, 1) * millimeter\n        });\n        const rib =",
    );
    let r = operation_report(&s, &src);
    assert_eq!(r["diagnostics"], json!([]), "{r}");
}

#[test]
fn a_local_function_named_like_a_std_operation_is_a_duplicate_of_the_import() {
    let s = Studio::new("shadowed-operation");
    let src = change_once(
        RIBS,
        "annotation { \"Feature Type Name\"",
        "function opPattern(context is Context, id is Id, definition is map) {}\n\nannotation { \"Feature Type Name\"",
    );
    let src = change_once(&src, r#"["a", "b"]"#, r#"["a"]"#);
    let r = operation_report(&s, &src);
    duplicate_of_import_only(&r, "opPattern");
}

#[test]
fn a_local_function_named_like_a_body_producer_is_a_duplicate_of_the_import() {
    let s = Studio::new("shadowed-body-producer");
    let src = change_once(
        RIBS,
        "annotation { \"Feature Type Name\"",
        "function fCuboid(context is Context, id is Id, definition is map) {}\n\nannotation { \"Feature Type Name\"",
    );
    let src = change_once(&src, UNION_TOOLS, SPLIT_TOOLS);
    let r = operation_report(&s, &src);
    duplicate_of_import_only(&r, "fCuboid");
}

#[test]
fn shadowed_query_functions_are_not_std_queries() {
    let s = Studio::new("shadowed-query-function");
    let src = change_once(
        RIBS,
        "annotation { \"Feature Type Name\"",
        "function qCreatedBy(id is Id, entityType) { return qEverything(entityType); }\n\nannotation { \"Feature Type Name\"",
    );
    let src = change_once(&src, UNION_TOOLS, r#""tools" : ribs, "targets" : qCreatedBy(id + "fuse", EntityType.BODY)"#);
    let r = operation_report(&s, &src);
    assert_eq!(r["diagnostics"], json!([]), "{r}");
}

#[test]
fn cyclic_operation_type_aliases_remain_unknown() {
    let s = Studio::new("operation-type-cycle");
    let src = change_once(RIBS, "BooleanOperationType.UNION", "OperationKind");
    let src = change_once(
        &src,
        "        opBoolean(",
        "        const OperationKind = Other;\n        const Other = OperationKind;\n        opBoolean(",
    );
    let r = operation_report(&s, &src);
    let ds = r["diagnostics"].as_array().unwrap();
    assert_eq!(ds.len(), 1, "{r}");
    assert_eq!(ds[0]["rule"], "use-before-declaration", "{r}");
}

#[test]
fn checking_two_studios_together_keeps_their_width_constants_separate() {
    let s = Studio::new("separate");
    for (file, width) in [("pulley.fs", 30), ("collar.fs", 15)] {
        s.write(file, format!("{HEADER}\nexport const WIDTH = {width};\n"));
    }
    let r = s.json(&["lint", "--no-std", "--format", "json", "--max-warnings", "0", "pulley.fs", "collar.fs"], 0);
    assert_eq!(r["files"], 2);
    assert_eq!(r["diagnostics"], json!([]), "{r}");
}

#[test]
fn strict_warning_gate_distinguishes_changed_and_repeated_defaults() {
    let s = Studio::new("changed-default");
    for (last, severity, exit) in [(30, "info", 0), (15, "warning", 1)] {
        s.write("width.fs", format!("{HEADER}\nexport const WIDTH = 30;\nexport const WIDTH = {last};\n"));
        let r = s.json(&["lint", "--no-std", "--format", "json", "--max-warnings", "0", "width.fs"], exit);
        let ds = findings(&r, "duplicate-top-level", severity);
        assert_eq!(ds.len(), 1, "{r}");
        assert_eq!(ds[0]["line"], 4);
    }
}

#[test]
fn strict_warning_gate_flags_each_effective_default_change() {
    let s = Studio::new("changed-default-chain");
    s.write("width.fs", format!("{HEADER}\nexport const WIDTH = 30;\nexport const WIDTH = 15;\nexport const WIDTH = 30;\n"));
    let r = s.json(&["lint", "--no-std", "--format", "json", "--max-warnings", "0", "width.fs"], 1);
    assert_eq!(findings(&r, "duplicate-top-level", "warning").len(), 2, "{r}");
    assert!(findings(&r, "duplicate-top-level", "info").is_empty(), "{r}");
}

#[test]
fn adjacent_annotations_recover_before_the_next_dialog() {
    let s = Studio::new("syntax");
    let broken = format!(
        r#"{DIALOG}
annotation {{ "Feature Type Description" : "First dialog" }}
export const first = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {{}} {{}});"#
    );
    let src = studio_source(&broken, DIALOG, &[("bore", BAD)]);
    s.write("studio.fs", &src);
    let check = s.json(&["check", "--format", "json", "studio.fs"], 1);
    let lint = s.json(&["lint", "--no-std", "--format", "json", "studio.fs"], 1);
    for report in [&check, &lint] {
        let errors = findings(report, "syntax-error", "error");
        assert_eq!(errors.len(), 1, "{report}");
        assert_eq!(errors[0]["byte_start"], src.find("annotation { \"Feature Type Description\"").unwrap(), "{report}");
    }
    assert_eq!(check["diagnostics"].as_array().unwrap().len(), 1, "{check}");
    assert_eq!(lint["summary"]["recovered_files"], 1, "{lint}");
    let errors = findings(&lint, "bound-spec-shape", "error");
    assert_eq!(errors.len(), 1, "{lint}");
    assert_eq!(errors[0]["byte_start"], src.find("[1, 2, 3]").unwrap(), "{lint}");
    assert_eq!(findings(&lint, "precondition-analysis-failed", "error").len(), 1, "{lint}");
    let sarif = s.json(&["lint", "--no-std", "--format", "sarif", "studio.fs"], 1);
    assert_eq!(sarif["runs"][0]["properties"]["fscript"]["recovered_files"], 1, "{sarif}");
    assert_eq!(sarif["runs"][0]["invocations"][0]["executionSuccessful"], true, "{sarif}");
}

// F5. Use a tiny std with a known version. The feature uses a newer header,
// just as in the examples, so confusing the two versions fails this control.
fn input_batch(tag: &str) -> Studio {
    let s = Studio::new(tag);
    fs::create_dir(s.0.join("std")).unwrap();
    for module in ["common", "geometry"] {
        s.write(&format!("std/{module}.fs"), "FeatureScript 2960;\n");
    }
    s.write("invalid.fs", [0xff]);
    s.write("large.fs", " ".repeat(128));
    s.write("ok.fs", "FeatureScript 3132;\nexport const WIDTH = 15;\n");
    s
}

#[test]
fn mixed_input_failures_preserve_each_error_and_the_std_actually_used() {
    let s = input_batch("mixed");
    let args = ["lint", "--format", "json", "--max-file-size", "64", "--std", "std", "missing.fs", "large.fs", "invalid.fs", "ok.fs"];
    let r = s.json(&args, 1);
    assert_eq!(r["files"], 4);
    assert_eq!(r["summary"]["files_failed"], 3);
    assert_eq!(r["summary"]["recovered_files"], 0);
    assert_eq!(r["diagnostics"], json!([]));
    let errors = r["file_errors"].as_array().unwrap();
    assert_eq!(errors.len(), 3);
    for (file, reason) in [("missing.fs", "could not be read"), ("invalid.fs", "could not be read"), ("large.fs", "limit of 64 bytes")] {
        assert!(errors.iter().any(|e| e["file"] == file && e["message"].as_str().unwrap().contains(reason)), "{r}");
    }
    assert_eq!(r["std_dirs"], json!(["std"]));
    assert_eq!(r["std_versions"], json!([2960]));
}

#[test]
fn all_skipped_does_not_claim_the_explicit_std_is_missing() {
    let s = input_batch("skipped");
    let out = s.run(&["lint", "--max-file-size", "64", "--std", "std", "missing.fs", "invalid.fs", "large.fs"], 1);
    for file in ["missing.fs", "invalid.fs", "large.fs"] {
        assert!(out.contains(file), "{out}");
    }
    assert!(!out.contains("std library: none found"), "{out}");
    assert!(out.contains("std library: std (FeatureScript 2960)"), "{out}");
}

#[test]
fn sarif_identifies_the_skipped_input_in_a_partial_run() {
    let s = input_batch("sarif-skipped");
    s.write("width.fs", "FeatureScript 3132;\nexport const WIDTH = 30;\nexport const WIDTH = 15;\n");
    let r = s.json(&["lint", "--format", "sarif", "--std", "std", "width.fs", "missing.fs"], 1);
    let run = &r["runs"][0];
    assert!(run["results"].as_array().unwrap().iter().any(|d| d["ruleId"] == "duplicate-top-level"), "{r}");
    let invocation = &run["invocations"][0];
    assert_eq!(invocation["executionSuccessful"], false, "{r}");
    assert!(
        invocation["toolExecutionNotifications"]
            .as_array()
            .unwrap()
            .iter()
            .any(|n| { n["level"] == "error" && n["locations"][0]["physicalLocation"]["artifactLocation"]["uri"] == "missing.fs" }),
        "{r}"
    );
    assert_eq!(run["properties"]["fscript"]["files_failed"], 1, "{r}");
    assert_eq!(run["properties"]["fscript"]["std_dirs"], json!(["std"]), "{r}");
    assert_eq!(run["properties"]["fscript"]["std_versions"], json!([2960]), "{r}");
}

#[test]
fn sarif_all_skipped_preserves_every_input_and_the_configured_std() {
    let s = input_batch("sarif-all-skipped");
    let r = s.json(&["lint", "--format", "sarif", "--max-file-size", "64", "--std", "std", "missing.fs", "invalid.fs", "large.fs"], 1);
    let run = &r["runs"][0];
    assert!(run["results"].as_array().unwrap().is_empty(), "{r}");
    let invocation = &run["invocations"][0];
    assert_eq!(invocation["executionSuccessful"], false, "{r}");
    let notifications = invocation["toolExecutionNotifications"].as_array().unwrap();
    assert_eq!(notifications.len(), 3, "{r}");
    for file in ["missing.fs", "invalid.fs", "large.fs"] {
        assert!(
            notifications
                .iter()
                .any(|n| { n["level"] == "error" && n["locations"][0]["physicalLocation"]["artifactLocation"]["uri"] == file }),
            "{file}: {r}"
        );
    }
    assert_eq!(run["properties"]["fscript"]["files_failed"], 3, "{r}");
    assert_eq!(run["properties"]["fscript"]["std_dirs"], json!(["std"]), "{r}");
    assert_eq!(run["properties"]["fscript"]["std_versions"], json!([2960]), "{r}");
}

#[test]
fn sarif_marks_a_truncated_file_as_an_incomplete_warning() {
    let s = Studio::new("sarif-truncated");
    s.write("many.fs", format!("FeatureScript 3132;\nconst S = \"{}\";\n", "\\q".repeat(600)));
    let r = s.json(&["lint", "--no-std", "--format", "sarif", "many.fs"], 1);
    let run = &r["runs"][0];
    let invocation = &run["invocations"][0];
    assert_eq!(invocation["executionSuccessful"], true, "{r}");
    assert!(
        invocation["toolExecutionNotifications"].as_array().unwrap().iter().any(|n| {
            n["level"] == "warning"
                && n["message"]["text"].as_str().unwrap().contains("incomplete")
                && n["locations"][0]["physicalLocation"]["artifactLocation"]["uri"] == "many.fs"
        }),
        "{r}"
    );
    assert_eq!(run["properties"]["fscript"]["truncated_files"], 1, "{r}");
}

#[test]
fn std_option_requires_a_directory_argument() {
    let s = input_batch("missing-std-arg");
    s.run(&["lint", "ok.fs", "--std"], 2);
}

#[path = "example_round/batches_2_3.rs"]
mod batches_2_3;
