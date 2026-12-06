FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 21  lexical-errors  (group LEX, mode S) =====
// QUESTION: Lexical rules: reserved-for-future-use words (assert case default do switch), keywords `inf`/`typeconvert` as names, `case` as member name, non-ASCII in an identifier, `++`/`--`.
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 21 for what to observe.

function r1() { var assert = 1; return assert; }              // [A]
function r2() { var case = 1; return case; }                  // [B]
function r3() { var default = 1; return default; }            // [C]
function r4() { var do = 1; return do; }                      // [D]
function r5() { var switch = 1; return switch; }              // [E]
function r6() { var m = { "a" : 1 }; return m.case; }         // [F] reserved word as .member
function r7() { var inf = 1; return inf; }                    // [G] keyword per docs
function r8() { var typeconvert = 1; return typeconvert; }    // [H] keyword per docs
function r9() { var silent = 1; return silent + 1; }          // [I] `silent` is not in the keyword list
// comment with é is fine                                      // [L] control (non-ASCII in comment)
const R10_STRING = "çà va é";                                  // [K] control (non-ASCII in string)
export const café = 1;                                         // [J] non-ASCII in identifier
function g1() { var y = 1; y++; return y; }                    // [M]
function g2() { var y = 2--2; return y; }                      // [N]
function g3() { var y = 2 - -2; return y; }                    // [O] control
