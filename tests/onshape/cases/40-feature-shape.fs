FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 40  feature-shape  (group UI, mode R) =====
// QUESTION: Feature function shape: non-exported feature, signature without `id`, feature with no precondition.
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 40 for what to observe.

annotation { "Feature Type Name" : "ZZ40a not exported" }
const c40a = defineFeature(function(context is Context, id is Id, definition is map)       // [A]
    precondition { }
    { println("PROBE 40a ran"); });

annotation { "Feature Type Name" : "ZZ40b no id" }
export const c40b = defineFeature(function(context is Context, definition is map)          // [B] missing id
    precondition { }
    { println("PROBE 40b ran"); });

annotation { "Feature Type Name" : "ZZ40c no precondition" }
export const c40c = defineFeature(function(context is Context, id is Id, definition is map) // [C] no precondition block
    { println("PROBE 40c ran"); });
