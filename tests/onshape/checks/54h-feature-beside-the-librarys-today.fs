FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");

// CHECK 54h: the definition of check 54e over `geometry.fs` at 3132.0, where the library has the name.
// WHY: the third leg of the version rule: the same feature definition, the import at today's
//      version. The registry's note that `extendSurface` is no duplicate rested on the studio of
//      check 54f; the same name over today's library was never observed.
// OBSERVE: colour, text, position.
// LINTER: `duplicate-imported-top-level` (error) at the name.
// DECISION: red "Duplicate top level symbol name 'extendSurface'" at the name (parser 3149,
//           2026-12-21): a feature definition beside a name the import has is a duplicate.

annotation { "Feature Type Name" : "Extend surface" }
export const extendSurface = defineFeature(function(context is Context, id is Id, definition is map)
precondition {}
{});
