FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 54c: a function or a predicate beside an imported constant, enum, type, function or predicate, and beside a name the library holds in a constant.
// WHY: the std exports operations (`opPattern`, `opExtrude`) and feature definitions (`tag`,
//      `fCuboid`) as constants that hold functions, and the rule read a local function of such a
//      name as an overload of the import. Whether Onshape does was never observed; nor was the line
//      between an overload and a duplicate for declared functions and predicates (check 54d has
//      the other two cells).
// OBSERVE: per line: colour, text; "Unused declaration" beside the error or alone.
// LINTER: `duplicate-imported-top-level` (error, "Duplicate top level symbol name 'X'") and
//         `unused-declaration` (warning) on [A] [B] [C] [E] [F] [G] [H] [L] [M] [N];
//         `unused-declaration` alone on [D] [I]; nothing on the exported overloads [J] [K].
// DECISION: red "Duplicate top level symbol name 'X'" and yellow "Unused declaration: X" beside an
//           imported value ([A] [B] [C] [E] [F] [G] [H]) and beside a constant of the library that
//           holds a function, a feature definition or an operation ([L] [M] [N]); an overload of a
//           declared function or predicate is silent about the name ([D] [I] [J] [K]), an
//           unexported one still "Unused declaration" ([D] [I]) (parser 3149, 2026-12-21). A local
//           function of such a name is a duplicate, not an overload.

function yard(x) { return x; }                     // [A] beside an imported constant
function CapType(x) { return x; }                  // [B] beside an imported enum
function Box3d(x) { return x; }                    // [C] beside an imported type
function skPoint(x) { return x; }                  // [D] beside a declared function: an overload
predicate GeometryType(v) { v is map; }            // [E] beside an imported enum
predicate Matrix(v) { v is map; }                  // [F] beside an imported type
predicate foot(v) { v is map; }                    // [G] beside an imported constant
predicate millimeter(v) { true; }                  // [H] beside an imported constant (a unit)
predicate tolerantEquals(v, w, z) { true; }        // [I] beside declared predicates: an overload
export function skFitSpline(x) { return x; }       // [J] exported, beside a declared function: an overload
export predicate isInteger(v) { true; }            // [K] exported, beside declared predicates: an overload
function tag(context is Context, id is Id) returns array { return []; }                      // [L] beside a feature definition of the library
function opPattern(context is Context, id is Id, definition is map) { return; }             // [M] beside an operation the library holds in a constant
function fCuboid(context is Context, id is Id, definition is map) { return; }               // [N] beside a feature definition of the library
