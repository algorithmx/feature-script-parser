FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 16e: the bounds argument when it is neither a spec literal nor an unknown name.
// WHY: check 16b saw "Expected bounds to be a map" for a literal number ([A]) and, through a
//      constant, the map checks ([C], [D], [F]); check 24b [C] for an unknown name. Not observed:
//      a constant or an expression whose value is not a map (the corpus has
//      `isLength(definition.width, DEFAULT_SHEET_WIDTH)`, third-party code in use), the result of
//      a call, a member of a constant, an array, a string, `undefined`, a merged map.
// OBSERVE: per line: colour, text; "Nonconforming" per feature.
// LINTER: the same, as errors (yellow in Onshape, but the feature is hidden): `bound-spec-bounds-not-map`
//         "definition.<p>: Expected bounds to be a map" at the argument -- a number, a string, an array, `undefined`,
//         a call, a member, an index, a merged map ([E]-[J], [N] [O]) -- or, when the argument names a top-level
//         constant, at that constant's initializer ([A]-[D], [K]-[M]); `bound-spec-shape` "definition.<p>: Expected a
//         range" at every call; and the summary. [Q], a std constant, is clean.
// DECISION: only a map literal (the argument itself, or the initializer of a top-level constant it names) and a std
//           constant are a spec; anything else is refused at the constant's initializer, at the argument otherwise; a
//           name the std exports at the file's version but the std copy lacks is left alone (check 16i).

const NUM_16E = 5;
const LEN_16E = 5 * meter;
const STR_16E = "x";
const ARR_16E = [1, 2];
const HOLDER_16E = { "bounds" : { (meter) : [0, 1, 2] } };
const MEMBER_16E = HOLDER_16E.bounds;
const MERGED_16E = { (meter) : [0, 1, 2] } ~ { (centimeter) : 5 };
const STD_16E = LENGTH_BOUNDS;
function makeSpec16e() { return { (meter) : [0, 1, 2] }; }
function makeNumber16e() { return 5; }
const CALL_MAP_16E = makeSpec16e();
const CALL_NUM_16E = makeNumber16e();

annotation { "Feature Type Name" : "ZZ chk16ea constant, number" }
export const chk16ea = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "A" }
        isLength(definition.pA, NUM_16E);                       // [A]
    }
    {
        println(definition.pA);
    });

annotation { "Feature Type Name" : "ZZ chk16eb constant, length value" }
export const chk16eb = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "B" }
        isLength(definition.pB, LEN_16E);                       // [B]
    }
    {
        println(definition.pB);
    });

annotation { "Feature Type Name" : "ZZ chk16ec constant, string" }
export const chk16ec = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "C" }
        isLength(definition.pC, STR_16E);                       // [C]
    }
    {
        println(definition.pC);
    });

annotation { "Feature Type Name" : "ZZ chk16ed constant, array" }
export const chk16ed = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "D" }
        isLength(definition.pD, ARR_16E);                       // [D]
    }
    {
        println(definition.pD);
    });

annotation { "Feature Type Name" : "ZZ chk16ee expression, length value" }
export const chk16ee = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "E" }
        isLength(definition.pE, 5 * meter);                     // [E]
    }
    {
        println(definition.pE);
    });

annotation { "Feature Type Name" : "ZZ chk16ef string literal" }
export const chk16ef = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "F" }
        isLength(definition.pF, "x");                           // [F]
    }
    {
        println(definition.pF);
    });

annotation { "Feature Type Name" : "ZZ chk16eg array literal" }
export const chk16eg = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "G" }
        isLength(definition.pG, [1, 2]);                        // [G]
    }
    {
        println(definition.pG);
    });

annotation { "Feature Type Name" : "ZZ chk16eh undefined" }
export const chk16eh = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "H" }
        isLength(definition.pH, undefined);                     // [H]
    }
    {
        println(definition.pH);
    });

annotation { "Feature Type Name" : "ZZ chk16ei call returning a spec" }
export const chk16ei = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "I" }
        isLength(definition.pI, makeSpec16e());                 // [I]
    }
    {
        println(definition.pI);
    });

annotation { "Feature Type Name" : "ZZ chk16ej call returning a number" }
export const chk16ej = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "J" }
        isLength(definition.pJ, makeNumber16e());               // [J]
    }
    {
        println(definition.pJ);
    });

annotation { "Feature Type Name" : "ZZ chk16ek constant, call returning a spec" }
export const chk16ek = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "K" }
        isLength(definition.pK, CALL_MAP_16E);                  // [K]
    }
    {
        println(definition.pK);
    });

annotation { "Feature Type Name" : "ZZ chk16el constant, call returning a number" }
export const chk16el = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "L" }
        isLength(definition.pL, CALL_NUM_16E);                  // [L]
    }
    {
        println(definition.pL);
    });

annotation { "Feature Type Name" : "ZZ chk16em constant, member of a constant" }
export const chk16em = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "M" }
        isLength(definition.pM, MEMBER_16E);                    // [M]
    }
    {
        println(definition.pM);
    });

annotation { "Feature Type Name" : "ZZ chk16en member expression" }
export const chk16en = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "N" }
        isLength(definition.pN, HOLDER_16E.bounds);             // [N]
    }
    {
        println(definition.pN);
    });

annotation { "Feature Type Name" : "ZZ chk16eo index expression" }
export const chk16eo = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "O" }
        isLength(definition.pO, HOLDER_16E["bounds"]);          // [O]
    }
    {
        println(definition.pO);
    });

annotation { "Feature Type Name" : "ZZ chk16ep constant, merged maps" }
export const chk16ep = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "P" }
        isLength(definition.pP, MERGED_16E);                    // [P]
    }
    {
        println(definition.pP);
    });

annotation { "Feature Type Name" : "ZZ chk16eq constant, std spec" }
export const chk16eq = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Q" }
        isLength(definition.pQ, STD_16E);                       // [Q] control
    }
    {
        println(definition.pQ);
    });
