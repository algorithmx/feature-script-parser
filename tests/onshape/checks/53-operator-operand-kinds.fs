FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");

// CHECK 53: `+` and `-` between values no declared overload takes: a quantity and a bare number
//           (the compound form too, as in `onshape/std/decalUtils.fs` 234 and 236), and a vector
//           and a quantity or a bare number.
// WHY: `units.fs` declares `operator+(ValueWithUnits, ValueWithUnits)` and `vector.fs`
//      `operator+(Vector, Vector)`, and nothing for a quantity with a number or a vector with a
//      scalar. A bare number added to a quantity throws at regeneration ("Can not add number and
//      ValueWithUnits (map).", ORCA A1), but what the editor marks for these forms was never
//      observed, and neither was the answer for a vector with a scalar.
// OBSERVE: per line: colour, text. Whether a top-level constant is evaluated while the studio
//          compiles: its notice would be the runtime one, read with no commit.
// LINTER: `unit-dimension-mismatch` on the ten lines under test: [A] [B] [F] [G] [H], a bare
//         number with a quantity, and [C] [D] [I] [J] [K], a `Vector` with a scalar. The controls
//         [E] [L] [M] [N] are clean.
// DECISION: Onshape marks none of the lines (parser 3149, 2026-12-13) and evaluates no top-level
//           constant while it compiles: each finding is beyond Onshape static, a runtime contract.
//           The runtime failure is recorded once, for a bare number added to a quantity (ORCA A1).
//           For a `Vector` with a scalar it rests on the library's declarations alone: a finding
//           of the linter's own, to withdraw if regeneration ever accepts such a sum.

export const zzTopQuantityPlusNumber = 30 * degree + 2 * PI;                  // [A]
export const zzTopNumberPlusQuantity = 2 * PI + 30 * degree;                  // [B]
export const zzTopVectorPlusQuantity = vector(1, 2, 3) * meter + 10 * millimeter;   // [C]
export const zzTopVectorPlusNumber = vector(1, 2, 3) + 1;                     // [D]
export const zzTopControl = 30 * degree + 2 * PI * radian;                    // [E]

export function zzCompound()
{
    var theta = atan2(dot(vector(0, 1, 0), vector(1, 0, 0)), dot(vector(1, 0, 0), vector(1, 0, 0)));
    // The shape of `decalUtils.fs` 232-237: each statement runs in its own branch.
    if (0.0 <= 0.0 && theta < 0.0) {
        theta += 2 * PI;                                                       // [F]
    } else if (1.0 >= 1.0 && theta > 0.0) {
        theta -= 2 * PI;                                                       // [G]
    }
    return theta;
}

export function zzInline()
{
    const a = atan2(1, 1) + 2 * PI;                                            // [H]
    const b = vector(1, 2, 3) * meter + 10 * millimeter;                       // [I]
    const c = 10 * millimeter + vector(1, 2, 3) * meter;                       // [J]
    const d = vector(1, 2, 3) - 10 * millimeter;                               // [K]
    const e = vector(1, 2, 3) * meter + vector(0, 0, 1) * meter;               // [L]
    const f = 30 * degree + 2 * PI * radian;                                   // [M]
    const g = atan2(1, 1) < 0.0;                                               // [N]
    return [a, b, c, d, e, f, g];
}
