FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");

// CHECK 46e: the tab's exported enum as a parameter type through the namespaced import (`is NS::Enum`).
// WHY: checks 46 and 46d settled an enum of another tab as a parameter type under a plain and under `export import`;
//      the qualified type through a namespaced import of that tab was never observed (the linter parses a qualified
//      type reference).
// LINTER (baseline): nothing: the namespaced import is opaque for the linter, the qualified type and members
//      included.
// OBSERVE: per line: colour, text.
// LINTER: three findings, the same three Onshape marks: `enum-parameter-not-exported` at [B] ("definition.choice:
//         Enum used as parameter type must be exported"), `precondition-analysis-failed` at the feature constant, and
//         `unknown-enum-member` at [D] ("Invalid enum access: T46::ScratchEnum.GAMMA"). The member the enum does
//         have, at [C], is silent.
// DECISION: a qualified type is accepted as a parameter type, and a namespaced import does not put the tab's enum
//           into the export closure either: the check 46 pair of markers ("Nonconforming feature function 'chk46e':
//           precondition analysis failed", "definition.choice: Enum used as parameter type must be exported"); an
//           unknown member through the namespace is "Invalid enum access: T46::ScratchEnum.GAMMA". The linter reports
//           the same three, since it reads a namespaced import that resolves like a plain one.

T46::import(path : "496837450ae53b0b1f5abc67", version : "01109f44d50273e22eacc247");    // [A]

annotation { "Feature Type Name" : "ZZ chk46e" }
export const chk46e = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        definition.choice is T46::ScratchEnum;       // [B] the qualified enum as a parameter type
    }
    {
        println(definition.choice ~ T46::ScratchEnum.ALPHA ~ T46::ScratchEnum.GAMMA);   // [C] [D] a member of it, and one it does not have
    });
