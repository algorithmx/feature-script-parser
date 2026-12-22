// The integration test crate: the panic-class lints of the workspace are
// relaxed in test code (clippy.toml), and this marks the whole file as such.
#![cfg(test)]

//! The bounds pass reads the specification sites the precondition facts
//! record. These controls pin which calls it validates, as Onshape's
//! precondition analysis reads them (at a call and through a pipe), what it
//! reads the numbers of a range through, and what the call check leaves to it.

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

/// Every finding as `rule | message`, in the order the analysis reports them.
fn findings(src: &str) -> Vec<(String, String)> {
    let module = fs_syntax::parse_module(src).expect("parses");
    analyze(&module, &Options::default()).into_iter().map(|f| (f.rule.to_string(), f.message)).collect()
}

/// The bounds findings as `rule | message`, in the order the analysis reports them.
fn bounds(src: &str) -> Vec<String> {
    findings(src)
        .into_iter()
        .filter(|(rule, _)| rule.starts_with("bound-spec-"))
        .map(|(rule, message)| format!("{rule} | {message}"))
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
    // The body of a predicate of the module that takes the definition: as a call, and as a pipe.
    let factored = feature(
        &format!("predicate wallOk(definition is map) {{ return isLength(definition.wall, {NOT_A_RANGE}); }}\n"),
        "        wallOk(definition);\n",
    );
    let factored_pipe = feature(
        &format!("predicate wallOf(definition is map) {{ definition.wall->isLength({NOT_A_RANGE}); }}\n"),
        "        wallOf(definition);\n",
    );
    // The loop variable over an array parameter.
    let alias = feature("", &format!("        for (var q in definition.items) {{ isLength(q, {NOT_A_RANGE}); }}\n"));
    // A member of a parenthesized name, and a callee in parentheses: as a call, and as a pipe.
    let parenthesized = [
        feature("", &format!("        isLength((definition).a, {NOT_A_RANGE});\n")),
        feature("", &format!("        (isLength)(definition.a, {NOT_A_RANGE});\n")),
        feature("", &format!("        (definition).a->isLength({NOT_A_RANGE});\n")),
        feature("", &format!("        definition.a->(isLength)({NOT_A_RANGE});\n")),
    ];
    // The loop variable over an array parameter, specified through a pipe.
    let alias_pipe = feature("", &format!("        for (var q in definition.items) {{ q->isLength({NOT_A_RANGE}); }}\n"));
    for src in [factored, factored_pipe, alias, alias_pipe].into_iter().chain(parenthesized) {
        assert!(bounds(&src).is_empty(), "{src}");
    }
}

/// The bounds findings with the offset of each from `head`: `rule | offset | message`.
fn bounds_from(src: &str, head: &str) -> Vec<(String, usize, String)> {
    let start = src.find(head).expect("the specification is in the source");
    let module = fs_syntax::parse_module(src).expect("parses");
    analyze(&module, &Options::default())
        .into_iter()
        .filter(|f| f.rule.starts_with("bound-spec-"))
        .map(|f| (f.rule.to_string(), usize::try_from(f.span.start).unwrap().checked_sub(start).unwrap(), f.message))
        .collect()
}

