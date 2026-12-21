//! The enclosure, post-union cuts and section modules from examples 06–15.
//! Keep each counterexample paired with source that should remain lint-clean.

use super::{change_once, std_dir, Studio, HEADER};
use serde_json::{json, Value};
use std::collections::BTreeMap;

const EXAMPLES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/");

fn example(file: &str) -> String {
    std::fs::read_to_string(std::path::Path::new(EXAMPLES).join(file)).unwrap()
}

const FILES: [&str; 10] = [
    "example-06-bolted-flange.fs",
    "example-07-drafted-enclosure.fs",
    "example-08-p-clip.fs",
    "example-09-lofted-gusset.fs",
    "example-10-mirrored-bracket.fs",
    "example-11-t-section.fs",
    "example-12-pi-section.fs",
    "example-13-pi3-comb-section.fs",
    "example-14-h-section.fs",
    "example-15-ladder-section.fs",
];

// Run a batch in one process and check that every input completed semantic analysis.
// Test both the exit status and diagnostics without letting the first missed finding
// hide the other cases in the same matrix.
fn lint(s: &Studio, files: &[&str], options: &[&str]) -> (i32, Vec<Value>) {
    lint_with_std(s, files, options, std_dir::std_dir().expect("workspace std copy"))
}

fn lint_3132(s: &Studio, files: &[&str], options: &[&str]) -> Option<(i32, Vec<Value>)> {
    let dir = std_dir::std_3132_dir().or_else(|| {
        eprintln!("skipping 3132-specific assertions: set FS_STD_3132_DIR or provide corpus/std-3132-snapshot");
        None
    })?;
    Some(lint_with_std(s, files, options, dir))
}

fn lint_with_std(s: &Studio, files: &[&str], options: &[&str], std: std::path::PathBuf) -> (i32, Vec<Value>) {
    let std = std.canonicalize().unwrap();
    let mut args = vec!["lint", "--std", std.to_str().unwrap(), "--format", "json"];
    args.extend_from_slice(options);
    args.extend_from_slice(files);
    let output = s.invoke(&args);
    let report: Value =
        serde_json::from_slice(&output.stdout).unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&output.stderr)));
    assert_eq!(report["files"], files.len(), "{report}");
    assert_eq!(report["file_errors"], json!([]), "{report}");
    assert_eq!(report["truncated_files"], json!([]), "{report}");
    assert_eq!(report["summary"]["recovered_files"], 0, "{report}");
    (output.status.code().unwrap(), report["diagnostics"].as_array().unwrap().clone())
}

#[test]
fn delivered_features_and_both_prefixed_merges_pass_the_strict_gate() {
    let s = Studio::new("delivered");
    let mut files = FILES.to_vec();
    files.extend(["all-examples-2.fs", "all-examples-3.fs"]);
    for f in &files {
        s.write(f, example(f));
    }
    let mut args = vec!["check", "--format", "json"];
    args.extend_from_slice(&files);
    let checked = s.json(&args, 0);
    assert_eq!(checked["files"], files.len());
    assert_eq!(checked["file_errors"], json!([]));
    assert_eq!(checked["truncated_files"], json!([]));
    assert_eq!(checked["diagnostics"], json!([]));
    assert_eq!(lint(&s, &files, &["--max-warnings", "0"]), (0, vec![]));
    if let Some(result_3132) = lint_3132(&s, &files, &["--max-warnings", "0"]) {
        assert_eq!(result_3132, (0, vec![]));
    }
}

