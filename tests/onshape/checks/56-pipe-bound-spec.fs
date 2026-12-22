FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");
const GOOD_56 = { (meter) : [0, 1, 2] } as LengthBoundSpec;
const BAD_56 = { (meter) : [0, 1, 2], (inch) : [1, 2, 3] } as LengthBoundSpec;

// CHECK 56: a bad bound spec given to a quantity predicate through a pipe.
// WHY: Onshape 3132's precondition analysis marks a bad bound spec at the quantity predicate that
//      uses it (checks 16, 16b): at the constant's initializer, once per use, with the parameter's
//      prefix. The linter's bounds pass read the call form alone and left a pipe alone until an
//      observation said what Onshape makes of it (decision 3 of PHASE3_PLAN.md). BAD_56 has two
//      unit entries: the second is refused ("Only the first map entry may have a min and a max").
// OBSERVE: at the initializer of BAD_56: one notice per parameter that uses it, each with its
//          prefix (`definition.wall` is the pipe, `definition.other` the call); at the pipe that
//          carries its bad spec inline: a notice with the prefix `definition.inline` or nothing;
//          "Nonconforming feature function" for the feature; nothing at the pipe with GOOD_56.
// LINTER: the four notices of Onshape's run, at their positions: `bound-spec-shape` at the
//         initializer of BAD_56 for `definition.wall` (the pipe) and for `definition.other` (the
//         call), `bound-spec-shape` at the inline spec of the other pipe for `definition.inline`,
//         and the summary `precondition-analysis-failed` on the feature's line; nothing at the
//         pipe with GOOD_56, and no "value only" info.
// DECISION: Onshape analyses a pipe's bound spec as it analyses a call's: at a named spec's
//           initializer one notice per use, at an inline spec one, each with the parameter's
//           prefix. The bounds pass validates the pipe sites the precondition facts record as it
//           validates the calls (the second half of step 7b of PHASE3_PLAN.md); check 56b records
//           each bad form through a pipe, marker for marker.

annotation { "Feature Type Name" : "ZZ chk56 pipe bounds" }
export const chk56 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        definition.wall->isLength(BAD_56);                                             // [A] the pipe, a named bad spec
        definition.inline->isLength({ (meter) : [0, 1, 2], (inch) : [1, 2, 3] } as LengthBoundSpec);   // [B] the pipe, its bad spec inline
        isLength(definition.other, BAD_56);                                            // [C] control: the call, the same named bad spec
        definition.quiet->isLength(GOOD_56);                                           // [D] control: the pipe, a good spec
    }
    {
        println("chk56");
    });
