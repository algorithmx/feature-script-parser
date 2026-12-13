// fixture: doc-derived (units.fs operator+ / vector.fs operator+)
// source: https://cad.onshape.com/FsDoc/library.html#module-units.fs
FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

export function badAdds(len is ValueWithUnits)
{
    const a = 0 + len;
    const b = 1 * millimeter + 2 * degree;
    const c = vector(0, 0, 1) + vector(1, 2, 3) * millimeter;
    var d is ValueWithUnits = 0 * millimeter;
    d += 5;
    return [a, b, c, d];
}

// expect: unit-dimension-mismatch @ 8
// expect: unit-dimension-mismatch @ 9
// expect: unit-dimension-mismatch @ 10
// expect: unit-dimension-mismatch @ 12
