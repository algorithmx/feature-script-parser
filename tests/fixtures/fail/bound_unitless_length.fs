// fixture: doc-derived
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

// Expected diagnostics (rule @ line), derived from the cited documentation:
// expect: bound-spec-unit @ 11
// With the std copy, the interpreter-run typecheck agrees:
// expect-std: typecheck-failed @ 11
