// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/uispec.html (Feature annotations, Queries)
// onshape: calibrated against FS 3132, onshape-cases 38, 11: callback-not-found, "Invalid filter expression string" + "Invalid filter" confirmed; unknown annotation keys are not flagged by Onshape (allow-by-default). The parameter rules need the "Feature Type Name" key: without it Onshape 3132 analyses no precondition (check 16g [M]); an annotation without it is the `feature-missing-type-name` case
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
annotation { "Feature Type Name" : "Oops", "Editing Logic Function" : "missingFn" }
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

// Expected diagnostics (rule @ line), derived from the cited documentation and calibrated against Onshape FS 3132 where noted:
// expect: feature-callback-not-found @ 7
// expect: max-picks-not-integer-literal @ 11
// expect: precondition-analysis-failed @ 8
// expect: query-filter-form @ 13
// expect: query-filter-form @ 13
