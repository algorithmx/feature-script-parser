// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/uispec.html (Feature annotations, Queries)
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
annotation { "Feature Name" : "Oops", "Editing Logic Function" : "missingFn" }
export const f = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Faces", "Filter" : EntityType.FACE, "MaxNumberOfPicks" : "2" }
        definition.faces is Query;
        annotation { "Name" : "Edges", "Filter" : "EDGE" }
        definition.edges is Query;
        annotation { "Name" : "Flag", "Defualt" : true }
        definition.flag is boolean;
    }
    {
        println(definition.faces ~ definition.edges ~ definition.flag);
    });

// Expected diagnostics (rule @ line), derived from the cited documentation:
// expect: unknown-feature-annotation-key @ 6
// expect: feature-callback-not-found @ 6
// expect: feature-missing-type-name @ 7
// expect: max-picks-not-integer-literal @ 10
// expect: query-filter-form @ 12
// expect: unknown-parameter-annotation-key @ 14
