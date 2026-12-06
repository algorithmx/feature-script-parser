FeatureScript 347;
import(path : "onshape/std/geometry.fs", version : "347.0");

// CHECK 09b: companion of 09, deliberately an OLD version header (the only way to see old-version behaviour). Paste into a separate Feature Studio.
// Same declaration as 09 [A]; expected if the model era worked: no marker, feature offered, regenerates.
export const LEGACY_INT_BOUNDS = { "min" : 2, "max" : 250, (unitless) : [2, 4, 250] } as IntegerBoundSpec;

annotation { "Feature Type Name" : "ZZ chk09b" }
export const chk09b = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Count" }
        isInteger(definition.count, LEGACY_INT_BOUNDS);
    }
    {
        println("PROBE 09b.ran count=" ~ definition.count);
    }, { count : 4 });