#[test]
fn batch_1_and_orca_delivered_studios_pass_the_strict_gate() {
    let s = Studio::new("delivered-batch1-orca");
    let required = [
        ("example-01-hex-bolt.fs", "example-01-hex-bolt.fs"),
        ("example-02-l-bracket.fs", "example-02-l-bracket.fs"),
        ("example-03-v-groove-pulley.fs", "example-03-v-groove-pulley.fs"),
        ("example-04-keyed-shaft-collar.fs", "example-04-keyed-shaft-collar.fs"),
        ("example-05-heatsink.fs", "example-05-heatsink.fs"),
        ("all-examples.fs", "all-examples.fs"),
        ("orca-hand-core.fs", "orca/orca-hand-core.fs"),
    ];
    let mut names: Vec<&str> = Vec::new();
    for (dest, rel) in required {
        s.write(dest, example(rel));
        names.push(dest);
    }
    let optional_fingers = std::path::Path::new(EXAMPLES).join("orca/orca-fingers.fs");
    if optional_fingers.is_file() {
        s.write("orca-fingers.fs", std::fs::read_to_string(optional_fingers).unwrap());
        names.push("orca-fingers.fs");
    }
    let mut args = vec!["check", "--format", "json"];
    args.extend_from_slice(&names);
    let checked = s.json(&args, 0);
    assert_eq!(checked["files"], names.len());
    assert_eq!(checked["file_errors"], json!([]));
    assert_eq!(checked["truncated_files"], json!([]));
    assert_eq!(checked["diagnostics"], json!([]));
    assert_eq!(lint(&s, &names, &["--max-warnings", "0"]), (0, vec![]));
    if let Some(result_3132) = lint_3132(&s, &names, &["--max-warnings", "0"]) {
        assert_eq!(result_3132, (0, vec![]));
    }
}

#[test]
fn restored_heatsink_base_target_is_diagnosed_despite_var_fin_accumulation() {
    let s = Studio::new("heatsink-f1");
    let broken = change_once(
        &example("example-05-heatsink.fs"),
        "        const allBodies = qUnion([qCreatedBy(baseId, EntityType.BODY), finBodies]);\n        opBoolean(context, id + \"fuse\", {\n                \"tools\" : allBodies,",
        "        opBoolean(context, id + \"fuse\", {\n                \"tools\" : finBodies,\n                \"targets\" : qCreatedBy(baseId, EntityType.BODY),",
    );
    s.write("heatsink.fs", &broken);
    let (exit, ds) = lint(&s, &["heatsink.fs"], &["--max-warnings", "0"]);
    assert_eq!(exit, 1, "{ds:?}");
    assert_eq!(ds.len(), 1, "{ds:?}");
    assert_eq!(ds[0]["rule"], "boolean-union-tools", "{ds:?}");
    if let Some((exit_3132, ds_3132)) = lint_3132(&s, &["heatsink.fs"], &["--max-warnings", "0"]) {
        assert_eq!(exit_3132, 1, "{ds_3132:?}");
        assert_eq!(ds_3132.len(), 1, "{ds_3132:?}");
        assert_eq!(ds_3132[0]["rule"], "boolean-union-tools", "{ds_3132:?}");
    }
}

#[test]
fn a_local_bounds_name_can_coexist_with_a_qualified_or_invisible_std_export() {
    let s = Studio::new("std-visibility");
    s.write(
        "qualified.fs",
        r#"FeatureScript 3132;
bounds::import(path : "onshape/std/valueBounds.fs", version : "3132.0");
export const LENGTH_BOUNDS = 15;
export const BOTH = [LENGTH_BOUNDS, bounds::LENGTH_BOUNDS];"#,
    );
    s.write(
        "narrow.fs",
        r#"FeatureScript 3132;
import(path : "onshape/std/units.fs", version : "3132.0");
export const LENGTH_BOUNDS = 15 * millimeter;"#,
    );
    s.write("local.fs", format!("{HEADER}\nexport function width() {{ const LENGTH_BOUNDS = 15; return LENGTH_BOUNDS; }}"));
    assert_eq!(lint(&s, &["qualified.fs", "narrow.fs", "local.fs"], &[]), (0, vec![]));
}

// Match the declaration token, not a warning at one of the many legitimate
// uses. Allow either a dedicated import-collision rule or duplicate-top-level.
fn collision_at(ds: &[Value], file: &str, source: &str, name: &str) -> bool {
    let decl = source.find(&format!("const {name} =")).unwrap();
    let token = decl.checked_add("const ".len()).unwrap();
    ds.iter().any(|d| {
        let message = d["message"].as_str().unwrap();
        d["file"] == file && d["severity"] == "error" && d["byte_start"] == token && message.contains(name)
    })
}

