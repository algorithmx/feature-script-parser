// The integration test crate: the panic-class lints of the workspace are
// relaxed in test code (clippy.toml), and this marks the whole file as such.
#![cfg(test)]

//! The bounds pass reads the specification sites the precondition facts
//! record. These controls pin which calls it validates, as Onshape 3132's
//! precondition analysis reads them, and what it reads the numbers of a range
//! through.

use fs_analysis::{analyze, Options};

const STD: &str = "FeatureScript 3132;\nimport(path : \"onshape/std/common.fs\", version : \"3132.0\");\n";
const NOT_A_RANGE: &str = "{ (meter) : 5 }";
const DOC: &str = " (https://cad.onshape.com/FsDoc/library.html#LengthBoundSpec)";

fn feature(decls: &str, precondition: &str) -> String {
    format!(
        "{STD}{decls}annotation {{ \"Feature Type Name\" : \"F\" }}\n\
         export const f = defineFeature(function(context is Context, id is Id, definition is map)\n    \
         precondition\n    {{\n{precondition}    }}\n    \
         {{ }});\n"
    )
}

/// The bounds findings as `rule | message`, in the order the analysis reports them.
fn bounds(src: &str) -> Vec<String> {
    let module = fs_syntax::parse_module(src).expect("parses");
    analyze(&module, &Options::default())
        .into_iter()
        .filter(|f| f.rule.starts_with("bound-spec-"))
        .map(|f| format!("{} | {}", f.rule, f.message))
        .collect()
}

fn not_a_range(param: &str) -> [String; 2] {
    [
        format!("bound-spec-shape | {param}: Expected a range"),
        format!("bound-spec-shape | {param}: First map entry must have a min and a max{DOC}"),
    ]
}

/// An out-of-order range (Onshape 3132, check 16d): the range's message, and "Expected a range" at the call.
fn out_of_order(param: &str, values: &str) -> [String; 2] {
    [
        format!("bound-spec-shape | {param}: Expected a range"),
        format!("bound-spec-range | {param}: Min should not be greater than the default (bounds must satisfy min <= default <= max, got {values}){DOC}"),
    ]
}

#[test]
fn every_call_the_precondition_analysis_reads_is_validated() {
    // At the top level, under a condition and negated: each is read once, with the parameter as Onshape prefixes it.
    for precondition in [
        format!("        isLength(definition.a, {NOT_A_RANGE});\n"),
        format!("        if (true) {{ isLength(definition.a, {NOT_A_RANGE}); }}\n"),
        format!("        !isLength(definition.a, {NOT_A_RANGE});\n"),
        format!("        (isLength(definition.a, {NOT_A_RANGE}));\n"),
    ] {
        let mut got = bounds(&feature("", &precondition));
        got.sort();
        let mut want = not_a_range("definition.a").to_vec();
        want.sort();
        assert_eq!(got, want, "{precondition}");
    }
    // A member of an element of an array parameter, over the loop that visits the elements (uispec.html, Arrays): prefixed as it is written.
    let src = feature(
        "",
        &format!("        definition.profiles is array;\n        for (var profile in definition.profiles) {{\n            isLength(profile.width, {NOT_A_RANGE});\n        }}\n"),
    );
    let mut got = bounds(&src);
    got.sort();
    let mut want = not_a_range("profile.width").to_vec();
    want.sort();
    assert_eq!(got, want);
    // The name of the definition is whatever the third parameter is called.
    let src = feature("", &format!("        isLength(spec.a, {NOT_A_RANGE});\n")).replace("definition is map", "spec is map");
    let mut got = bounds(&src);
    got.sort();
    let mut want = not_a_range("spec.a").to_vec();
    want.sort();
    assert_eq!(got, want);
}

#[test]
fn calls_the_precondition_analysis_does_not_read_are_left_alone() {
    // The body of a predicate of the module that takes the definition.
    let factored = feature(
        &format!("predicate wallOk(definition is map) {{ return isLength(definition.wall, {NOT_A_RANGE}); }}\n"),
        "        wallOk(definition);\n",
    );
    // The loop variable over an array parameter.
    let alias = feature("", &format!("        for (var q in definition.items) {{ isLength(q, {NOT_A_RANGE}); }}\n"));
    // A member of a parenthesized name, and a callee in parentheses.
    let parenthesized = [
        feature("", &format!("        isLength((definition).a, {NOT_A_RANGE});\n")),
        feature("", &format!("        (isLength)(definition.a, {NOT_A_RANGE});\n")),
    ];
    // A pipe: not validated until an Onshape check says what its analysis makes of it.
    let pipe = feature("", &format!("        definition.a->isLength({NOT_A_RANGE});\n"));
    for src in [factored, alias, pipe].into_iter().chain(parenthesized) {
        assert!(bounds(&src).is_empty(), "{src}");
    }
}

#[test]
fn a_range_is_read_through_constants_arithmetic_a_ternary_and_an_index() {
    const DECLS: &str = "const MAX = 10;\nconst MIN = 0;\nconst LIMITS = [0, 10];\nconst WIDE = true;\n";
    let call = |range: &str| feature(DECLS, &format!("        isLength(definition.a, {{ (meter) : [{range}] }});\n"));
    // Well-ordered ranges: nothing to report, and not "Expected a range".
    for range in [
        "MIN, 5, MAX",
        "MIN + 1, 5, MAX - 1",
        "LIMITS[0], LIMITS[1] / 2, LIMITS[1]",
        "WIDE ? 0 : 5, 5, 10",
        "0, 2 + 3, 2 ^ 3",
        "0, 10 % 6, 10",
    ] {
        assert!(bounds(&call(range)).is_empty(), "{range}");
    }
    // Each read as the numbers it is, and reported where they are out of order.
    for (range, values) in [
        ("MAX, 1, MIN", "[10, 1, 0]"),
        ("LIMITS[1], 5, LIMITS[0]", "[10, 5, 0]"),
        ("WIDE ? 10 : 0, 5, 0", "[10, 5, 0]"),
        ("2 * 3 + 4, 5, 2 ^ 3", "[10, 5, 8]"),
    ] {
        assert_eq!(bounds(&call(range)), out_of_order("definition.a", values), "{range}");
    }
}

#[test]
fn each_call_is_reported_once_at_its_own_parameters() {
    let src = feature(
        "",
        &format!("        isLength(definition.a, {{ (meter) : [10, 1, 0] }});\n        isAngle(definition.b, {{ (degree) : 5 }});\n        isLength(definition.c, {NOT_A_RANGE});\n"),
    );
    let got = bounds(&src);
    let at = |param: &str| got.iter().position(|f| f.contains(&format!("{param}:"))).unwrap_or(usize::MAX);
    assert_eq!(got.len(), 6, "{got:?}");
    assert!(at("definition.a") < at("definition.b") && at("definition.b") < at("definition.c"), "{got:?}");
}
