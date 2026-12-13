// fixture: doc-derived (legal FeatureScript unit and vector arithmetic)
// source: https://cad.onshape.com/FsDoc/library.html#module-units.fs
// expect: none
FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

export function goodVectors(y0 is ValueWithUnits, z0 is ValueWithUnits, offset is Vector)
{
    const a = vector(0 * millimeter, y0, 0 * millimeter);
    const b = vector(0 * millimeter, 0 * millimeter, z0);
    const c = vector(0, -8.5) * millimeter;
    const d = vector(0, 0, 1);
    const e = a + offset;
    const f = 1 * millimeter + 2 * meter;
    const g = c + vector(1, 2) * inch;
    return [a, b, c, d, e, f, g];
}
