# -*- coding: utf-8 -*-
# Case definitions, part A (D1-D12 + lexical/syntax). See gen.py.
PROBE_FN = r'''
// ---- test harness: runs f, prints its value or the exception ----
function probe(label is string, f)
{
    try
    {
        const v = f();
        var text = try silent ("" ~ v);
        println("PROBE " ~ label ~ " => " ~ (text == undefined ? "<undefined or not printable>" : text));
    }
    catch (e)
    {
        println("PROBE " ~ label ~ " => THROWS");
        println(e);
    }
}

function probeCtx(label is string, context, f)
{
    try
    {
        const v = f(context);
        var text = try silent ("" ~ v);
        println("PROBE " ~ label ~ " => " ~ (text == undefined ? "<undefined or not printable>" : text));
    }
    catch (e)
    {
        println("PROBE " ~ label ~ " => THROWS");
        println(e);
    }
}
'''

def feat(var, tname, body, pre="", defaults=""):
    d = (", " + defaults) if defaults else ""
    return ('annotation { "Feature Type Name" : "%s" }\n'
            'export const %s = defineFeature(function(context is Context, id is Id, definition is map)\n'
            '    precondition\n    {\n%s    }\n    {\n%s    }%s);\n') % (tname, var, pre, body, d)

CASES = []
def case(**kw):
    CASES.append(kw)

# ---------------------------------------------------------------- D1
case(slug="switch-expression", group="D1", mode="R",
 q="D1: Is `switch (x) { K : v, ... }` accepted (expression and statement form) although tokens.html lists `switch` as reserved? What does it evaluate to?",
 observe="Static: marker on [A]/[B]? Part B: console lines for PROBE 01.x.",
 doc="tokens.html (Reserved for future use); no switch form documented",
 vs="Language feature; low risk of version difference.",
 code=r'''
enum C01Color { RED, GREEN, BLUE }

function pick(c is C01Color)
{
    return switch (c)           // [A] expression form
    {
        C01Color.RED : 1,
        C01Color.GREEN : 2,
        C01Color.BLUE : 3
    };
}

function noMatch()
{
    return switch (5) { 1 : "a", 2 : "b" };     // [C] value matches no case
}

function stmtForm(c is C01Color)
{
    switch (c)                  // [B] statement form
    {
        C01Color.RED : println("PROBE 01.stmt => took RED"),
        C01Color.GREEN : println("PROBE 01.stmt => took GREEN")
    };
}
''' + PROBE_FN + "\n" + feat("c01", "ZZ01 switch", r'''        probe("01.green", function() { return pick(C01Color.GREEN); });
        probe("01.nomatch", function() { return noMatch(); });
        probe("01.stmt", function() { stmtForm(C01Color.GREEN); return "ran"; });
'''),
 tags={"A": "Onshape: accepted? (library uses it) ; linter: info switch-expression",
       "B": "same, statement form",
       "C": "no matching case: value / throw / undefined is UNVERIFIED"},
 rt=[("01.green", "2", "THROWS if switch unsupported"),
     ("01.nomatch", "unknown (linter: n/a)", "undefined or THROWS - just record"),
     ("01.stmt", "'PROBE 01.stmt => took GREEN' then 'ran'", "")],
 features=["ZZ01 switch"])

# ---------------------------------------------------------------- D2
case(slug="placeholder-import-version", group="D2", mode="S",
 q="D2a: Is the import version string `\"✨\"` (mirror placeholder) accepted/flagged by Onshape?",
 observe="Marker on [A]? Message text. (A normal valid import is already on line 2.)",
 doc="top-level.html (Imports); `✨` undocumented",
 vs="none",
 code=r'''
import(path : "onshape/std/geometry.fs", version : "✨");     // [A]

export function c02() returns number { return 1; }
''',
 tags={"A": "linter: no diagnostic (its version-placeholder rule only looks at the header). Onshape: ? (expect import error / unresolved version)"})

case(slug="placeholder-header", group="D2", mode="S", variant="header",
 q="D2b: Is the header `FeatureScript ✨;` accepted by Onshape? HEADER VARIANT: replace the whole Feature Studio text with this file (line 1 is NOT the normal header).",
 observe="Marker on line 1 [A]? Message text; does the rest of the file get analyzed?",
 doc="top-level.html / tutorials header form `FeatureScript <version>;`",
 vs="none",
 fixed_header="FeatureScript ✨;   // [A] line 1 is the header under test\nimport(path : \"onshape/std/common.fs\", version : \"VERSION.0\");   // control: normal import\n",
 code=r'''
export function c03() returns number { return 1; }
''',
 tags={"A": "line 1 `FeatureScript ✨;`. linter: version-placeholder warning + non-ascii-outside-literal error expected"})

