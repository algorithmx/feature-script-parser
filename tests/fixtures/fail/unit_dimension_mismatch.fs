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
    // A `Vector` beside a scalar: `vector.fs` declares `operator+` and `operator-` for two `Vector`.
    const e = vector(1, 2, 3) * millimeter + 5 * millimeter;
    const f = WORLD_ORIGIN - 1;
    var g = vector(1, 2, 3) * millimeter;
    g -= 5 * millimeter;
    return [a, b, c, d, e, f, g];
}

// expect: unit-dimension-mismatch @ 8
// expect: unit-dimension-mismatch @ 9
// expect: unit-dimension-mismatch @ 10
// expect: unit-dimension-mismatch @ 12
// expect: unit-dimension-mismatch @ 14
// expect: unit-dimension-mismatch @ 15
// expect: unit-dimension-mismatch @ 17
