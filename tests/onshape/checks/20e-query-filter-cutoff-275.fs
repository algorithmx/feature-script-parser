FeatureScript 275;
import(path : "onshape/std/geometry.fs", version : "275.0");

// CHECK 20e (header 275): a Query parameter without a Filter, at the FIRST version that flags it.
// WHY: found in check 23: "definition.edges: Missing filter and no ALWAYS_HIDDEN UI hint" hides the feature. Searched by header on 2026-12-07 (a fresh page session per failing probe: in a long-lived one Onshape's analysis fails with its own error bubble): 126, 189, 213, 225, 236, 244, 255 clean; 275, 293, 307, 316, 328, 336, 347, 369, 660, 1420, 2960 flagged. The companion at 255 is 20f.
// LINTER: the same, as errors (yellow in Onshape, but the feature is hidden): `query-parameter-missing-filter`
//         "definition.edges: Missing filter and no ALWAYS_HIDDEN UI hint" and the summary.
// DECISION: the version policy of `query-parameter-missing-filter` flags a Query parameter without a filter from 275
//           on.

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
