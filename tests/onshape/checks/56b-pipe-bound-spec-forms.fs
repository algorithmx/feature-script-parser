FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");
const GOOD_56 = { (meter) : [0, 1, 2] } as LengthBoundSpec;

// CHECK 56b: each bad form of a bound spec through a pipe, and the good ones.
// WHY: check 56 found that Onshape analyses a pipe's bound spec as a call's (decision 3 of
//      PHASE3_PLAN.md), for a named spec and for an inline one. The message and the marker of each
//      bad form are recorded for the call (checks 16b-16f, 24b; onshape-cases 34-37): at the
//      argument, the key or the value, and "Expected a range" at the call. Through a pipe the
//      bounds pass is to report the same, with "Expected a range" where the pipe begins; the call
//      check is to leave the argument's type to it as at a call.
// OBSERVE: for [A]-[E] the message of its form at the part of the spec it names, with the prefix of
//          its parameter, and "Expected a range" at the start of the pipe; at [F] the message of a
//          call without bounds (onshape-case 37 [C]); nothing at [G], [Q] and [R]; "Nonconforming
//          feature function" for the feature; at [H] the two notices of [A].
// LINTER (baseline): a `call-argument-type` warning at each of [A]-[E] and at [Q], and no finding
//         of the bounds pass: it read the call alone.
// LINTER: the notices of Onshape's run at their positions as `bound-spec-*` errors; at [F]
//         `quantity-missing-bounds` in the linter's wording, which names the parameter
//         (`isLength` parameter `pF` needs a `LengthBoundSpec`) where Onshape prefixes the notice
//         with the parameter before it; the summary `precondition-analysis-failed` on the feature's
//         line; no `call-argument-type`.
// DECISION: Onshape reports through a pipe what it reports at a call, marker for marker, and
//           nothing for a good spec without its tag. The bounds pass validates the pipe sites the
//           precondition facts record (the second half of step 7b of PHASE3_PLAN.md); the call
//           check leaves a pipe's spec to it as it leaves a call's.

annotation { "Feature Type Name" : "ZZ chk56b" }
export const chk56b = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        definition.pA->isLength(5);                                                   // [A] a number for bounds
        definition.pB->isLength({ "x" : 1, (meter) : [0, 1, 2] });                    // [B] a key that is not a unit
        definition.pC->isLength({ (meter) : 5 });                                     // [C] the first value is no range
        definition.pD->isLength({ (meter) : [10, 1, 0] });                            // [D] the min above the default
        definition.pE->isLength({ "min" : 1 * millimeter, "max" : 2 * millimeter });  // [E] the legacy keys
        definition.pF->isLength();                                                    // [F] no bounds
        definition.pG->isLength(GOOD_56);                                             // [G] a good named spec
        definition.pQ->isLength({ (meter) : [0, 1, 2] });                             // [Q] a good spec without its tag
        definition.pR->isLength({ (meter) : [0, 1, 2] } as LengthBoundSpec);          // [R] a good spec, inline and tagged
        isLength(definition.pH, 5);                                                   // [H] control: [A] as a call
    }
    {
        println("chk56b");
    });
