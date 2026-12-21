// The integration test crate: the panic-class lints of the workspace are
// relaxed in test code (clippy.toml), and this marks the whole file as such.
#![cfg(test)]

//! Guardians for `duplicate-imported-top-level`: a top-level declaration of the
//! module beside a Standard Library symbol of the same name, as Onshape reads
//! it (checks 54a-54l, account parser 3149, the library at 3132).
//!
//! A `const` (a feature definition too), an `enum` or a `type` beside any
//! imported symbol is "Duplicate top level symbol name"; so is a function or a
//! predicate beside an imported value; a function and a predicate do not share
//! a name ("Function 'x' cannot share name with any other toplevel"); an
//! overload of an imported function, or of an imported predicate, is silent.
//! What decides is the version of the import: a library that did not export the
//! name then makes no collision, whatever the file's own header says.

#[path = "../../../tests/support/std_dir.rs"]
mod std_dir;

use fs_lint::{lint_source, Config};
use std::collections::BTreeMap;

const COMMON: &str = "FeatureScript 3132;\nimport(path : \"onshape/std/common.fs\", version : \"3132.0\");\n\n";

/// The messages of `duplicate-imported-top-level` by line, in one mode.
/// `no_std`: from the documentation index and the name history alone.
fn reported(src: &str, no_std: bool) -> BTreeMap<u32, String> {
    let cfg = Config { no_std, std_dir: if no_std { None } else { std_dir::std_dir() }, ..Config::default() };
    lint_source("probe.fs", src, &cfg)
        .diagnostics
        .into_iter()
        .filter(|d| d.rule == "duplicate-imported-top-level")
        .map(|d| (d.line, d.message))
        .collect()
}

/// From the index, and from the library's source where it is at hand: the two agree.
fn both_ways(src: &str) -> BTreeMap<u32, String> {
    let index = reported(src, true);
    if std_dir::std_dir().is_some() {
        assert_eq!(reported(src, false), index, "a run on the library's source disagrees with one on the index");
    }
    index
}

/// The line of the one line of `src` that holds `needle`.
fn line_of(src: &str, needle: &str) -> u32 {
    let hits: Vec<u32> = src
        .lines()
        .enumerate()
        .filter(|(_, l)| l.contains(needle))
        .map(|(i, _)| u32::try_from(i).unwrap_or(u32::MAX).saturating_add(1))
        .collect();
    assert_eq!(hits.len(), 1, "{needle:?} is on {hits:?}");
    hits[0]
}

fn duplicate(name: &str) -> String {
    format!("Duplicate top level symbol name '{name}'")
}

fn cannot_share(name: &str) -> String {
    format!("Function '{name}' cannot share name with any other toplevel")
}

/// `[(needle on the line, the message expected there)]` as a map by line.
fn expect(src: &str, pairs: &[(&str, String)]) -> BTreeMap<u32, String> {
    pairs.iter().map(|(needle, message)| (line_of(src, needle), message.clone())).collect()
}

const FEATURE: &str = "defineFeature(function(context is Context, id is Id, definition is map)\n    precondition\n    {\n        annotation { \"Name\" : \"Flag\" }\n        definition.flag is boolean;\n    }\n    {\n        return;\n    })";