#[test]
fn std_collision_is_reported_at_the_enclosure_declaration() {
    let s = Studio::new("enclosure-collision");
    let enclosure = example(FILES[1]);
    assert!(enclosure.contains("const ENCLOSURE_LENGTH_BOUNDS ="));
    let original = enclosure.replace("ENCLOSURE_LENGTH_BOUNDS", "LENGTH_BOUNDS");
    let direct =
        "FeatureScript 3132;\nimport(path : \"onshape/std/valueBounds.fs\", version : \"3132.0\");\nexport const LENGTH_BOUNDS = 15;";
    // A local constant can collide with an imported enum name too. This
    // catches a check limited to the bounds module or to imported constants.
    let enum_name = format!("{HEADER}\nexport const EntityType = 1;");
    let cases = [
        ("enclosure.fs", original.as_str(), "LENGTH_BOUNDS"),
        ("direct.fs", direct, "LENGTH_BOUNDS"),
        ("enum.fs", enum_name.as_str(), "EntityType"),
    ];
    for (file, source, _) in cases {
        s.write(file, source);
    }
    let (exit, ds) = lint(&s, &cases.map(|(file, _, _)| file), &[]);
    let missing: Vec<_> = cases
        .into_iter()
        .filter(|(file, source, name)| !collision_at(&ds, file, source, name))
        .map(|(file, _, name)| (file, name))
        .collect();
    assert!(missing.is_empty(), "no collision at the local declaration in {missing:?}; exit {exit}, {ds:?}");
    assert_eq!(exit, 1);

    // Self-contained --no-std mode must also detect the collision via StdIndex
    // without falsely flagging narrower imports like units.fs.
    let nostd = s.json(&["lint", "--no-std", "--format", "json", "enclosure.fs"], 1);
    let nostd_ds = nostd["diagnostics"].as_array().unwrap();
    assert!(collision_at(nostd_ds, "enclosure.fs", &original, "LENGTH_BOUNDS"), "{nostd:?}");
    s.write(
        "narrow_nostd.fs",
        "FeatureScript 3132;\nimport(path : \"onshape/std/units.fs\", version : \"3132.0\");\nexport const LENGTH_BOUNDS = 15 * millimeter;",
    );
    let narrow = s.json(&["lint", "--no-std", "--format", "json", "narrow_nostd.fs"], 0);
    assert!(!narrow["diagnostics"].as_array().unwrap().iter().any(|d| d["rule"] == "duplicate-imported-top-level"), "{narrow:?}");
}

#[test]
fn private_imported_constant_does_not_collide_with_a_local_constant() {
    let s = Studio::new("private-constant");
    let (source, _) = mapped_bounds(&s);
    s.write("consumer.fs", source);
    assert_eq!(lint(&s, &["consumer.fs"], &["--import-map", "map.json"]), (0, vec![]));
}

#[test]
fn a_feature_definition_beside_a_std_feature_of_the_same_name_is_a_duplicate() {
    // Onshape: "Duplicate top level symbol name 'extendSurface'" beside the library's own
    // `extendSurface` (check 54h). The exemption the rule once had rested on two corpus
    // studios whose imports are older than the names (check 54f).
    let s = Studio::new("feature-name-is-a-constant-collision");
    let source = r#"FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");
annotation { "Feature Type Name" : "Extend surface" }
export const extendSurface = defineFeature(function(context is Context, id is Id, definition is map)
precondition {}
{});
"#;
    s.write("feature.fs", source);
    let (exit, ds) = lint(&s, &["feature.fs"], &[]);
    assert!(collision_at(&ds, "feature.fs", source, "extendSurface"), "exit {exit}, {ds:?}");
    assert_eq!(exit, 1, "{ds:?}");
}

#[test]
fn a_feature_definition_and_a_constant_of_one_name_are_both_duplicates() {
    let s = Studio::new("feature-and-constant-collision");
    let feature = r#"FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");
annotation { "Feature Type Name" : "Extend surface" }
export const extendSurface = defineFeature(function(context is Context, id is Id, definition is map)
precondition {}
{});
"#;
    let source = format!("{feature}\nexport const extendSurface = 15;");
    s.write("feature.fs", &source);
    let (exit, ds) = lint(&s, &["feature.fs"], &[]);
    assert_eq!(exit, 1, "{ds:?}");
    let duplicates: Vec<_> = ds
        .iter()
        .filter(|d| d["rule"] == "duplicate-imported-top-level" && d["message"].as_str().unwrap().contains("extendSurface"))
        .collect();
    assert_eq!(duplicates.len(), 2, "the feature definition and the constant: {ds:?}");
}

