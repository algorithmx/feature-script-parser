// fixture: Onshape-confirmed (FS 3132), onshape-cases 19, 20, 45
// source: https://cad.onshape.com/FsDoc/exceptions.html (shows `throw;`), https://cad.onshape.com/FsDoc/top-level.html (Predicates example: `for (element in y)`)
// Both documented forms are rejected or flagged by Onshape FeatureScript 3132:
//   `throw;` -> red "Expected expression after throw" (cases 19, 20)
//   `for (element in y)` without `var` -> yellow "Variable element not found or is not a variable." (case 45)
// expect: for-in-undeclared-variable @ 29
// expect: throw-without-value @ 20
// An unused exception variable is "set but not used", at `try` (check 28b).
// expect: unused-variable @ 14
FeatureScript 2960;

export function rethrow(f)
{
    try
    {
        f();
    }
    catch (e)
    {
        throw;
    }
}

export predicate canBeUsed(x, y)
{
    x is number;
    if (y is array)
    {
        for (element in y)
        {
            element is number;
        }
    }
}
