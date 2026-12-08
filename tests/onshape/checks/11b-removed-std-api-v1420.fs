FeatureScript 1420;
import(path : "onshape/std/geometry.fs", version : "1420.0");

// CHECK 11b: companion of 11 with an OLD header; see 11 for the question. Expect (if old std still had them): no markers, PROBE lines show real values/legacy behaviour.
// LINTER: `call-arity` warnings for the two calls, as Onshape (they throw at run time); for the names the std removed
//         later only infos (`unknown-identifier`, `unknown-enum-member`), saying that the Standard Library exported
//         them at 1420 (data/std_name_history.json).
// DECISION: the version policy lowers a name the std exported at the file's version to an info; `call-arity` is not
//           version-sensitive.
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

annotation { "Feature Type Name" : "ZZ chk11b" }
export const chk11b = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        probe("11b.setProperty 4 args", function() { return context->setProperty(qNothing(), "a", "b"); });
        probe("11b.clusterVertexQueries 3 args", function() { return clusterVertexQueries(context, qNothing(), 1e-5 * meter); });
        probe("11b.SecondDirectionBoundingType", function() { return SecondDirectionBoundingType.BLIND; });
        probe("11b.BoundingType.SYMMETRIC", function() { return BoundingType.SYMMETRIC; });
    });
