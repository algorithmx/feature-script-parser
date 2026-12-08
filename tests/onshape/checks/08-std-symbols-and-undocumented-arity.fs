FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 08: (a) symbols the doc-only std index does not know but real models use constantly; (b) arity of a std function that is defined in std SOURCE but absent from library.html.
// WHY: with --no-std (doc index only) the baseline linter reports ERROR unknown-identifier for ErrorStringEnum (989x in the std copy), FeatureScriptVersionNumber (588x),
//      TOLERANCE (218x), makeQuery, toAttributeId ... after `import onshape/std/common.fs`. Also call-arity is not checked for undocumented std functions (getCurrentVersion(context, 1) is silent).
// LINTER (baseline, --no-std): error unknown-identifier on [A1] [A2] [A3] [A4]; nothing on [B].
// OBSERVE: markers in Onshape: expect NONE on [A1]-[A4] (they resolve via the real std); [B] shows an arity marker or only fails at runtime (PROBE 08.arity).
// DECISION CRITERIA: if [A] is clean in Onshape, unknown-identifier in doc-only mode must be downgraded (info) or the
//                    index extended; for [B] consider std-source signatures when --std is given.
// LINTER: clean for [A], as Onshape; `call-arity` "Function getCurrentVersion with 2 argument(s) not found", a
//         warning as Onshape's yellow.
// DECISION: with the std copy the source's signature decides: an undocumented std symbol is not an unknown name, and
//           a wrong arity is a warning (the call throws at run time).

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

annotation { "Feature Type Name" : "ZZ chk08" }
export const chk08 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        probe("08.ErrorStringEnum", function() { return ErrorStringEnum.POINTS_COINCIDENT; });                      // [A1]
        probe("08.FeatureScriptVersionNumber", function() { return FeatureScriptVersionNumber.V1998_HELIX_UI_UPGRADE; });   // [A2]
        probe("08.TOLERANCE", function() { return TOLERANCE.zeroLength; });                                         // [A3]
        probe("08.makeQuery", function() { return makeQuery(id, "CREATED_BY", EntityType.BODY, {}); });              // [A4]
        probe("08.getCurrentVersion ok", function() { return getCurrentVersion(context); });
        probe("08.arity", function() { return getCurrentVersion(context, 1); });                                    // [B]
    });