#[test]
fn an_enum_a_type_or_a_constant_beside_an_imported_symbol_is_a_duplicate() {
    // Beside an imported const, enum, type, function and predicate, in that order.
    let src = format!(
        "{COMMON}\
         enum meter {{ LOCAL_ONLY }}\n\
         enum BodyType {{ LOCAL_ONLY }}\n\
         enum Circle {{ LOCAL_ONLY }}\n\
         enum skCircle {{ LOCAL_ONLY }}\n\
         enum isInteger {{ LOCAL_ONLY }}\n"
    );
    assert_eq!(
        both_ways(&src),
        expect(
            &src,
            &[
                ("enum meter", duplicate("meter")),
                ("enum BodyType", duplicate("BodyType")),
                ("enum Circle", duplicate("Circle")),
                ("enum skCircle", duplicate("skCircle")),
                ("enum isInteger", duplicate("isInteger")),
            ]
        )
    );

    let src = format!(
        "{COMMON}\
         type inch typecheck isInch;\n\
         type AdjacencyType typecheck isAdjacencyType;\n\
         type Line typecheck isLine;\n\
         type skSolve typecheck isSkSolve;\n\
         type canBeLine typecheck isCanBeLine;\n\
         predicate isInch(v) {{ v is map; }}\n\
         predicate isAdjacencyType(v) {{ v is map; }}\n\
         predicate isLine(v) {{ v is map; }}\n\
         predicate isSkSolve(v) {{ v is map; }}\n\
         predicate isCanBeLine(v) {{ v is map; }}\n"
    );
    assert_eq!(
        both_ways(&src),
        expect(
            &src,
            &[
                ("type inch", duplicate("inch")),
                ("type AdjacencyType", duplicate("AdjacencyType")),
                ("type Line", duplicate("Line")),
                ("type skSolve", duplicate("skSolve")),
                ("type canBeLine", duplicate("canBeLine")),
            ]
        )
    );

    let src = format!(
        "{COMMON}\
         const BoundingType = 15;\n\
         const Plane = 15;\n\
         const skPoint = 15;\n\
         const canBePlane = 15;\n\
         const centimeter = 15;\n"
    );
    assert_eq!(
        both_ways(&src),
        expect(
            &src,
            &[
                ("const BoundingType", duplicate("BoundingType")),
                ("const Plane", duplicate("Plane")),
                ("const skPoint", duplicate("skPoint")),
                ("const canBePlane", duplicate("canBePlane")),
                ("const centimeter", duplicate("centimeter")),
            ]
        )
    );
}

#[test]
fn a_feature_definition_beside_an_imported_symbol_is_a_duplicate() {
    let mut src = String::new();
    for (label, name) in [
        ("Second", "second"),
        ("Compare", "CompareType"),
        ("Cone", "Cone"),
        ("Fit spline", "skFitSpline"),
        ("Tolerant equals", "tolerantEquals"),
    ] {
        src.push_str(&format!("annotation {{ \"Feature Type Name\" : \"{label}\" }}\nexport const {name} = {FEATURE};\n\n"));
    }
    let src = format!("{COMMON}{src}");
    assert_eq!(
        both_ways(&src),
        expect(
            &src,
            &[
                ("export const second", duplicate("second")),
                ("export const CompareType", duplicate("CompareType")),
                ("export const Cone", duplicate("Cone")),
                ("export const skFitSpline", duplicate("skFitSpline")),
                ("export const tolerantEquals", duplicate("tolerantEquals")),
            ]
        )
    );
}

