# -*- coding: utf-8 -*-
# Part C: bound specs, feature UI, pass fixtures.
from cases_a import case, feat, PROBE_FN

def bfeat(var, tname, pred_line, label="Value", field="value"):
    return feat(var, tname, '        println("PROBE %s %s => " ~ definition.%s);\n' % (var[1:], field, field),
        pre='        annotation { "Name" : "%s" }\n%s\n' % (label, pred_line))

case(slug="bound-unitless-length", group="BOUND", mode="M",
 q="HEADLINE: `isLength(x, { (unitless) : [0, 1, 10] } as LengthBoundSpec)`: static analysis? Dialog? Runtime default? Monitored typecheck?",
 observe="Static marker on [A] (precondition analysis). Part B: insert ZZ43a: does it insert, what is the length field default, any notice? Repeat ZZ43b (control, meter). Then Monitor the Part Studio and record typecheck warnings.",
 doc="library.html#LengthBoundSpec (keys are length units); units module",
 vs="VERSION-SENSITIVE: LengthBoundSpec's typecheck/canBeLengthBoundSpec could have been tightened/loosened after 2960.",
 code=bfeat("c43a", "ZZ43a unitless length", '        isLength(definition.depth, { (unitless) : [0, 1, 10] } as LengthBoundSpec);   // [A]', "Depth", "depth") + "\n" +
      bfeat("c43b", "ZZ43b meter length (control)", '        isLength(definition.depth, { (meter) : [0, 1, 10] } as LengthBoundSpec);      // [B] control', "Depth", "depth"),
 tags={"A": "linter: bound-spec-unit error (+ typecheck-failed warning with std)", "B": "none"},
 rt=[("43a depth", "prints a default (1?) or notice/error", ""), ("43b depth", "1 meter", "")],
 features=["ZZ43a unitless length", "ZZ43b meter length (control)"])

case(slug="bound-wrong-dimension", group="BOUND", mode="M",
 q="Bound-spec unit of the wrong dimension: degrees for a LengthBoundSpec, metres for an AngleBoundSpec, metres for an IntegerBoundSpec. Control: degrees for an AngleBoundSpec.",
 observe="Static markers [A]-[D]. Insert ZZ44a-d: dialog default / notices. Then Monitor and record typecheck warnings.",
 doc="library.html#LengthBoundSpec, #AngleBoundSpec, #IntegerBoundSpec; units module",
 vs="VERSION-SENSITIVE (typechecks of *BoundSpec).",
 code=bfeat("c44a", "ZZ44a degree in length", '        isLength(definition.value, { (degree) : [0, 5, 90] } as LengthBoundSpec);     // [A]') + "\n" +
      bfeat("c44b", "ZZ44b meter in angle", '        isAngle(definition.value, { (meter) : [0, 1, 2] } as AngleBoundSpec);        // [B]') + "\n" +
      bfeat("c44c", "ZZ44c meter in integer", '        isInteger(definition.value, { (meter) : [1, 2, 3] } as IntegerBoundSpec);    // [C]') + "\n" +
      bfeat("c44d", "ZZ44d degree in angle (control)", '        isAngle(definition.value, { (degree) : [0, 45, 90] } as AngleBoundSpec);     // [D] control'),
 tags={"A": "linter: bound-spec-unit error", "B": "linter: bound-spec-unit error", "C": "linter: bound-spec-unit error", "D": "none"},
 rt=[("44a-d value", "see notices; 44d prints 45 degree (or its radian equivalent)", "")],
 features=["ZZ44a degree in length", "ZZ44b meter in angle", "ZZ44c meter in integer", "ZZ44d degree in angle (control)"])

