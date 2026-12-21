FeatureScript 638;
import(path : "onshape/std/geometry.fs", version : "638.0");

// CHECK 54g: a constant of a name the import had at its version: `Plane` over `geometry.fs` at 638.0.
// WHY: the other half of the version rule: the header and the import of check 54f, with a name the
//      std had at 638 (`surfaceGeometry.fs`). Shows too whether an old version marks the
//      declaration unused.
// OBSERVE: colour, text; "Unused declaration" or not.
// LINTER: `duplicate-imported-top-level` (error) on the `const Plane` line; its `unused-declaration`
//         there is an info, as in every file under 1948 (check 26's text).
// DECISION: red "Duplicate top level symbol name 'Plane'" and nothing else (parser 3149,
//           2026-12-21): the name is imported at 638, and an old version shows no "Unused
//           declaration" beside the duplicate. The linter demotes its notice to an info there.

const Plane = 15;