#[test]
fn a_function_or_a_predicate_beside_an_imported_value_is_a_duplicate() {
    // Beside a const, an enum and a type; and beside a value that holds a function (`tag` is a feature definition of the library).
    let src = format!(
        "{COMMON}\
         function yard(x) {{ return x; }}\n\
         function CapType(x) {{ return x; }}\n\
         function Box3d(x) {{ return x; }}\n\
         predicate GeometryType(v) {{ v is map; }}\n\
         predicate Matrix(v) {{ v is map; }}\n\
         predicate foot(v) {{ v is map; }}\n\
         predicate millimeter(v) {{ true; }}\n"
    );
    assert_eq!(
        both_ways(&src),
        expect(
            &src,
            &[
                ("function yard", duplicate("yard")),
                ("function CapType", duplicate("CapType")),
                ("function Box3d", duplicate("Box3d")),
                ("predicate GeometryType", duplicate("GeometryType")),
                ("predicate Matrix", duplicate("Matrix")),
                ("predicate foot", duplicate("foot")),
                ("predicate millimeter", duplicate("millimeter")),
            ]
        )
    );

    let src = concat!(
        "FeatureScript 3132;\nimport(path : \"onshape/std/geometry.fs\", version : \"3132.0\");\n\n",
        "export function tag(context is Context, id is Id) returns array\n{\n    return [];\n}\n"
    );
    assert_eq!(both_ways(src), expect(src, &[("export function tag", duplicate("tag"))]));

    // Beside an operation the library holds in a constant, and beside a feature definition of the library (check 54c).
    let operations = concat!(
        "FeatureScript 3132;\nimport(path : \"onshape/std/geometry.fs\", version : \"3132.0\");\nimport(path : \"onshape/std/common.fs\", version : \"3132.0\");\n\n",
        "function opPattern(context is Context, id is Id, definition is map) { return; }\n",
        "function fCuboid(context is Context, id is Id, definition is map) { return; }\n",
        "function opExtrude(context is Context, id is Id, definition is map) { return; }\n",
        "predicate fCylinder(v) { true; }\n",
        "function skPoint(x) { return x; }\n"
    );
    assert_eq!(
        both_ways(operations),
        expect(
            operations,
            &[
                ("function opPattern", duplicate("opPattern")),
                ("function fCuboid", duplicate("fCuboid")),
                ("function opExtrude", duplicate("opExtrude")),
                ("predicate fCylinder", duplicate("fCylinder")),
            ]
        )
    );

    // The same function beside a library import that does not make `tag` visible.
    let quiet = format!(
        "{COMMON}\
         export function tag(context is Context, id is Id) returns array\n{{\n    return [];\n}}\n"
    );
    assert!(both_ways(&quiet).is_empty());
}

#[test]
fn a_function_and_a_predicate_do_not_share_a_name() {
    let src = format!(
        "{COMMON}\
         predicate skLineSegment(v) {{ true; }}\n\
         function canBePlane(x) {{ return x; }}\n\
         predicate skSolve(v) {{ true; }}\n\
         function isLength(x) {{ return true; }}\n"
    );
    assert_eq!(
        both_ways(&src),
        expect(
            &src,
            &[
                ("predicate skLineSegment", cannot_share("skLineSegment")),
                ("function canBePlane", cannot_share("canBePlane")),
                ("predicate skSolve", cannot_share("skSolve")),
                ("function isLength", cannot_share("isLength")),
            ]
        )
    );
}

#[test]
fn an_overload_of_an_imported_function_or_predicate_is_silent() {
    let src = format!(
        "{COMMON}\
         function skPoint(x) {{ return x; }}\n\
         export function skFitSpline(x) {{ return x; }}\n\
         predicate isInteger(v) {{ true; }}\n\
         export predicate tolerantEquals(a, b, c) {{ true; }}\n"
    );
    assert!(both_ways(&src).is_empty(), "a function overloads functions and a predicate predicates");
}

#[test]
fn the_version_of_the_import_decides() {
    // The library first exported `extendSurface` at 1112: an import of 638 does not bring it, whatever the header says.
    let new_header = format!(
        "FeatureScript 3132;\nimport(path : \"onshape/std/geometry.fs\", version : \"638.0\");\n\n\
         annotation {{ \"Feature Type Name\" : \"Extend\" }}\nexport const extendSurface = {FEATURE};\n"
    );
    assert!(both_ways(&new_header).is_empty(), "a new header over an old import");

    // The shape of a corpus studio, on record silent in Onshape.
    let old = format!(
        "FeatureScript 638;\nimport(path : \"onshape/std/geometry.fs\", version : \"638.0\");\n\n\
         annotation {{ \"Feature Type Name\" : \"Extend\" }}\nexport const extendSurface = {FEATURE};\n"
    );
    assert!(both_ways(&old).is_empty(), "an old header over the same old import");

    // A name the library had at 638, through a module that made it visible then.
    let had = "FeatureScript 638;\nimport(path : \"onshape/std/geometry.fs\", version : \"638.0\");\n\nconst Plane = 15;\n";
    assert_eq!(both_ways(had), expect(had, &[("const Plane", duplicate("Plane"))]));

    // The same feature beside the library of today.
    let now = format!(
        "FeatureScript 3132;\nimport(path : \"onshape/std/geometry.fs\", version : \"3132.0\");\n\n\
         annotation {{ \"Feature Type Name\" : \"Extend\" }}\nexport const extendSurface = {FEATURE};\n"
    );
    assert_eq!(both_ways(&now), expect(&now, &[("export const extendSurface", duplicate("extendSurface"))]));
}

