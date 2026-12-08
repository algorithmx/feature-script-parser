FeatureScript 1540;
import(path : "onshape/std/geometry.fs", version : "1540.0");

// CHECK 20c (header 1540): two std names removed by 1540, at the FIRST version that flags them.
// WHY: check 11 flagged `SecondDirectionBoundingType` and `BoundingType.SYMMETRIC` at 3132 and check 11b accepted them at 1420; the cutoff in between was not known. Searched on 2026-12-07 by header alone over the real std versions (tools/onshape/std_versions.txt): 1420, 1483, 1521 clean; 1540, 1560, 1746, 2105, 2960 flagged. The companion at 1521 is 20d.
// LINTER: the same, as errors (Onshape's red at module level): `unknown-identifier` "Variable
//         SecondDirectionBoundingType not found." and `unknown-enum-member` "Invalid enum access:
//         BoundingType.SYMMETRIC".
// DECISION: the std removed both at 1540 (data/std_name_history.json has them to 1521): they are reported at 1540 as
//           at 3132.

export const A = SecondDirectionBoundingType.BLIND;
export const B = BoundingType.SYMMETRIC;
