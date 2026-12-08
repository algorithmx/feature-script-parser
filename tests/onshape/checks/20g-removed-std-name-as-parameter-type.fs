FeatureScript 1521;
export import(path : "onshape/std/geometry.fs", version : "1521.0");

// CHECK 20g (header 1521): two std names that 1540 removes, as a parameter type and in a condition.
// WHY: checks 20c and 20d put the removal of `SecondDirectionBoundingType` and
//      `BoundingType.SYMMETRIC` at 1540, for a value use at module level. The corpus has
//      `definition.secondBound is SecondDirectionBoundingType;` under
//      `if (definition.endBound != BoundingType.SYMMETRIC)` in a file at header 1174 (a copy of the
//      std's extrudeVertex); as a parameter type at a header below the cutoff it was not observed.
//      A first form of this check had a plain import of geometry.fs: `BoundingType` was then
//      "Enum used as parameter type must be exported" (check 11) and the condition got "Only
//      previously defined parameters allowed in comparisons." (check 02e); neither showed whether
//      `SecondDirectionBoundingType` is a known type here. This form exports the import (check 17d).
// OBSERVE: per line: colour, text; "Nonconforming" per feature.
// LINTER: as Onshape: no error; only infos for the std names that 1521 still has -- `SecondDirectionBoundingType`, as
//         a parameter type ([C]) and in a value use, `BoundingType.SYMMETRIC` in the condition ([B]) -- saying that
//         the Standard Library exported them at 1521 (data/std_name_history.json); no "Enum used as parameter type
//         must be exported" ([A]: `export import` of the declaring module, check 17d), no condition message.
// DECISION: a std name removed after the file's version is neither "Enum used as parameter type must be exported" nor
//           a condition failure (`std_name_existed`); the first form of this check, a plain import, is check 17b.

export const A = SecondDirectionBoundingType.BLIND;             // control (check 20d)
export const B = BoundingType.SYMMETRIC;                        // control (check 20d)

annotation { "Feature Type Name" : "ZZ chk20g" }
export const chk20g = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "End type" }
        definition.endBound is BoundingType;                    // [A]

        if (definition.endBound != BoundingType.SYMMETRIC)      // [B]
        {
            annotation { "Name" : "Second end type" }
            definition.secondBound is SecondDirectionBoundingType;   // [C]
        }
    }
    {
        println(definition.endBound);
    });