#[test]
fn two_fixtures_that_drifted_from_their_sources() {
    // `enum Color` beside the library's type `Color` (the fixture of case 33 had renamed the case's `C33Color`).
    let colour = "FeatureScript 2960;\nimport(path : \"onshape/std/common.fs\", version : \"2960.0\");\nenum Color { RED, GREEN }\n";
    assert_eq!(both_ways(colour), expect(colour, &[("enum Color", duplicate("Color"))]));

    // The case's own name: no collision.
    let case = "FeatureScript 2960;\nimport(path : \"onshape/std/common.fs\", version : \"2960.0\");\nenum C33Color { RED, GREEN }\n";
    assert!(both_ways(case).is_empty());
}

/// The rules of one kind by line, in one mode.
fn rule_lines(src: &str, rule: &str, no_std: bool) -> Vec<u32> {
    let cfg = Config { no_std, std_dir: if no_std { None } else { std_dir::std_dir() }, ..Config::default() };
    let mut lines: Vec<u32> =
        lint_source("probe.fs", src, &cfg).diagnostics.into_iter().filter(|d| d.rule == rule).map(|d| d.line).collect();
    lines.sort_unstable();
    lines
}

fn rule_lines_both_ways(src: &str, rule: &str) -> Vec<u32> {
    let index = rule_lines(src, rule, true);
    if std_dir::std_dir().is_some() {
        assert_eq!(rule_lines(src, rule, false), index, "a run on the library's source disagrees with one on the index");
    }
    index
}

#[test]
fn a_colliding_declaration_is_unused_though_its_name_is_referenced() {
    // Onshape: "Unused declaration: X" on each of the five, though the lines below use every name.
    let src = format!(
        "{COMMON}\
         enum meter {{ LOCAL_ONLY }}\n\
         enum BodyType {{ LOCAL_ONLY }}\n\
         enum Circle {{ LOCAL_ONLY }}\n\
         enum skCircle {{ LOCAL_ONLY }}\n\
         enum isInteger {{ LOCAL_ONLY }}\n\
         const tellA = meter.LOCAL_ONLY;\n\
         const tellB1 = BodyType.SOLID;\n\
         const tellB2 = BodyType.LOCAL_ONLY;\n\
         const tellD = skCircle(1, 2);\n\
         const tellE = isInteger(1, 2);\n"
    );
    assert_eq!(
        rule_lines_both_ways(&src, "unused-declaration"),
        [4, 5, 6, 7, 8, 9, 10, 11, 12, 13],
        "the five declarations and the five unused tells"
    );
}

#[test]
fn the_members_of_a_colliding_enum_are_those_of_the_import() {
    let src = format!(
        "{COMMON}\
         enum meter {{ LOCAL_ONLY }}\n\
         enum BodyType {{ LOCAL_ONLY }}\n\
         const tellA = meter.LOCAL_ONLY;\n\
         const tellB1 = BodyType.SOLID;\n\
         const tellB2 = BodyType.LOCAL_ONLY;\n"
    );
    // `SOLID` is a member of the imported `BodyType`; `LOCAL_ONLY` of neither import; beside a value, no member is read.
    let cfg = Config { no_std: true, std_dir: None, ..Config::default() };
    let found: Vec<(u32, String)> = lint_source("probe.fs", &src, &cfg)
        .diagnostics
        .into_iter()
        .filter(|d| d.rule == "unknown-enum-member")
        .map(|d| (d.line, d.message))
        .collect();
    assert_eq!(found, [(line_of(&src, "const tellB2"), "Invalid enum access: BodyType.LOCAL_ONLY".to_string())]);
}
