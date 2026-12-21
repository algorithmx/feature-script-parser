FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "638.0");

// CHECK 54e: a feature definition named `extendSurface` under the header of today, over an import at 638.
// WHY: a corpus studio (`extend-surface.fs`, header 638, `geometry.fs` at 638.0) defines
//      `extendSurface` beside the import and Onshape is silent, which the registry read as "a
//      feature definition is no duplicate". The name first was exported at 1112
//      (`tools/corpus/std_history.py`). Whether the header or the import's version decides which
//      names are imported was never observed.
// OBSERVE: colour, text.
// LINTER: nothing: the import is read at the version it names, and `geometry.fs` at 638.0 has no
//         `extendSurface`.
// DECISION: Onshape is silent (parser 3149, 2026-12-21): the version of the import decides, not
//           the header. The old studio's silence is the std's history, not an exemption.

annotation { "Feature Type Name" : "Extend" }
export const extendSurface = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        return;
    });
