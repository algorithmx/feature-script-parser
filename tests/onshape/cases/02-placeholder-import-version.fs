FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 02  placeholder-import-version  (group D2, mode S) =====
// QUESTION: D2a: Is the import version string `"✨"` (mirror placeholder) accepted/flagged by Onshape?
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 02 for what to observe.

import(path : "onshape/std/geometry.fs", version : "✨");     // [A]

export function c02() returns number { return 1; }
