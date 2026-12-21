FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 54d: a function beside an imported predicate, and a predicate beside an imported function.
// WHY: a function beside a declared function overloads it (check 54c [D]). Whether the other two
//      cells of the matrix overload or collide was never observed.
// OBSERVE: per line: colour, text.
// LINTER: `duplicate-imported-top-level` (error, "Function 'X' cannot share name with any other
//         toplevel") and `unused-declaration` (warning) on each of the five lines.
// DECISION: red "Function 'X' cannot share name with any other toplevel" with yellow "Unused
//           declaration: X" on each (parser 3149, 2026-12-21): a function and a predicate never
//           overload each other, whichever side the import is on.

predicate skLineSegment(v) { true; }               // [A] a predicate beside an imported function
predicate skSolve(v) { true; }                     // [B] a predicate beside an imported function
function canBePlane(x) { return x; }               // [C] a function beside an imported predicate
function isLength(x) { return true; }              // [D] a function beside an imported predicate
function canBeCircle(x, y) { return true; }        // [E] a function beside an imported predicate
