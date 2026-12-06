// fixture: Onshape-confirmed (FS 3132), onshape-cases 34 (yellow "Nonconforming precondition: unknown units in spec:"; feature hidden)
// source: https://cad.onshape.com/FsDoc/library.html#LengthBoundSpec ; units module
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
annotation { "Feature Type Name" : "Bad length bounds" }
export const f = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Depth" }
        isLength(definition.depth, { (unitless) : [0, 1, 10] } as LengthBoundSpec);
    }
    {
        println(definition.depth);
    });

// Expected diagnostics (rule @ line), derived from the cited documentation and calibrated against Onshape FS 3132 where noted:
// expect: bound-spec-unit @ 11
// With the std copy, the interpreter-run typecheck agrees:
