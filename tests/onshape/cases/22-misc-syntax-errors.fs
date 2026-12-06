FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 22  misc-syntax-errors  (group SYN, mode S) =====
// QUESTION: Various documented-invalid statements: typed var without initializer, const without initializer, parenthesised assignment target, `new` of non-box, arrow with non-identifier callee, enum trailing comma / semicolon.
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 22 for what to observe.

function m1() { var n is number; return n; }                   // [A] typed var, no initializer
function m2() { const k; return k; }                           // [B] const, no initializer
function m3() { var m = {}; (m).x = 1; return m; }             // [C] parenthesised target
function m4() { var m = {}; m.x = 1; return m; }               // [D] control
function m5() { var n = new map(); return n; }                 // [E] new non-box
function m6() { var n = new box(1); return n[]; }              // [F] control
function m7(v) { return v->(println)(); }                      // [G] callee is not an identifier
function m8(v) { return v->println(); }                        // [H] control
enum M9A { X, Y, }                                             // [I] enum trailing comma
enum M9B { X, Y };                                             // [J] enum trailing semicolon
enum M9C { X, Y }                                              // [K] control
