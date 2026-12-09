FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");

// ZZ SCRATCH TAB: the second tab of checks 46, 46b, 46c, 46d and 46e (a resolved import of another tab). Its name is
// the element id, so the linter resolves `import(path : "496837450ae53b0b1f5abc67", ...)`: not a check file, never run
// as one.
// Committed to the verification document for those checks on 2026-12-08 and deleted there after them.

export const scratchPlain = 7;
export const scratchText = "from Feature Studio 2";
export function scratchFunction(x is number) returns number
{
    return x + 1;
}
export predicate scratchPredicate(value)
{
    value is number;
}
export enum ScratchEnum
{
    annotation { "Name" : "Alpha" }
    ALPHA,
    annotation { "Name" : "Beta" }
    BETA
}
const scratchHidden = 1;
