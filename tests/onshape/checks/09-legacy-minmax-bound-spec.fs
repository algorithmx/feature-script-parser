FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 09: legacy bound-spec form `{ "min" : a, "max" : b, (unitless) : [min, default, max] } as IntegerBoundSpec` (and the same with AngleBoundSpec).
// WHY: 18 third-party models (FeatureScript 336-422, 2016-17) declare bounds this way: 113 error-level `bound-spec-shape` + 34 `typecheck-failed`
//      hits in the dcowden corpus, 0 in any model newer than v422. Current std source requires `@size(value) == 1` and `value[unitless] is array`
//      (canBeIntegerBoundSpec), so at 3132 the cast probably fails; at the model's own old version it presumably ran.
// LINTER (baseline): error bound-spec-shape (x3: key "min", key "max", "entries after the first") + warning typecheck-failed on [A] and [B].
// OBSERVE at 3132: editor markers; console PROBE 09.* (does the `as` cast throw? does isInteger accept?). THEN paste 09b (header FeatureScript 347)
//          into a second Feature Studio and observe again.
// DECISION CRITERIA: if 3132 rejects and 347 accepts -> make bound-spec-shape/typecheck-failed version-aware (info
//                    when header < cutoff, note legacy form).
// LINTER: the same, as errors (yellow in Onshape, but the feature is hidden): `bound-spec-legacy-minmax`
//         "definition.count: min and max no longer allowed (see valueBounds.fs documentation)", "definition.count:
//         Expected a range", and the summary; `bound-spec-legacy-minmax` (info, "value only") where a legacy spec is
//         a value, as Onshape is silent there; no "entries after the first" marker (Onshape stops at the legacy key,
//         check 16f).
// DECISION: an error from 442 on, an info below (checks 20, 20b, 09b).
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
export const LEGACY_INT_BOUNDS = { "min" : 2, "max" : 250, (unitless) : [2, 4, 250] } as IntegerBoundSpec;      // [A]
export const LEGACY_ANGLE_BOUNDS = { "min" : 3 * degree, "max" : 45 * degree, (degree) : [3, 8, 45] } as AngleBoundSpec;    // [B]

annotation { "Feature Type Name" : "ZZ chk09" }
export const chk09 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Count" }
        isInteger(definition.count, LEGACY_INT_BOUNDS);
    }
    {
        probe("09.cast int", function() { return { "min" : 2, "max" : 250, (unitless) : [2, 4, 250] } as IntegerBoundSpec; });
        probe("09.modern int (control)", function() { return { (unitless) : [2, 4, 250] } as IntegerBoundSpec; });
    }, { count : 4 });
