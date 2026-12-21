FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 54k: `var` at the top level of a module: the parser's message, beside a name the import has.
// WHY: `top-level-var` rests on the documentation ("top-level constructs are imports, subroutines,
//      constants and types") and no check recorded Onshape's message. The drafts of checks 54a-54d
//      began as `var` declarations and showed the parse error alone.
// OBSERVE: per line: colour, text; whether any other notice stands in a file with a parse error.
// LINTER: `top-level-var` (error) on the five lines, in Onshape's words; `unused-declaration`
//         (warning) on each.
// DECISION: red "extraneous input 'var' expecting {...}" on each of the five lines and nothing
//           else (parser 3149, 2026-12-21): a parse error suppresses every semantic marker, so
//           neither the duplicate nor an unused declaration is shown. The linter's five "Unused
//           declaration" stand where Onshape shows a parse error alone: a finding beyond Onshape
//           static in a file that does not parse.

var millimeter = 15;                               // [A] beside an imported constant
var BooleanOperationType = 15;                     // [B] beside an imported enum
var Vector = 15;                                   // [C] beside an imported type
var skLineSegment = 15;                            // [D] beside an imported function
var isLength = 15;                                 // [E] beside an imported predicate