#[test]
fn a_pipe_is_validated_as_the_call_it_stands_for() {
    // Onshape 3149 analyses `definition.a->isLength(B)` as it analyses `isLength(definition.a, B)`
    // (checks 56, 56b): the same messages; "Expected a range" where the pipe begins, at its
    // receiver; every other message at the part of the spec it names.
    let call = |spec: &str| (feature("", &format!("        isLength(definition.a, {spec});\n")), "isLength(definition.a");
    let pipe = |spec: &str| (feature("", &format!("        definition.a->isLength({spec});\n")), "definition.a->isLength");
    // The offsets of the findings from the specification, in order.
    let offsets = |found: &[(String, usize, String)]| {
        let mut at: Vec<usize> = found.iter().map(|f| f.1).collect();
        at.sort_unstable();
        at
    };
    for (spec, part) in [
        ("5", "5"),
        ("{ \"x\" : 1, (meter) : [0, 1, 2] }", "\"x\""),
        (NOT_A_RANGE, "5"),
        ("{ (meter) : [10, 1, 0] }", "["),
        ("{ (meter) : [10, 1, 0] } as LengthBoundSpec", "["),
        ("{ \"min\" : 1 * millimeter, \"max\" : 2 * millimeter }", "\"min\""),
    ] {
        // The call: the control. Each message once, "Expected a range" at the call, the other at the part.
        let (src, head) = call(spec);
        let mut as_call = bounds_from(&src, head);
        as_call.sort();
        let part_at = src.rfind(part).unwrap().checked_sub(src.find(head).unwrap()).unwrap();
        assert_eq!(offsets(&as_call), [0, part_at], "call {spec}");
        // The pipe: the same findings, marked as Onshape marks them.
        let (src, head) = pipe(spec);
        let mut as_pipe = bounds_from(&src, head);
        as_pipe.sort();
        let part_at = src.rfind(part).unwrap().checked_sub(src.find(head).unwrap()).unwrap();
        assert_eq!(offsets(&as_pipe), [0, part_at], "pipe {spec}");
        assert_eq!(as_pipe, as_call, "pipe {spec}");
    }
    // A good spec through a pipe: nothing, as through a call.
    let decls = "const GOOD = { (meter) : [0, 1, 2] } as LengthBoundSpec;\n";
    for spec in ["GOOD", "{ (meter) : [0, 1, 2] }", "{ (meter) : [0, 1, 2] } as LengthBoundSpec"] {
        assert!(bounds(&feature(decls, &format!("        definition.a->isLength({spec});\n"))).is_empty(), "pipe {spec}");
        assert!(bounds(&feature(decls, &format!("        isLength(definition.a, {spec});\n"))).is_empty(), "call {spec}");
    }
}

#[test]
fn a_named_spec_is_reported_once_per_use_through_a_pipe_and_a_call() {
    // A constant used as bounds at a pipe and at a call (check 16 for the call, check 56 for the
    // pipe): one finding per use at the constant's initializer, each with its parameter's prefix,
    // and "Expected a range" at each specification; nothing more for it as a value.
    let src = feature(
        "const BAD = { (meter) : [10, 1, 0] } as LengthBoundSpec;\n",
        "        definition.a->isLength(BAD);\n        isLength(definition.b, BAD);\n",
    );
    let mut got = bounds(&src);
    got.sort();
    let mut want =
        [out_of_order("definition.a", "[10, 1, 0]"), out_of_order("definition.b", "[10, 1, 0]")].into_iter().flatten().collect::<Vec<_>>();
    want.sort();
    assert_eq!(got, want);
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

#[test]
fn the_call_check_leaves_a_spec_to_the_bounds_pass_at_a_pipe_as_at_a_call() {
    // A spec map without its tag is accepted at a quantity predicate of a precondition (checks 16b
    // [D], 16c [L]; through a pipe, check 56b [Q]): the call check reports nothing of the
    // argument's type, nor for a spec that is no map, which the bounds pass reports. In the body
    // of the feature the untagged map fails at runtime, and the call check still says so.
    let pipe = |spec: &str| feature("", &format!("        definition.a->isLength({spec});\n"));
    let call = |spec: &str| feature("", &format!("        isLength(definition.a, {spec});\n"));
    for spec in ["{ (meter) : [0, 1, 2] }", "5", NOT_A_RANGE] {
        for src in [pipe(spec), call(spec)] {
            assert!(!findings(&src).iter().any(|f| f.0 == "call-argument-type"), "{src}");
        }
    }
    let in_body = |statement: &str| feature("", "").replace("    { });", &format!("    {{ {statement} }});"));
    for statement in ["definition.a->isLength({ (meter) : [0, 1, 2] });", "isLength(definition.a, { (meter) : [0, 1, 2] });"] {
        assert!(
            findings(&in_body(statement)).iter().any(|f| f.0 == "call-argument-type" && f.1.contains("argument 2 is `map`")),
            "{statement}"
        );
    }
}