case(slug="bound-range-shape-integer", group="BOUND", mode="M",
 q="Bound-spec value problems: min<=default<=max violated, non-unit key, short triple, non-integer IntegerBoundSpec default; control: RealBoundSpec with 2.5.",
 observe="Static markers [A]-[F]. Insert ZZ45a (range), ZZ45b (string key), ZZ45c (integer), ZZ45d (consts feature, prints B/D/F). Notices; then Monitor and record typecheck warnings.",
 doc="library.html#LengthBoundSpec / #IntegerBoundSpec / #RealBoundSpec",
 vs="VERSION-SENSITIVE (typechecks of *BoundSpec).",
 code=bfeat("c45a", "ZZ45a out of range", '        isLength(definition.value, { (inch) : [0, 20, 10] } as LengthBoundSpec);      // [A] default > max') + "\n" +
      bfeat("c45b", "ZZ45b string key", '        isLength(definition.value, { "meter" : [0, 1, 2] } as LengthBoundSpec);       // [C] key is a string, not a unit') + "\n" +
      bfeat("c45c", "ZZ45c integer 2.5", '        isInteger(definition.value, { (unitless) : [0, 2.5, 10] } as IntegerBoundSpec); // [E]') + "\n" +
      "const C45_B = { (millimeter) : [10, 5, 0] } as LengthBoundSpec;   // [B] inverted\n"
      "const C45_D = { (meter) : [0, 1] } as LengthBoundSpec;             // [D] short triple\n"
      "const C45_F = { (unitless) : [0, 2.5, 10] } as RealBoundSpec;      // [F] control\n\n" +
      feat("c45d", "ZZ45d consts", '        println("PROBE 45d B => " ~ C45_B);\n        println("PROBE 45d D => " ~ C45_D);\n        println("PROBE 45d F => " ~ C45_F);\n'),
 tags={"A": "linter: bound-spec-range error", "B": "linter: bound-spec-range error", "C": "linter: bound-spec-shape error", "D": "linter: bound-spec-shape error",
       "E": "linter: bound-spec-integer error", "F": "none"},
 rt=[("45a value", "notice / default", ""), ("45b value", "notice / default", ""), ("45c value", "notice / default", ""), ("45d B", "printed map", ""), ("45d D", "printed map", ""), ("45d F", "printed map", "")],
 features=["ZZ45a out of range", "ZZ45b string key", "ZZ45c integer 2.5", "ZZ45d consts"])

case(slug="bound-wrong-spec-for-predicate", group="BOUND", mode="M",
 q="Bound spec of the wrong kind for the predicate (angle spec in isLength; length spec in isInteger) and `isAngle` with no bounds argument.",
 observe="Static markers [A]-[C]. Insert ZZ46a-c: dialog/notices; Monitor for typecheck warnings.",
 doc="library.html (isLength / isInteger / isAngle signatures); uispec.html (Quantities: bounds)",
 vs="VERSION-SENSITIVE (predicate overloads).",
 code=bfeat("c46a", "ZZ46a angle spec in isLength", '        isLength(definition.value, ANGLE_360_BOUNDS);       // [A]') + "\n" +
      bfeat("c46b", "ZZ46b length spec in isInteger", '        isInteger(definition.value, LENGTH_BOUNDS);         // [B]') + "\n" +
      bfeat("c46c", "ZZ46c isAngle no bounds", '        isAngle(definition.value);                          // [C]'),
 tags={"A": "linter: call-argument-type error", "B": "linter: call-argument-type error", "C": "linter: quantity-missing-bounds error"},
 rt=[("46a-c value", "notices", "")],
 features=["ZZ46a angle spec in isLength", "ZZ46b length spec in isInteger", "ZZ46c isAngle no bounds"])

