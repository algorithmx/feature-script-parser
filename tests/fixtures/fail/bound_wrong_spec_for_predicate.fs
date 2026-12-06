// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/library.html#isLength-map-LengthBoundSpec ; uispec.html (Quantities)
// onshape: calibrated against FS 3132, onshape-cases 37: Onshape reports a spec-kind mismatch only at runtime ("Call isLength(..., AngleBoundSpec (map)) does not match ..."); bound-spec-kind is "beyond Onshape static"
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

// Expected diagnostics (rule @ line), derived from the cited documentation and calibrated against Onshape FS 3132 where noted:
// expect: bound-spec-kind @ 12
// expect: bound-spec-kind @ 14
// expect: precondition-analysis-failed @ 8
// expect: quantity-missing-bounds @ 16