# ---------------------------------------------------------------- D3
case(slug="predicate-var-assign-for", group="D3", mode="R",
 q="D3: Does Onshape enforce 'no assignments / no var declarations / no C-style for in predicates'? (docs say forbidden; std library does it.)",
 observe="Static markers on [A]-[D]; Part B console: whether calling each predicate works.",
 doc="top-level.html (Predicates)",
 vs="std 3132 library may differ from the v2960 mirror but this tests the language, not the library.",
 code=r'''
predicate hasVar(x)
{
    var y = x;                              // [A] var in predicate
    y is number;
}

predicate hasAssign(x)
{
    x = 1;                                  // [B] assignment in predicate
    x is number;
}

predicate hasCFor(v)
{
    for (var i = 0; i < 2; i += 1)          // [C] C-style for in predicate
    {
        v is number;
    }
}

predicate hasForIn(v is array)
{
    for (var e in v)                        // [D] documented-allowed control
    {
        e is number;
    }
}
''' + PROBE_FN + "\n" + feat("c04", "ZZ04 predicates", r'''        probe("04.var(5)", function() { return hasVar(5); });
        probe("04.assign(5)", function() { return hasAssign(5); });
        probe("04.cfor(5)", function() { return hasCFor(5); });
        probe("04.forin", function() { return hasForIn([1, 2]); });
'''),
 tags={"A": "linter: predicate-declaration warning", "B": "linter: predicate-side-effect warning",
       "C": "linter: predicate-declaration/side-effect warnings", "D": "linter: no diagnostic"},
 rt=[("04.var(5)", "true (interpreter) / THROWS if enforced", ""), ("04.assign(5)", "true / THROWS", ""),
     ("04.cfor(5)", "true / THROWS", ""), ("04.forin", "true", "")],
 features=["ZZ04 predicates"])

# ---------------------------------------------------------------- D4
case(slug="annotation-local-variable", group="D4", mode="R",
 q="D4: Can an annotation value use a predicate parameter / function local (docs: no access), or a top-level constant?",
 observe="Static markers on [A]/[B]; Part B: the label of the parameters shown in the feature dialog (what is their Name?), and any notices.",
 doc="annotations.html (annotation values do not have access to function local variables)",
 vs="none",
 code=r'''
const C05_TOP_NAME = "Top-level constant name";

predicate namedLength(definition is map, label is string)
{
    annotation { "Name" : label }           // [A] predicate parameter in annotation
    isLength(definition.dynLen, LENGTH_BOUNDS);
}

''' + feat("c05", "ZZ05 annotation locals", r'''        println("PROBE 05.dynLen => " ~ definition.dynLen);
        println("PROBE 05.topLen => " ~ definition.topLen);
''', pre=r'''        namedLength(definition, "Dynamic label");
        annotation { "Name" : C05_TOP_NAME }    // [B] top-level constant in annotation
        isLength(definition.topLen, LENGTH_BOUNDS);
'''),
 tags={"A": "linter: annotation-local-variable (info). Onshape: ? (analysis warning? dialog label?)",
       "B": "linter: no diagnostic"},
 rt=[("05.dynLen / 05.topLen", "both print a default length e.g. '0.0254 meter'/'1 inch'", "Part B also: dialog shows parameter named 'Dynamic label'? and 'Top-level constant name'? (record both labels; blank/missing is a finding)")],
 features=["ZZ05 annotation locals"])

# ---------------------------------------------------------------- D5
case(slug="precondition-condition-forms", group="D5", mode="S",
 q="D5: Which `if (...)` condition forms does precondition analysis accept: ==/!= on prior params, a function call, `!= undefined`?",
 observe="Markers on [A]-[C] (precondition analysis warnings).",
 doc="uispec.html (Conditional visibility)",
 vs="none",
 code=r'''
function flagIsOn(definition is map) returns boolean
{
    return definition.flag == true;
}

''' + feat("c06", "ZZ06 condition forms", r'''        println("PROBE 06 flag => " ~ definition.flag);
''', pre=r'''        annotation { "Name" : "Flag" }
        definition.flag is boolean;

        if (definition.flag == true)                // [A] documented form
        {
            annotation { "Name" : "A" }
            definition.a is boolean;
        }

        if (flagIsOn(definition))                   // [B] function call (std does this)
        {
            annotation { "Name" : "B" }
            definition.b is boolean;
        }

        if (definition.opt != undefined)            // [C] presence test (std does this)
        {
            annotation { "Name" : "C" }
            definition.c is boolean;
        }
'''),
 tags={"A": "linter: no diagnostic", "B": "linter: precondition-condition-form info", "C": "linter: precondition-condition-form info (no unspecified-parameter warning)"},
 features=[])