case(slug="feature-annotation-typos", group="UI", mode="R",
 q="Feature/parameter annotation mistakes: unknown feature key, missing callback function, string for MaxNumberOfPicks, string Filter, misspelt parameter key; plus a feature without Feature Type Name.",
 observe="Static markers [A]-[F]; Part B: ZZ47 inserts? dialog? notices (esp. the missing 'Editing Logic Function').",
 doc="uispec.html (Feature annotations; Queries; Feature parameters); annotations.html",
 vs="Documented keys may have changed.",
 code=r'''
annotation { "Feature Type Name" : "ZZ47 typos", "Feature Name" : "Oops", "Editing Logic Function" : "missingFn" }   // [A] unknown key "Feature Name"; [B] callback missing
export const c47 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Faces", "Filter" : EntityType.FACE, "MaxNumberOfPicks" : "2" }   // [C]
        definition.faces is Query;
        annotation { "Name" : "Edges", "Filter" : "EDGE" }                                     // [D]
        definition.edges is Query;
        annotation { "Name" : "Flag", "Defualt" : true }                                       // [E]
        definition.flag is boolean;
    }
    {
        println("PROBE 47 flag => " ~ definition.flag);
    });

annotation { "Feature Name" : "no type name" }
export const c47b = defineFeature(function(context is Context, id is Id, definition is map)    // [F]
    precondition { }
    { });
''',
 tags={"A": "linter: unknown-feature-annotation-key info", "B": "linter: feature-callback-not-found warning", "C": "linter: max-picks-not-integer-literal error",
       "D": "linter: query-filter-form warning", "E": "linter: unknown-parameter-annotation-key info", "F": "linter: feature-missing-type-name warning"},
 rt=[("47 flag", "prints default (false) or notice/error", "")],
 features=["ZZ47 typos"])

case(slug="feature-parameter-forms", group="UI", mode="R",
 q="Parameter-spec problems: wrong Default type, enum not exported, same parameter twice, condition on a later parameter, default type vs kind, undeclared definition.x in body, unknown key in defineFeature defaults.",
 observe="Static markers [A]-[G]; Part B: console PROBE 48.x and notices.",
 doc="uispec.html (Booleans, Strings, Enums; Conditional visibility; Arrays); library.html#defineFeature",
 vs="none",
 code=r'''
enum C48Hidden { A, B }

annotation { "Feature Type Name" : "ZZ48 parameter forms" }
export const c48 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag", "Default" : "yes" }          // [A] string default for a boolean
        definition.flag is boolean;
        annotation { "Name" : "Choice" }
        definition.choice is C48Hidden;                            // [B] enum not exported
        annotation { "Name" : "Flag again" }
        definition.flag is boolean;                                // [C] duplicate parameter
        if (definition.later)                                      // [D] refers to a later parameter
        {
            annotation { "Name" : "Text", "Default" : 3 }          // [E] number default for a string
            definition.text is string;
        }
        annotation { "Name" : "Later" }
        definition.later is boolean;
    }
    {
        println("PROBE 48.flag => " ~ definition.flag);
        var m = try silent ("" ~ definition.missing);             // [F] never specified
        println("PROBE 48.missing => " ~ (m == undefined ? "<undefined>" : m));
    }, { "flag" : false, "nope" : 1 });                           // [G] unknown default key
''',
 tags={"A": "linter: parameter-default-type warning", "B": "linter: enum-parameter-not-exported error", "C": "linter: duplicate-parameter error",
       "D": "linter: condition-references-unspecified-parameter warning", "E": "linter: parameter-default-type warning",
       "F": "linter: undeclared-definition-parameter warning", "G": "linter: undeclared-definition-parameter warning"},
 rt=[("48.flag", "false or error", ""), ("48.missing", "<undefined>", "")],
 features=["ZZ48 parameter forms"])

case(slug="feature-shape", group="UI", mode="R",
 q="Feature function shape: non-exported feature, signature without `id`, feature with no precondition.",
 observe="Static markers [A]-[C]. Part B: which of ZZ49a/b/c can be inserted; status and notices for each.",
 doc="uispec.html (Defining a feature dialog); feature-types.html",
 vs="none",
 code=r'''
annotation { "Feature Type Name" : "ZZ49a not exported" }
const c49a = defineFeature(function(context is Context, id is Id, definition is map)       // [A]
    precondition { }
    { println("PROBE 49a ran"); });

annotation { "Feature Type Name" : "ZZ49b no id" }
export const c49b = defineFeature(function(context is Context, definition is map)          // [B] missing id
    precondition { }
    { println("PROBE 49b ran"); });

annotation { "Feature Type Name" : "ZZ49c no precondition" }
export const c49c = defineFeature(function(context is Context, id is Id, definition is map) // [C] no precondition block
    { println("PROBE 49c ran"); });
''',
 tags={"A": "linter: feature-not-exported warning (unverified)", "B": "linter: feature-signature warning", "C": "linter: feature-missing-precondition warning"},
 rt=[("49b ran", "", "error expected at insert"), ("49c ran", "printed if allowed", "")],
 features=["ZZ49a not exported (may not exist)", "ZZ49b no id", "ZZ49c no precondition"])

