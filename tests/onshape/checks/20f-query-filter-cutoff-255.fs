FeatureScript 255;
import(path : "onshape/std/geometry.fs", version : "255.0");

// CHECK 20f (header 255): the Query parameter of 20e at the LAST version that accepts it.
// WHY: companion of 20e: Searched by header on 2026-12-07 (a fresh page session per failing probe: in a long-lived one Onshape's analysis fails with its own error bubble): 126, 189, 213, 225, 236, 244, 255 clean; 275, 293, 307, 316, 328, 336, 347, 369, 660, 1420, 2960 flagged.
// LINTER: `query-parameter-missing-filter` as an info with the note that Onshape accepts the form at header 255 and
//         below; no error, as Onshape.
// DECISION: see check 20e.

annotation { "Feature Type Name" : "ZZ q" }
export const q = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Edges" }
        definition.edges is Query;
    }
    {
        println(definition.edges);
    });