# ---------------------------------------------------------------- D6
case(slug="uihint-forms", group="D6", mode="S",
 q="D6: Is `\"UIHint\"` accepted as a string / array of strings, or only `UIHint.X` / arrays of them?",
 observe="Markers on [A]-[D].",
 doc="uispec.html (UIHints)",
 vs="UIHint enum members may have been added after 2960 (names used here exist in std for years).",
 code=r'''
''' + feat("c07", "ZZ07 uihint forms", r'''        println("PROBE 07 flip1 => " ~ definition.flip1);
''', pre=r'''        annotation { "Name" : "Flip1", "UIHint" : UIHint.OPPOSITE_DIRECTION }                    // [A] documented
        definition.flip1 is boolean;

        annotation { "Name" : "Flip2", "UIHint" : "OPPOSITE_DIRECTION" }                         // [B] string
        definition.flip2 is boolean;

        annotation { "Name" : "Len", "UIHint" : ["DISPLAY_SHORT", "FIRST_IN_ROW"] }               // [C] array of strings
        isLength(definition.len, LENGTH_BOUNDS);

        annotation { "Name" : "Flip4", "UIHint" : "OPPOSITE_DIRECTON" }                          // [D] typo
        definition.flip4 is boolean;
'''),
 tags={"A": "linter: none", "B": "linter: none (accepted, names a UIHint)", "C": "linter: none", "D": "linter: uihint-form warning"},
 features=[])

# ---------------------------------------------------------------- D7
case(slug="feature-type-name", group="D7", mode="R",
 q="D7: Is a defineFeature constant without an annotation / without \"Feature Type Name\" / without export flagged, and does it appear as a feature?",
 observe="Static markers [A]-[D]. Part B: in the Part Studio feature list (search 'ZZ08'), which of the named features are offered (ZZ08 control, ZZ08 notexported)?",
 doc="annotations.html / uispec.html (Feature annotations; Defining a feature dialog)",
 vs="none",
 code=r'''
const c08None = defineFeature(function(context is Context, id is Id, definition is map)     // [A] no annotation, not exported
    precondition { }
    {
        println("PROBE 08 none");
    });

annotation { "Name" : "Wrong key" }
export const c08WrongKey = defineFeature(function(context is Context, id is Id, definition is map)   // [B] annotation without Feature Type Name
    precondition { }
    {
        println("PROBE 08 wrongkey");
    });

annotation { "Feature Type Name" : "ZZ08 notexported" }
const c08NotExp = defineFeature(function(context is Context, id is Id, definition is map)   // [D] annotated, NOT exported
    precondition { }
    {
        println("PROBE 08 notexported");
    });

annotation { "Feature Type Name" : "ZZ08 control" }
export const c08Ok = defineFeature(function(context is Context, id is Id, definition is map)       // [C] control
    precondition { }
    {
        println("PROBE 08 control");
    });
''',
 tags={"A": "linter: feature-missing-type-name info", "B": "linter: feature-missing-type-name warning",
       "C": "linter: none", "D": "linter: feature-not-exported warning (unverified)"},
 rt=[("08 control", "'PROBE 08 control' printed when ZZ08 control inserted", "ZZ08 notexported probably not offered at all")],
 features=["ZZ08 control", "ZZ08 notexported (may not exist)"])

# ---------------------------------------------------------------- D8
case(slug="local-shadows-outer", group="D8", mode="R",
 q="D8: Does a local `const f = f();` see the outer `f` in its own initializer? Nested-scope redeclaration? Self-reference with no outer binding?",
 observe="Static markers [A]-[C]; console PROBE 09.x.",
 doc="variables.html (Statement blocks) - scope start not specified",
 vs="none",
 code=r'''
function c09fn() { return 7; }

function viaShadow()
{
    const c09fn = c09fn();              // [A] initializer uses the outer function
    return c09fn;
}

function nestedShadow()
{
    const v = 1;
    {
        const v = v + 1;                // [B] initializer uses the outer local
        return v;
    }
}

function selfRef()
{
    var w = w + 1;                      // [C] no outer w anywhere
    return w;
}
''' + PROBE_FN + "\n" + feat("c09", "ZZ09 shadowing", r'''        probe("09.viaShadow", function() { return viaShadow(); });
        probe("09.nestedShadow", function() { return nestedShadow(); });
        probe("09.selfRef", function() { return selfRef(); });
'''),
 tags={"A": "linter: none", "B": "linter: none (outer binding exists)", "C": "linter: use-before-declaration warning"},
 rt=[("09.viaShadow", "7", "THROWS if the local is already in scope in its initializer"), ("09.nestedShadow", "2", "THROWS"), ("09.selfRef", "THROWS", "")],
 features=["ZZ09 shadowing"])