#[test]
fn unresolved_import_does_not_fabricate_a_top_level_collision() {
    let s = Studio::new("unresolved-collision");
    s.write("consumer.fs", format!("{HEADER}\nimport(path : \"missing-studio.fs\", version : \"1\");\nexport const WIDTH_BOUNDS = 15;"));
    let (exit, ds) = lint(&s, &["consumer.fs"], &[]);
    assert_eq!(exit, 0, "{ds:?}");
    assert!(ds.iter().all(|d| d["rule"] == "unresolved-import"), "{ds:?}");
}

// The only change between pins is whether WIDTH_BOUNDS is exported. Both pins
// export libWidth; calling it exercises import resolution in the clean control.
fn mapped_bounds(s: &Studio) -> (String, String) {
    let eid = "0000000000000000000000ab";
    let lib = "FeatureScript 3132;\nconst WIDTH_BOUNDS = 30;\nexport function libWidth() { return WIDTH_BOUNDS; }";
    s.write("private.fs", lib);
    s.write("public.fs", change_once(lib, "const WIDTH_BOUNDS", "export const WIDTH_BOUNDS"));
    let pin1 = "000000000000000000000001";
    let pin2 = "000000000000000000000002";
    s.write("map.json", format!(r#"{{"{eid}@{pin1}": "private.fs", "{eid}@{pin2}": "public.fs"}}"#));
    let private = format!(
        r#"FeatureScript 3132;
import(path : "{eid}", version : "{pin1}");
const WIDTH_BOUNDS = 15;
export const WIDTHS = [libWidth(), WIDTH_BOUNDS];"#
    );
    let public = change_once(&private, pin1, pin2);
    (private, public)
}

#[test]
fn a_reference_without_a_local_declaration_sees_only_the_public_pin() {
    let s = Studio::new("pinned-visibility");
    let (private, public) = mapped_bounds(&s);
    for (file, source) in [("use-private.fs", private), ("use-public.fs", public)] {
        s.write(file, change_once(&source, "const WIDTH_BOUNDS = 15;", ""));
    }
    let (_, ds) = lint(&s, &["use-private.fs", "use-public.fs"], &["--import-map", "map.json"]);
    assert_eq!(ds.len(), 1, "{ds:?}");
    assert_eq!(ds[0]["file"], "use-private.fs");
    assert_eq!(ds[0]["rule"], "unknown-identifier");
    assert!(ds[0]["message"].as_str().unwrap().contains("WIDTH_BOUNDS"));
}

#[test]
fn making_the_pinned_constant_public_introduces_a_collision() {
    let s = Studio::new("public-constant");
    let (_, public) = mapped_bounds(&s);
    s.write("consumer.fs", &public);
    let (exit, ds) = lint(&s, &["consumer.fs"], &["--import-map", "map.json"]);
    assert!(collision_at(&ds, "consumer.fs", &public, "WIDTH_BOUNDS"), "exit {exit}, {ds:?}");
    assert_eq!(exit, 1);
}

#[test]
fn restored_union_id_targets_are_diagnosed_in_all_four_features() {
    let s = Studio::new("restored-cuts");
    // Flange stores the Query in a const; the mirrored bracket names the Id;
    // the clip and lofted gusset put the query directly into the subtraction.
    let edits = [
        (FILES[0], "const fusedBody = qCreatedBy(flangeId", "const fusedBody = qCreatedBy(id + \"fuse\""),
        (FILES[2], "\"targets\" : qCreatedBy(id + \"band\"", "\"targets\" : qCreatedBy(id + \"merge\""),
        (FILES[3], "\"targets\" : qCreatedBy(id + \"base\"", "\"targets\" : qCreatedBy(id + \"fuse\""),
        (FILES[4], "\"targets\" : qCreatedBy(extrudeId", "\"targets\" : qCreatedBy(fusedId"),
    ];
    let mut sites = Vec::new();
    for (file, before, after) in edits {
        let src = change_once(&example(file), before, after);
        let line = src.lines().position(|l| l.contains(after)).unwrap().checked_add(1).unwrap();
        let target = src.lines().position(|l| l.contains("\"targets\" :")).unwrap().checked_add(1).unwrap();
        sites.push((file, line, target));
        s.write(file, src);
    }
    let files: Vec<_> = edits.iter().map(|e| e.0).collect();
    let (_, ds) = lint(&s, &files, &[]);
    let missed: Vec<_> = sites
        .into_iter()
        .filter(|(file, query, target)| {
            !ds.iter().any(|d| {
                let msg = d["message"].as_str().unwrap().to_lowercase();
                d["file"] == *file
                    && (d["line"] == *query || d["line"] == *target)
                    && ["union", "body", "bodies", "target", "empty"].iter().any(|word| msg.contains(word))
            })
        })
        .collect();
    assert!(missed.is_empty(), "no finding for (file, query line, target line) {missed:?}; {ds:?}");
}

fn moving_section(creator: &str) -> String {
    // A Query may be built before its producer runs. Only the later transform
    // evaluates this one. The alias and the non-boolean consumer widen F7.
    let start = format!(
        r#"const mergeId = id + "union";
        const sourceId = {creator};
        const toMove = qCreatedBy(sourceId, EntityType.BODY);
        opBoolean(context, mergeId, {{"#
    );
    let src = change_once(&example(FILES[5]), r#"opBoolean(context, id + "union", {"#, &start);
    change_once(
        &src,
        "\n    });\n",
        r#"
        opTransform(context, id + "raise", {
            "bodies" : toMove,
            "transform" : transform(vector(0, 0, 1) * millimeter)
        });
    });
"#,
    )
}

#[test]
fn deferred_transform_of_the_first_union_tool_stays_clean() {
    let s = Studio::new("move-survivor");
    s.write("move.fs", moving_section(r#"id + "crossbar""#));
    assert_eq!(lint(&s, &["move.fs"], &["--max-warnings", "0"]), (0, vec![]));
}

#[test]
fn the_same_child_id_in_another_feature_can_create_a_body() {
    let s = Studio::new("local-operation-id");
    // Both features spell the child Id identically. The second feature's
    // producer is a cuboid, so its "union" body query has a valid result.
    let another = r#"
annotation { "Feature Type Name" : "Move block" }
export const moveBlock = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        fCuboid(context, id + "union", {
            "corner1" : vector(0, 0, 0) * millimeter,
            "corner2" : vector(1, 1, 1) * millimeter
        });
        opTransform(context, id + "move", {
            "bodies" : qCreatedBy(id + "union", EntityType.BODY),
            "transform" : transform(vector(0, 0, 1) * millimeter)
        });
    });"#;
    s.write("both.fs", example(FILES[5]) + another);
    assert_eq!(lint(&s, &["both.fs"], &[]), (0, vec![]));
}

#[test]
fn deferred_transform_needs_the_surviving_creator() {
    let s = Studio::new("move-union-id");
    let src = moving_section("mergeId");
    s.write("move.fs", &src);
    let (_, ds) = lint(&s, &["move.fs"], &[]);
    let found = ds.iter().any(|d| {
        let line = src.lines().nth(usize::try_from(d["line"].as_u64().unwrap()).unwrap().saturating_sub(1)).unwrap();
        (line.contains("sourceId") || line.contains("toMove") || line.contains("opTransform("))
            && ["union", "body", "bodies", "empty"].iter().any(|term| d["message"].as_str().unwrap().to_lowercase().contains(term))
    });
    assert!(found, "no diagnostic for the deferred query or its consumer: {ds:?}");
}

#[test]
fn conditional_union_producer_is_diagnosed_for_transform() {
    let s = Studio::new("move-conditional-union");
    let src = moving_section("mergeId");
    let src = change_once(&src, "        opBoolean(context", "        if (true) {\n        opBoolean(context");
    let src = change_once(&src, "        opTransform(context", "        }\n        opTransform(context");
    s.write("move.fs", &src);
    let (_, ds) = lint(&s, &["move.fs"], &[]);
    assert_eq!(ds.len(), 1, "{ds:?}");
    assert_eq!(ds[0]["rule"], "invalid-operation-body-query", "{ds:?}");
    assert_eq!(ds[0]["severity"], "warning", "{ds:?}");
    if let Some((_, ds_3132)) = lint_3132(&s, &["move.fs"], &[]) {
        assert_eq!(ds_3132.len(), 1, "{ds_3132:?}");
        assert_eq!(ds_3132[0]["rule"], "invalid-operation-body-query", "{ds_3132:?}");
    }
}

#[test]
fn helper_mediated_union_and_loft_provenance() {
    let s = Studio::new("helper-provenance");
    let helpers = r#"FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

function helperUnion(context is Context, unionId is Id, bodyIds is array)
{
    var tools = [];
    for (var i = 0; i < size(bodyIds); i += 1)
    {
        tools = append(tools, qCreatedBy(bodyIds[i], EntityType.BODY));
    }
    opBoolean(context, unionId + "boolean", {
        "tools" : qUnion(tools),
        "operationType" : BooleanOperationType.UNION
    });
}

function helperSubtract(context is Context, cutId is Id, targetId is Id, toolIds is array)
{
    var tools = [];
    for (var i = 0; i < size(toolIds); i += 1)
    {
        tools = append(tools, qCreatedBy(toolIds[i], EntityType.BODY));
    }
    opBoolean(context, cutId + "boolean", {
        "tools" : qUnion(tools),
        "targets" : qCreatedBy(targetId, EntityType.BODY),
        "operationType" : BooleanOperationType.SUBTRACTION
    });
}

export function helperLoft(context is Context, loftId is Id, profiles is array) returns Id
{
    var spanIds = [];
    for (var i = 0; i < size(profiles) - 1; i += 1)
    {
        const solidId = loftId + ("span" ~ i) + "loft";
        opLoft(context, solidId, {
            "profileSubqueries" : [profiles[i], profiles[i + 1]],
            "bodyType" : ToolBodyType.SOLID
        });
        spanIds = append(spanIds, solidId);
    }
    helperUnion(context, loftId + "spanUnion", spanIds);
    return spanIds[0];
}
"#;
    let good = format!(
        "{helpers}
annotation {{ \"Feature Type Name\" : \"Good\" }}
export const goodF = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {{}}
    {{
        const bodyId = helperLoft(context, id + \"body\", [qNothing(), qNothing()]);
        fCuboid(context, id + \"hole\", {{ \"corner1\" : vector(0, 0, 0) * millimeter, \"corner2\" : vector(1, 1, 1) * millimeter }});
        helperSubtract(context, id + \"cut\", bodyId, [id + \"hole\"]);
    }});
"
    );
    s.write("good.fs", &good);
    assert_eq!(lint(&s, &["good.fs"], &[]), (0, vec![]));

    let bad_union_target = format!(
        "{helpers}
annotation {{ \"Feature Type Name\" : \"Bad\" }}
export const badF = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {{}}
    {{
        fCuboid(context, id + \"a\", {{ \"corner1\" : vector(0, 0, 0) * millimeter, \"corner2\" : vector(1, 1, 1) * millimeter }});
        fCuboid(context, id + \"b\", {{ \"corner1\" : vector(1, 0, 0) * millimeter, \"corner2\" : vector(2, 1, 1) * millimeter }});
        fCuboid(context, id + \"hole\", {{ \"corner1\" : vector(0, 0, 0) * millimeter, \"corner2\" : vector(1, 1, 1) * millimeter }});
        const unionId = id + \"fused\";
        helperUnion(context, unionId, [id + \"a\", id + \"b\"]);
        helperSubtract(context, id + \"cut\", unionId, [id + \"hole\"]);
    }});
"
    );
    s.write("bad.fs", &bad_union_target);
    let (exit, ds) = lint(&s, &["bad.fs"], &["--max-warnings", "0"]);
    assert_eq!(exit, 1, "{ds:?}");
    assert_eq!(ds.len(), 1, "{ds:?}");
    assert_eq!(ds[0]["rule"], "invalid-operation-body-query", "{ds:?}");
}

fn naive_sections() -> String {
    let mut merged = HEADER.to_owned();
    for file in &FILES[5..] {
        let src = example(file);
        merged.push_str(src.strip_prefix(HEADER).expect("one module header per example"));
    }
    merged
}

const COLLISIONS: [(&str, usize); 6] = [
    ("CROSSBAR_WIDTH_BOUNDS", 3),
    ("CROSSBAR_THICKNESS_BOUNDS", 3),
    ("CROSSBAR_DEPTH_BOUNDS", 3),
    ("WEB_LENGTH_BOUNDS", 1),
    ("WEB_THICKNESS_BOUNDS", 1),
    ("END_CHAMFER_BOUNDS", 3),
];

#[test]
fn naive_section_merge_marks_every_later_declaration_once() {
    let s = Studio::new("naive-merge");
    let src = naive_sections();
    s.write("merged.fs", &src);
    let (_, ds) = lint(&s, &["merged.fs"], &[]);
    let mut expected = BTreeMap::new();
    for (name, count) in COLLISIONS {
        let decl = format!("const {name} =");
        let declarations: Vec<_> = src.match_indices(&decl).map(|(offset, _)| offset.checked_add("const ".len()).unwrap()).collect();
        assert_eq!(declarations.len().saturating_sub(1), count, "{name}");
        for pos in &declarations[1..] {
            expected.insert(*pos, name);
        }
    }
    for d in ds.iter().filter(|d| d["rule"] == "duplicate-top-level") {
        let pos = usize::try_from(d["byte_start"].as_u64().unwrap()).unwrap();
        let name = expected.remove(&pos).expect("each finding belongs to a different later declaration");
        assert!(d["message"].as_str().unwrap().contains(name), "{d}");
    }
    assert!(expected.is_empty(), "missed collision sites: {expected:?}");
}

#[test]
fn strict_merge_distinguishes_equivalent_bounds_from_changed_unit_defaults() {
    // T and Pi declare four equivalent maps with different whitespace. The
    // comb and H sections change ten later maps, including inch-only changes.
    let s = Studio::new("merge-severity");
    let src = naive_sections();
    let end_of_pi_bounds = src.find("export const piSectionBeam =").unwrap();
    s.write("merged.fs", src);
    let (exit, ds) = lint(&s, &["merged.fs"], &["--max-warnings", "0"]);
    let mut counts = (0, 0);
    for d in ds.iter().filter(|d| d["rule"] == "duplicate-top-level") {
        let pos = usize::try_from(d["byte_start"].as_u64().unwrap()).unwrap();
        if pos < end_of_pi_bounds && d["severity"] == "info" {
            counts.0 += 1;
        }
        if pos >= end_of_pi_bounds && d["severity"] == "warning" {
            counts.1 += 1;
        }
    }
    assert_eq!((exit, counts), (1, (4, 10)), "equivalent infos and changed warnings");
}

#[test]
fn surface_draft_does_not_require_inference_options() {
    let s = Studio::new("surface-options");
    let src = example(FILES[1]);
    let options = ",\n                    \"inferReferenceOptions\" : {}";
    assert_eq!(src.matches(options).count(), 2);
    s.write("surface.fs", src.replace(options, ""));
    assert_eq!(lint(&s, &["surface.fs"], &["--max-warnings", "0"]), (0, vec![]));
    if let Some(result) = lint_3132(&s, &["surface.fs"], &["--max-warnings", "0"]) {
        assert_eq!(result, (0, vec![]));
    }
}

fn entity_draft(fields: &str) -> String {
    format!(
        r#"{HEADER}
export function draftSide(context is Context, id is Id, edges is Query, sides)
{{
    opDraft(context, id, {{
        "draftType" : DraftType.REFERENCE_ENTITY,
        "pullVec" : Z_DIRECTION,
        "angle" : 3 * degree,
        {fields}
    }});
}}"#
    )
}

const INFERRED: &str = r#""inferReferences" : true,
        "inferReferenceOptions" : { "partingEdges" : edges, "partingLineSides" : sides }"#;

#[test]
fn explicit_entity_mode_still_requires_the_reference_entity_array() {
    let s = Studio::new("explicit-entity");
    s.write("draft.fs", entity_draft(r#""inferReferences" : false, "inferReferenceOptions" : {}"#));
    let (exit, ds) = lint(&s, &["draft.fs"], &["--max-warnings", "0"]);
    assert_eq!(exit, 1);
    assert_eq!(ds.len(), 1, "{ds:?}");
    assert_eq!(ds[0]["rule"], "missing-conditional-definition-field");
    assert!(ds[0]["message"].as_str().unwrap().contains("referenceEntityDraftOptions"));
    if let Some((exit_3132, ds_3132)) = lint_3132(&s, &["draft.fs"], &["--max-warnings", "0"]) {
        assert_eq!(exit_3132, 1);
        assert_eq!(ds_3132.len(), 1, "{ds_3132:?}");
        assert_eq!(ds_3132[0]["rule"], "missing-conditional-definition-field");
        assert!(ds_3132[0]["message"].as_str().unwrap().contains("referenceEntityDraftOptions"));
    }
}

#[test]
fn inferred_entity_mode_accepts_the_std_call_shape() {
    let s = Studio::new("inferred-entity");
    s.write("draft.fs", entity_draft(INFERRED));
    assert_eq!(lint(&s, &["draft.fs"], &["--max-warnings", "0"]), (0, vec![]));
    if let Some(result) = lint_3132(&s, &["draft.fs"], &["--max-warnings", "0"]) {
        assert_eq!(result, (0, vec![]));
    }
}

#[test]
fn dynamic_inference_value_does_not_require_manual_options() {
    let s = Studio::new("dynamic-inferred-entity");
    let fields = change_once(INFERRED, "\"inferReferences\" : true", "\"inferReferences\" : INFER");
    let src = change_once(&entity_draft(&fields), "export function draftSide", "const INFER = true;\nexport function draftSide");
    s.write("draft.fs", src);
    assert_eq!(lint(&s, &["draft.fs"], &["--max-warnings", "0"]), (0, vec![]));
    if let Some(result) = lint_3132(&s, &["draft.fs"], &["--max-warnings", "0"]) {
        assert_eq!(result, (0, vec![]));
    }
}

#[test]
fn omitted_inference_still_requires_the_manual_options() {
    let s = Studio::new("omitted-inferred-entity");
    let fields = change_once(INFERRED, "\"inferReferences\" : true,\n        ", "");
    s.write("draft.fs", entity_draft(&fields));
    let (exit, ds) = lint(&s, &["draft.fs"], &["--max-warnings", "0"]);
    assert_eq!(exit, 1, "{ds:?}");
    assert!(
        ds.iter().any(|d| d["rule"] == "missing-conditional-definition-field"
            && d["message"].as_str().unwrap().contains("referenceEntityDraftOptions")),
        "{ds:?}"
    );
    if let Some((exit_3132, ds_3132)) = lint_3132(&s, &["draft.fs"], &["--max-warnings", "0"]) {
        assert_eq!(exit_3132, 1, "{ds_3132:?}");
        assert!(
            ds_3132.iter().any(|d| d["rule"] == "missing-conditional-definition-field"
                && d["message"].as_str().unwrap().contains("referenceEntityDraftOptions")),
            "{ds_3132:?}"
        );
    }
}

#[test]
fn moving_parting_line_sides_to_the_outer_map_cannot_satisfy_the_nested_requirement() {
    let s = Studio::new("misnested-draft");
    let fields = change_once(INFERRED, r#", "partingLineSides" : sides }"#, r#" }, "partingLineSides" : sides"#);
    s.write("draft.fs", entity_draft(&fields));
    let (_, ds) = lint(&s, &["draft.fs"], &[]);
    assert!(
        ds.iter().any(|d| d["message"].as_str().unwrap().contains("partingLineSides")),
        "no diagnostic about the misplaced field: {ds:?}"
    );
    if let Some((_, ds_3132)) = lint_3132(&s, &["draft.fs"], &[]) {
        assert!(
            ds_3132.iter().any(|d| d["message"].as_str().unwrap().contains("partingLineSides")),
            "no 3132 diagnostic about the misplaced field: {ds_3132:?}"
        );
    }
}
