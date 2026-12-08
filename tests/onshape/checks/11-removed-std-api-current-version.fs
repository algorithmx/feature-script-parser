FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");

// CHECK 11: std API that older models use but that is absent from the current std/docs (15 unknown-identifier/-type + 8 unknown-enum-member + 7 call-arity errors, ALL in
//      models with header <= 1420): BoundingType.SYMMETRIC, SecondDirectionBoundingType, RevolveType, setProperty(...4 args), clusterVertexQueries(...3 args).
// WHY: they presumably ran at their own version; at 3132 they are almost certainly real errors. The linter cannot tell old from current because it has one std index.
// LINTER (baseline): error unknown-enum-member [A], unknown-identifier [B], call-arity [C] [D].
// OBSERVE at 3132: markers/text, and PROBE 11.* exceptions. THEN paste 11b (header FeatureScript 1420) and compare: marker-free there => version-aware downgrade is justified.
// LINTER: the same: Onshape's yellow "Invalid enum access: BoundingType.SYMMETRIC", "Variable
//         SecondDirectionBoundingType not found." and the two "Function X with N argument(s) not found" stay
//         warnings; its errors and the yellow ones that hide the feature are errors ("definition.endBound: Enum used
//         as parameter type must be exported", the map-key error, the summary).
// DECISION: the names the std removed are reported at 3132 as at any version; `call-arity` keeps its warning (the
//           calls throw at run time).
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
annotation { "Feature Type Name" : "ZZ chk11" }
export const chk11 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Bound" }
        definition.endBound is BoundingType;
        if (definition.endBound != BoundingType.SYMMETRIC)                  // [A]
        {
            annotation { "Name" : "Flip" }
            definition.flip is boolean;
        }
    }
    {
        probe("11.enum member", function() { return BoundingType.SYMMETRIC; });                                   // [A]
        probe("11.removed type", function() { return SecondDirectionBoundingType.BLIND; });                       // [B]
        probe("11.setProperty 4 args", function() { return context->setProperty(qNothing(), "a", "b"); });        // [C]
        probe("11.clusterVertexQueries 3 args", function() { return clusterVertexQueries(context, qNothing(), 1e-5 * meter); });   // [D]
    }, { endBound : BoundingType.BLIND, flip : false });
