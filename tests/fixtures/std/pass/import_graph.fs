// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/imports.html ; library.html (signatures). Requires the std-library copy (visibility only).
// expect: none
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");

// ErrorStringEnum and FeatureScriptVersionNumber are exported by the library (through
// common.fs's `export import` chain) but not in library.html: visible, not reported.
export function check(context is Context, faces is Query)
{
    if (!isAtVersionOrLater(context, FeatureScriptVersionNumber.V1998_HELIX_UI_UPGRADE))
    {
        // regenError(ErrorStringEnum, array) is an overload present in the library.
        throw regenError(ErrorStringEnum.REGEN_ERROR, ["faces"]);
    }
    return evaluateQuery(context, faces);
}
