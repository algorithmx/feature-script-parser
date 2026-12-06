FeatureScript ✨;   // [A] line 1 is the header under test
import(path : "onshape/std/common.fs", version : "VERSION.0");   // control: normal import

// ===== CASE 03  placeholder-header  (group D2, mode S) =====
// QUESTION: D2b: Is the header `FeatureScript ✨;` accepted by Onshape? HEADER VARIANT: replace the whole Feature Studio text with this file (line 1 is NOT the normal header).
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 03 for what to observe.

export function c03() returns number { return 1; }