case(slug="ui-annotation-values", group="UI", mode="S",
 q="Annotation value problems: non-string Name, malformed lookup table, a non-parameter statement in a precondition.",
 observe="Markers [A]-[C].",
 doc="uispec.html (Feature parameters; Lookup tables; Defining a feature dialog)",
 vs="none",
 code=feat("c50", "ZZ50 annotation values", r'''        println("PROBE 50 a => " ~ definition.a);
''', pre=r'''        annotation { "Name" : 3 }                                                     // [A]
        definition.a is boolean;
        annotation { "Name" : "Table", "Lookup Table" : { "name" : "x" } }            // [B] missing displayName/entries
        definition.t is LookupTablePath;
        println("not a parameter");                                                   // [C]
'''),
 tags={"A": "linter: annotation-value-type warning", "B": "linter: lookup-table-form warning (x2)", "C": "linter: precondition-unrecognized-statement info"})

case(slug="names-and-types", group="SCOPE", mode="R",
 q="Unknown type after `is`, undeclared namespace, unknown symbol through a std namespace, `@` builtin identifier.",
 observe="Markers [A]-[D]; console PROBE 51.x.",
 doc="type-tags.html; imports.html; tokens.html (@ identifiers)",
 vs="VERSION-SENSITIVE only for [C] if a function of that name were ever added (no).",
 code=r'''
Std51::import(path : "onshape/std/common.fs", version : "VERSION.0");

function n1() { var a is NoSuchType51 = 5; return a; }             // [A]
function n2() { return Missing51::thing(); }                       // [B]
function n3() { return Std51::noSuchStdFunction(); }               // [C]
function n4() { return @internalThing; }                           // [D]

''' + PROBE_FN + "\n" + feat("c51", "ZZ51 names and types", r'''        probe("51.unknownType", function() { return n1(); });
        probe("51.unknownNamespace", function() { return n2(); });
        probe("51.unknownStdSymbol", function() { return n3(); });
        probe("51.builtinIdent", function() { return n4(); });
'''),
 tags={"A": "linter: unknown-type error", "B": "linter: unknown-namespace error", "C": "linter: unknown-std-symbol error", "D": "linter: builtin-identifier warning"},
 rt=[("51.*", "all THROWS", "")],
 features=["ZZ51 names and types"])

# ---------------- pass fixtures (generated from tests/fixtures/pass at gen time)
case(slug="pass-slot-tutorial", group="PASS", mode="S", passfile="slot.fs",
 q="PASS: the official slot tutorial feature (verbatim) must show NO errors/warnings.",
 observe="Record ANY marker (expected: none).",
 doc="tutorials/create-a-slot-feature.html", vs="none", tags={})
case(slug="pass-ui-parameters", group="PASS", mode="S", passfile="ui_parameters.fs",
 q="PASS: combined doc snippets for every parameter kind, groups, arrays, conditional visibility, UIHint must show NO errors.",
 observe="Record ANY marker (expected: none).",
 doc="uispec.html", vs="VERSION-SENSITIVE (UIHint/bounds constants).", tags={})
case(slug="pass-language-examples", group="PASS", mode="S", passfile="language.fs",
 q="PASS: combined language examples from variables/type-tags/top-level/exceptions/syntax pages must show NO errors.",
 observe="Record ANY marker (expected: none).",
 doc="variables.html, type-tags.html, top-level.html, exceptions.html, syntax.html", vs="none", tags={})
