FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 03: const + for loops in a FUNCTION precondition and in a predicate (std instantiator.fs / curveGeometry.fs / valueBounds.fs patterns).
// WHY: baseline linter warns predicate-declaration on `const` (instantiator.fs:116) and predicate-declaration + predicate-side-effect on
//      the `var i` / `i += 1` of a C-style for header in a predicate (curveGeometry.fs:299, valueBounds.fs:690). Onshape case 04 line [C] showed NO marker
//      for the C-style for; runtime behaviour was not recorded.
// LINTER (baseline): warning predicate-declaration (A,B), warning predicate-side-effect (B).
// OBSERVE: markers on [A]/[B]; console PROBE 03.*  (expect numbers 3 and true/false from the predicates if Onshape accepts them).
// LINTER: clean: nothing for a `const` in a predicate body or a function precondition, nor for the header of a
//         C-style `for` there.
// DECISION: `predicate-declaration` and `predicate-side-effect` report a `var` declaration and an assignment only
//           (case 04, check 04b).
predicate knotsOk(value)                                // pattern of canBeKnotArray
{
    value is array;
    for (var i = 0; i < size(value); i += 1)            // [B]
    {
        value[i] is number;
        i == 0 || value[i] >= value[i - 1];
    }
}

function sumAllowed(options is map) returns number
precondition
{
    const allowed = ["a", "b", "c"];                    // [A]
    for (var entry in options)
        isIn(entry.key, allowed);
}
{
    return size(options);
}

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

annotation { "Feature Type Name" : "ZZ chk03" }
export const chk03 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        probe("03.fnPre ok", function() { return sumAllowed({ "a" : 1, "b" : 2, "c" : 3 }); });
        probe("03.fnPre bad key", function() { return sumAllowed({ "zzz" : 1 }); });
        probe("03.cfor ok", function() { return knotsOk([0, 1, 2]); });
        probe("03.cfor bad", function() { return knotsOk([2, 1, 0]); });
    });
