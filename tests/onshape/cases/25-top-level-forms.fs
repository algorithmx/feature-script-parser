FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 25  top-level-forms  (group TOP, mode S) =====
// QUESTION: Top-level forms: import without version, nonexistent std module, empty version string, top-level `var`, top-level constant holding a `box`.
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 25 for what to observe.

import(path : "onshape/std/geometry.fs");                      // [A] no version
import(path : "onshape/std/nosuchmodule.fs", version : "VERSION.0");   // [B] unknown module
import(path : "onshape/std/units.fs", version : "");           // [C] empty version
var c32Var = 1;                                                // [D] top-level var
const C32_BOX = new box(1);                                    // [E] top-level box constant
const C32_OK = 1;                                              // [F] control
