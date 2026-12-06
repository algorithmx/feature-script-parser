// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/library.html#isLength-map-LengthBoundSpec ; uispec.html (Quantities)
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
annotation { "Feature Type Name" : "Wrong spec" }
export const f = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Length" }
        isLength(definition.len, ANGLE_360_BOUNDS);
        annotation { "Name" : "Count" }
        isInteger(definition.count, LENGTH_BOUNDS);
        annotation { "Name" : "Angle" }
        isAngle(definition.angle);
    }
    {
        println(definition.len ~ definition.count ~ definition.angle);
    });

// Expected diagnostics (rule @ line), derived from the cited documentation:
// expect: call-argument-type @ 11
// expect: call-argument-type @ 13
// expect: quantity-missing-bounds @ 15
