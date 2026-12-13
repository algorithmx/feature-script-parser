// fixture: doc-derived (ORCA A1 regeneration failure)
// source: https://cad.onshape.com/FsDoc/library.html#vector-number-number-number
FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

export function badOrigins(y0 is ValueWithUnits, z0 is ValueWithUnits)
{
    const a = vector(0, y0, 0);
    const b = [0, 0, z0] as Vector;
    return [a, b];
}

// expect: mixed-unit-vector @ 8
// expect: mixed-unit-vector @ 9
