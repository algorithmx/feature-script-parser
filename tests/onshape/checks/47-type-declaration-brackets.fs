FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");

// CHECK 47: the bracketed form of a type declaration (`type X [...]`).
// WHY: Onshape's error message for `type X;` names two possible continuations, "{"[", "typecheck"}",
//      so a bracketed form exists that the parser did not accept (it knew only `type X typecheck Y;`).
//      Whether the brackets carry a number, and what the number means, was never observed.
// OBSERVE: per line: colour, text; whether the declarations are accepted.
// LINTER: the bracketed form is accepted (the number is read and ignored); the empty brackets are a
//         parse error, where Onshape says "missing NUMBER at ']'".
// DECISION: Onshape accepts the bracketed form with a number in it: `type X [1] typecheck Y;` is
//           clean, and so are [2], [0], [3132] and [9999] -- the number is not a version, for a
//           version beyond the parser is refused (the header probe of the session says so). Empty
//           brackets are red "missing NUMBER at ']'" [B] and a name is red "mismatched input 'x'
//           expecting NUMBER" [F]. What the number means was not observed. The parser accepts the
//           bracketed form and reads the number without keeping it: the typecheck predicate is what
//           the linter uses of a type declaration.
type A47 typecheck isA47;          // [A] the documented form
type B47 [] typecheck isB47;        // [B] the bracketed form, empty brackets
type C47 [1] typecheck isC47;       // [C] the bracketed form, a number
type D47 [2] typecheck isD47;       // [D] the bracketed form, another number
type E47 [1.5] typecheck isE47;     // [E] the bracketed form, a fraction
type F47 [x] typecheck isF47;       // [F] the bracketed form, a name
type G47 [0] typecheck isG47;       // [G] the bracketed form, zero
type H47 [3132] typecheck isH47;    // [H] the bracketed form, the parser's version
type I47 [9999] typecheck isI47;    // [I] the bracketed form, a version beyond the parser

predicate isA47(v) { v is map; }
predicate isB47(v) { v is map; }
predicate isC47(v) { v is map; }
predicate isD47(v) { v is map; }
predicate isE47(v) { v is map; }
predicate isF47(v) { v is map; }
predicate isG47(v) { v is map; }
predicate isH47(v) { v is map; }
predicate isI47(v) { v is map; }
