// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/library.html#LengthBoundSpec , #Vector ; typechecks run in the interpreter against the std copy
// expect: none
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");

export const MY_BOUNDS = { (inch) : [0, 1, 100], (millimeter) : 25 } as LengthBoundSpec;
export const MY_COUNT = { (unitless) : [1, 2, 10] } as IntegerBoundSpec;
export const MY_VECTOR = [1, 2, 3] as Vector;
