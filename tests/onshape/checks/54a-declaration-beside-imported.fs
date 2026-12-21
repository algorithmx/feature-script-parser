FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 54a: an enum, a type or a constant of the module beside an imported constant, enum, type, function or predicate.
// WHY: `duplicate-imported-top-level` reported a local constant alone, and left enums, types and
//      feature definitions alone on a note that Onshape is silent for them — read from two corpus
//      studios and a fixture (checks 54e-54f show why those were silent: the std of the version
//      their import names did not have the name yet). What Onshape says for each kind of local
//      declaration beside each kind of import was never observed together.
// OBSERVE: per line: colour, text; whether "Unused declaration" stands beside the error.
// LINTER: `duplicate-imported-top-level` (error) and `unused-declaration` (warning) on each of the
//         fifteen lines; nothing on the five predicates the types name.
// DECISION: every cell is red "Duplicate top level symbol name 'X'" with yellow "Unused
//           declaration: X" beside it (parser 3149, 2026-12-21): the kind of the local declaration
//           and the kind of the import make no difference. The rule reports an enum, a type and a
//           feature definition beside a visible import as it reported a constant.

enum meter { LOCAL_ONLY }                          // [A] an enum beside an imported constant
enum BodyType { LOCAL_ONLY }                       // [B] an enum beside an imported enum
enum Circle { LOCAL_ONLY }                         // [C] an enum beside an imported type
enum skCircle { LOCAL_ONLY }                       // [D] an enum beside an imported function
enum isInteger { LOCAL_ONLY }                      // [E] an enum beside an imported predicate

type inch typecheck isInch54a;                     // [F] a type beside an imported constant
type AdjacencyType typecheck isAdjacencyType54a;   // [G] a type beside an imported enum
type Line typecheck isLine54a;                     // [H] a type beside an imported type
type skSolve typecheck isSkSolve54a;               // [I] a type beside an imported function
type canBeLine typecheck isCanBeLine54a;           // [J] a type beside an imported predicate

const BoundingType = 15;                           // [K] a constant beside an imported enum
const Plane = 15;                                  // [L] a constant beside an imported type
const skPoint = 15;                                // [M] a constant beside an imported function
const canBePlane = 15;                             // [N] a constant beside an imported predicate
const centimeter = 15;                             // [O] a constant beside an imported constant: the case the rule was built on

predicate isInch54a(v) { v is map; }
predicate isAdjacencyType54a(v) { v is map; }
predicate isLine54a(v) { v is map; }
predicate isSkSolve54a(v) { v is map; }
predicate isCanBeLine54a(v) { v is map; }
