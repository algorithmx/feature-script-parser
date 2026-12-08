FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 26: which unused top-level declarations Onshape marks.
// WHY: the registry says "Unused declaration" is shown only for non-exported `defineFeature`
//      constants and that unused plain constants, functions and types are silent — observed in files
//      that had red parse errors (cases 21, 25), which suppress every semantic marker. Check 24 then
//      showed a yellow "Unused declaration: PRIVATE_TOP" on an unused plain constant whose
//      initializer fails. Whether a valid unused constant, function, predicate, enum or type is
//      marked was never observed in a clean file.
// OBSERVE: per line: colour, text.
// DECISION CRITERIA: unused-private-symbol keeps its info severity, or follows Onshape's warning.
// LINTER: the same: `unused-declaration` (warning, "Unused declaration: X") for an unused constant, whether its
//         initializer is valid ([A]) or fails ([B]), and for an unused function ([C] [H]) and enum ([F]); nothing for
//         a constant that an unused function references ([G]) and for what is exported or used ([E] [I] [K]);
//         `unknown-identifier` (error) for the failing initializer ([B]).
// DECISION: `unused-private-symbol` became `unused-declaration`, a warning in Onshape's words.

const UNUSED_PLAIN_26 = 1;                                     // [A] valid initializer, unused
const UNUSED_ERR_26 = missingErr26;                            // [B] initializer fails (check 24 [B])
function unusedFn26() { return 1; }                            // [C] unused function
predicate unusedPred26(v) { v is map; }                        // [D] used by a type below
export type UnusedType26 typecheck unusedPred26;               // [E] exported type
enum UnusedEnum26 { optionA, optionB }                         // [F] unused enum
const USED_BY_UNUSED_26 = 2;                                   // [G] used only by an unused function
function usesIt26() { return USED_BY_UNUSED_26; }              // [H]
export const EXPORTED_UNUSED_26 = 3;                           // [I] control: exported
export const USES_FN_26 = unusedFn26Used();                    // [J]
function unusedFn26Used() { return 4; }                       // [K] used
