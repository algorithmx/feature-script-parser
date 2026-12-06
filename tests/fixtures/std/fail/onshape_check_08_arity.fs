// fixture: Onshape-confirmed (FS 3132), corpus onshape-checks 08
// source: https://cad.onshape.com/FsDoc/library.html (getCurrentVersion is not documented; its signature is read from the std source as runtime/index data). Written for this repo.
// Onshape 3132: no marker on ErrorStringEnum, FeatureScriptVersionNumber, TOLERANCE or
// makeQuery (all resolve); yellow "Function getCurrentVersion with 2 argument(s) not found"
// on the undocumented function called with two arguments, which throws at runtime.
FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");

export function stdNames() returns array
{
    return [ErrorStringEnum.POINTS_COINCIDENT, FeatureScriptVersionNumber.V1998_HELIX_UI_UPGRADE, TOLERANCE.zeroLength];
}

export function versionTwice(context is Context)
{
    return getCurrentVersion(context, 2);
}
// expect: call-arity @ 16
