FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 20  bare-throw-uncaught  (group THROW, mode R) =====
// QUESTION: What does Onshape show when a feature body executes a bare `throw;` uncaught (feature status, notice text)? Compared with `throw "custom message";`.
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 20 for what to observe.
annotation { "Feature Type Name" : "ZZ20a bare throw" }
export const c20a = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        throw;                                      // [A]
    });

annotation { "Feature Type Name" : "ZZ20b string throw" }
export const c20b = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        throw "custom message";                    // [B] control
    });