# ---------------------------------------------------------------- D9
case(slug="optional-definition-fields", group="D9", mode="R",
 q="D9: Are definition-map fields that library.html does not mark 'Optional' really optional (std calls omit them)? Negative control: a truly required field missing.",
 observe="Console PROBE 10.x (no throw vs THROWS and the message).",
 doc="library.html (getAttributes / setAttribute definition fields)",
 vs="VERSION-SENSITIVE: std precondition of getAttributes/setAttribute may differ between 2960 and 3132.",
 code=PROBE_FN + "\n" + feat("c10", "ZZ10 optional fields", r'''        probeCtx("10.getAttributes.noName", context, function(c) { return getAttributes(c, { "entities" : qNothing() }); });
        probeCtx("10.getAttributes.noEntities", context, function(c) { return getAttributes(c, {}); });
        probeCtx("10.setAttribute.noName", context, function(c) { setAttribute(c, { "entities" : qNothing(), "attribute" : { "k" : 1 } }); return "ran"; });
        probeCtx("10.setAttribute.noNameNoAttr", context, function(c) { setAttribute(c, { "entities" : qNothing() }); return "ran"; });
'''),
 tags={},
 rt=[("10.getAttributes.noName", "no throw (value is an empty array, printed '[]' or similar)", "THROWS if 'name' is required"),
     ("10.getAttributes.noEntities", "THROWS (precondition on entities)", ""),
     ("10.setAttribute.noName", "'ran'", "THROWS if name required"),
     ("10.setAttribute.noNameNoAttr", "THROWS (precondition: name or attribute)", "")],
 features=["ZZ10 optional fields"])

# ---------------------------------------------------------------- D11
case(slug="undocumented-annotation-keys", group="D11", mode="R",
 q="D11: Does Onshape flag annotation keys that uispec.html does not list (std uses some)? Control: a clearly bogus key.",
 observe="Markers on [A]-[F]; Part B: does the feature insert, and does the dialog show 6 parameters?",
 doc="uispec.html (Feature annotations; per-parameter annotation keys)",
 vs="Documented key set may have grown by 3132.",
 code=r'''
annotation { "Feature Type Name" : "ZZ11 undocumented keys", "Deprecated" : true, "Bogus Feature Key" : 1 }    // [D] "Deprecated"  [F] bogus feature key
export const c11 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Len", "Column Name" : "X" }                                  // [A] "Column Name" on a length
        isLength(definition.len, LENGTH_BOUNDS);

        annotation { "Name" : "Faces", "Filter" : EntityType.FACE, "AdditionalBoxSelectFilter" : EntityType.FACE }   // [B]
        definition.faces is Query;

        annotation { "Name" : "Items", "MaxNumberOfPicks" : 2 }                              // [C] on an array
        definition.items is array;
        for (var item in definition.items)
        {
            annotation { "Name" : "Item flag" }
            item.flag is boolean;
        }

        annotation { "Name" : "Bogus", "Bogus Key" : 1 }                                     // [E] control
        definition.bogus is boolean;
    }
    {
        println("PROBE 11 len => " ~ definition.len);
    });
''',
 tags={"A": "linter: unknown-parameter-annotation-key info", "B": "linter: info", "C": "linter: info",
       "D": "linter: unknown-feature-annotation-key info", "E": "linter: info (control: if Onshape flags E but not A-C, std keys are 'known')", "F": "linter: info"},
 rt=[("11 len", "default length printed", "")],
 features=["ZZ11 undocumented keys"])

# ---------------------------------------------------------------- D12
case(slug="typecheck-monitor", group="D12", mode="M",
 q="D12: Is a custom type's `typecheck` run when a value is tagged `as T`? (docs: not executed; Onshape debugging page: only in Monitor mode, as a warning).",
 observe="Run the feature twice: (1) plain Part Studio, (2) after clicking 'Monitor' on the Part Studio from the Feature Studio toolbar. Record console and any typecheck warning.",
 doc="top-level.html (Type declarations); debugging-in-feature-studios.html (Type checking)",
 vs="none",
 code=r'''
export type C12Even typecheck canBeC12Even;

export predicate canBeC12Even(value)
{
    value is map;
    value.n % 2 == 0;
}

''' + PROBE_FN + "\n" + feat("c12", "ZZ12 typecheck", r'''        var bad = { "n" : 3 } as C12Even;                 // [A] violates the typecheck
        println("PROBE 12.tagged => reached after tagging");
        probe("12.is", function() { return bad is C12Even; });
        var good = { "n" : 4 } as C12Even;                // [B] control
        probe("12.good.is", function() { return good is C12Even; });
'''),
 tags={"A": "linter: no diagnostic here (typecheck-failed currently fires only for std typechecks it can evaluate). Doc claim: unmonitored no message; monitored a warning in notices", "B": "no warning"},
 rt=[("12.tagged", "console line printed in BOTH runs (flow of execution does not change)", ""),
     ("12.is", "false? (explicit `is` may run the typecheck) - record", ""), ("12.good.is", "true", "")],
 features=["ZZ12 typecheck"])
