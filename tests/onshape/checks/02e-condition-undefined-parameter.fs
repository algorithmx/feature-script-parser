FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 02e: a visibility condition on a parameter that is not defined before it.
// WHY: a first form of check 20g (a plain import of geometry.fs at header 1521) showed
//      "definition.endBound: Only previously defined parameters allowed in comparisons." for
//      `if (definition.endBound != BoundingType.SYMMETRIC)` right after a specification that
//      failed ("Enum used as parameter type must be exported"). Onshape-cases 39 [D] recorded
//      "Condition must refer to existing parameter." for another case. Open: a parameter specified
//      later, one never specified, one whose specification failed in each way (a type Onshape does
//      not recognize, an enum that is not exported, a quantity predicate without a spec), a bare
//      condition, an operand that is not the first, and which parameter the message names. Also:
//      check 11 has the same shape as that first 20g form (a failed enum parameter, then
//      `definition.endBound != BoundingType.SYMMETRIC`) and showed only "Invalid enum access": a
//      comparison whose other operand is invalid itself ([L]-[N]).
// OBSERVE: per line: colour, text; "Nonconforming" per feature.
// LINTER: the same, as errors (yellow in Onshape, but the feature is hidden), in Onshape's words and positions, all
//         under `condition-references-unspecified-parameter`: "Condition must refer to existing parameter." at the
//         start of the condition, for a bare condition on a parameter that is not defined there (specified later,
//         never, or whose specification failed: [A]-[C] [F] [I]); "Only previously defined parameters allowed in
//         comparisons." at the comparison, for an undefined first operand ([D] [H] [K]); "Operand that is compared to
//         must be precomputable." at the operand compared to, for an undefined parameter, an unknown name or an
//         invalid member there (the first operand is then not judged: [E] [L]-[N]); the prefix `definition.<p>: `
//         where Onshape has it. [G] and [J] are clean. A `precondition-condition-form` info for [M] is the linter's
//         own.
// DECISION: a condition may use a parameter only after its specification, and that specification must have succeeded;
//           the three wordings and the prefix follow this check.

enum Local02e { optionA, optionB }

annotation { "Feature Type Name" : "ZZ chk02ea specified later" }
export const chk02ea = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flagA is boolean;

        if (definition.lateA)                                   // [A]
        {
            annotation { "Name" : "X" }
            definition.xA is boolean;
        }

        annotation { "Name" : "Late" }
        definition.lateA is boolean;
    }
    {
        println(definition.flagA);
    });

annotation { "Feature Type Name" : "ZZ chk02eb never specified" }
export const chk02eb = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        if (definition.neverB)                                  // [B]
        {
            annotation { "Name" : "X" }
            definition.xB is boolean;
        }
    }
    {
        println(definition.xB);
    });

annotation { "Feature Type Name" : "ZZ chk02ec after a failed specification" }
export const chk02ec = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "T" }
        definition.tC is number;                                // fails (check 23)

        if (definition.tC)                                      // [C]
        {
            annotation { "Name" : "X" }
            definition.xC is boolean;
        }
    }
    {
        println(definition.xC);
    });

annotation { "Feature Type Name" : "ZZ chk02ed after a failed specification, comparison" }
export const chk02ed = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "T" }
        definition.tD is number;                                // fails

        if (definition.tD == 1)                                 // [D]
        {
            annotation { "Name" : "X" }
            definition.xD is boolean;
        }
    }
    {
        println(definition.xD);
    });

annotation { "Feature Type Name" : "ZZ chk02ee a later parameter as the second operand" }
export const chk02ee = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "OK" }
        definition.okE is boolean;

        if (definition.okE == definition.lateE)                 // [E]
        {
            annotation { "Name" : "X" }
            definition.xE is boolean;
        }

        annotation { "Name" : "Late" }
        definition.lateE is boolean;
    }
    {
        println(definition.okE);
    });

annotation { "Feature Type Name" : "ZZ chk02ef a later parameter under &&" }
export const chk02ef = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "OK" }
        definition.okF is boolean;

        if (definition.okF && definition.lateF)                 // [F]
        {
            annotation { "Name" : "X" }
            definition.xF is boolean;
        }

        annotation { "Name" : "Late" }
        definition.lateF is boolean;
    }
    {
        println(definition.okF);
    });

annotation { "Feature Type Name" : "ZZ chk02eg control" }
export const chk02eg = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "OK" }
        definition.okG is boolean;

        if (definition.okG)                                     // [G] control: specified before
        {
            annotation { "Name" : "X" }
            definition.xG is boolean;
        }
    }
    {
        println(definition.okG);
    });

annotation { "Feature Type Name" : "ZZ chk02eh after an unexported enum type" }
export const chk02eh = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "T" }
        definition.tH is Local02e;                              // fails (check 17)

        if (definition.tH == Local02e.optionA)                  // [H]
        {
            annotation { "Name" : "X" }
            definition.xH is boolean;
        }
    }
    {
        println(definition.xH);
    });

annotation { "Feature Type Name" : "ZZ chk02ei after a quantity predicate without a spec" }
export const chk02ei = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Q" }
        isLength(definition.qI, 5);                             // fails (check 16b [A])

        if (definition.qI)                                      // [I]
        {
            annotation { "Name" : "X" }
            definition.xI is boolean;
        }
    }
    {
        println(definition.xI);
    });

annotation { "Feature Type Name" : "ZZ chk02ej an earlier parameter after a failed specification" }
export const chk02ej = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "OK" }
        definition.okJ is boolean;

        annotation { "Name" : "T" }
        definition.tJ is number;                                // fails

        if (definition.okJ)                                     // [J]
        {
            annotation { "Name" : "X" }
            definition.xJ is boolean;
        }
    }
    {
        println(definition.okJ);
    });

annotation { "Feature Type Name" : "ZZ chk02ek never specified, comparison" }
export const chk02ek = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        if (definition.neverK == 1)                             // [K]
        {
            annotation { "Name" : "X" }
            definition.xK is boolean;
        }
    }
    {
        println(definition.xK);
    });
annotation { "Feature Type Name" : "ZZ chk02el failed parameter, invalid member" }
export const chk02el = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "T" }
        definition.tL is number;                                // fails

        if (definition.tL == MissingEnum02e.member)              // [L]
        {
            annotation { "Name" : "X" }
            definition.xL is boolean;
        }
    }
    {
        println(definition.xL);
    });

annotation { "Feature Type Name" : "ZZ chk02em failed parameter, unknown name" }
export const chk02em = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "T" }
        definition.tM is number;                                // fails

        if (definition.tM == noSuchThing02e)                    // [M]
        {
            annotation { "Name" : "X" }
            definition.xM is boolean;
        }
    }
    {
        println(definition.xM);
    });

annotation { "Feature Type Name" : "ZZ chk02en valid parameter, invalid member" }
export const chk02en = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "OK" }
        definition.okN is boolean;

        if (definition.okN != MissingEnum02e.member)            // [N]
        {
            annotation { "Name" : "X" }
            definition.xN is boolean;
        }
    }
    {
        println(definition.okN);
    });
