FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 02c: calls in a feature precondition that are not parameter specifications.
// WHY: `precondition-no-matching-predicate` rests on case 06 [B] (an unknown function in a
//      visibility condition) and case 41 [C], where a hand-written note has
//      `println("not a parameter");` answered with "definition.t: No matching predicate declaration
//      for println" — right after a lookup-table parameter whose table was malformed. Check 24b saw
//      an unknown callee in a statement get "Function missingPredicate with 1 argument(s) not found"
//      AND "No matching predicate declaration for missingPredicate". Which calls are marked, and
//      whether the marker depends on a preceding failing statement, is settled here.
// OBSERVE: per line: colour, text; "Nonconforming" per feature.
// DECISION CRITERIA: precondition-no-matching-predicate reports exactly the calls marked here.
// LINTER: the same: errors where Onshape's yellow hides the feature ("No matching predicate declaration for X",
//         "Lookup table expression is not an identifier", the bounds messages of [C5], "Cannot create parameter for
//         non-enum user type RealBoundSpec", the condition messages of [C7]-[C9]); warnings as in Onshape for an
//         unknown callee and a wrong arity ("Function X with N argument(s) not found").
// DECISION: `precondition-no-matching-predicate` reports every call that is no parameter specification, with the
//           prefix `definition.<p>: ` where Onshape has it; the bounds rules judge a spec whose callee is known as
//           elsewhere.

const TABLE_02C = {
    "name" : "kind",
    "displayName" : "Kind",
    "entries" : {
        "a" : { "diameter" : "2 * millimeter" },
        "b" : { "diameter" : "4 * millimeter" }
    }
};

annotation { "Feature Type Name" : "ZZ chk02c1 println first" }
export const chk02c1 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        println("x");                                           // [C1]
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        println(definition.flag);
    });

annotation { "Feature Type Name" : "ZZ chk02c2 println after a valid table parameter" }
export const chk02c2 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Table", "Lookup Table" : TABLE_02C }
        definition.t is LookupTablePath;
        println("x");                                           // [C2]
    }
    {
        println(definition.t);
    });

annotation { "Feature Type Name" : "ZZ chk02c3 println after a bad table parameter" }
export const chk02c3 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Table", "Lookup Table" : { "name" : "x" } }
        definition.t is LookupTablePath;
        println("x");                                           // [C3] the case 41 [B] + [C] pair
    }
    {
        println(definition.t);
    });

annotation { "Feature Type Name" : "ZZ chk02c4 println with a parameter" }
export const chk02c4 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
        println(definition.flag);                               // [C4]
    }
    {
        println(definition.flag);
    });

annotation { "Feature Type Name" : "ZZ chk02c5 println after a bad bounds parameter" }
export const chk02c5 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Ratio" }
        isReal(definition.ratio, 5);
        println("x");                                           // [C5]
    }
    {
        println(definition.ratio);
    });

annotation { "Feature Type Name" : "ZZ chk02c6 unknown function in a condition" }
export const chk02c6 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
        if (missingPred02c(definition.flag))                    // [C6]
        {
            annotation { "Name" : "Tag" }
            definition.tag is boolean;
        }
    }
    {
        println(definition.flag);
    });

annotation { "Feature Type Name" : "ZZ chk02c7 known function in a condition" }
export const chk02c7 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
        if (toString(definition.flag) == "true")                // [C7]
        {
            annotation { "Name" : "Tag" }
            definition.tag is boolean;
        }
    }
    {
        println(definition.flag);
    });

annotation { "Feature Type Name" : "ZZ chk02c8 known predicate, wrong count, in a condition" }
export const chk02c8 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Ratio" }
        definition.ratio is RealBoundSpec;
        if (isReal(definition.ratio))                           // [C8]
        {
            annotation { "Name" : "Tag" }
            definition.tag is boolean;
        }
    }
    {
        println(definition.ratio);
    });

annotation { "Feature Type Name" : "ZZ chk02c9 known function in a condition, no parameter" }
export const chk02c9 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
        if (size([1, 2]) == 2)                                  // [C9]
        {
            annotation { "Name" : "Tag" }
            definition.tag is boolean;
        }
    }
    {
        println(definition.flag);
    });
