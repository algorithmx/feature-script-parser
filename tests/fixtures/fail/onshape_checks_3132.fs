// fixture: Onshape-confirmed (FS 3132), corpus onshape-checks 11, 15
// source: https://cad.onshape.com/FsDoc/top-level.html (Enumeration declarations; Overload resolution) ; type-tags.html (Maps; type tags) ; variables.html (Map). Written for this repo.
// Onshape 3132 markers: yellow "Invalid enum access: BoundingType.SYMMETRIC", yellow "Variable
// SecondDirectionBoundingType not found.", yellow "Function clusterVertexQueries with 3 argument(s)
// not found", yellow "Expected type declaration vector.", red "Cannot use flip as map key because
// there is a variable or constant with that name.  Use (flip) or 'flip' to disambiguate.".
FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");

export function removedMember() { return BoundingType.SYMMETRIC; }
export function removedEnum() { return SecondDirectionBoundingType.BLIND; }
export function removedOverload(context is Context) { return clusterVertexQueries(context, qNothing(), 1); }
export function lowercaseType() { var v is vector = vector(0, 1); return v; }
export function stdFunctionKey() { return { "label" : 1, flip : false }; }
// expect: unknown-enum-member @ 10
// expect: unknown-identifier @ 11
// expect: call-arity @ 12
// expect: expected-type-declaration @ 13
// expect: map-key-shadows-variable @ 14
