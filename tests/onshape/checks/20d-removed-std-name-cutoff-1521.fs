FeatureScript 1521;
import(path : "onshape/std/geometry.fs", version : "1521.0");

// CHECK 20d (header 1521): the two std names of 20c at the LAST version that still has them.
// WHY: companion of 20c (Searched on 2026-12-07 by header alone over the real std versions (tools/onshape/std_versions.txt): 1420, 1483, 1521 clean; 1540, 1560, 1746, 2105, 2960 flagged.)
// LINTER: only infos for the two names (`unknown-identifier`, `unknown-enum-member`), saying that the Standard
//         Library exported them at 1521; no error, as Onshape.
// DECISION: see check 20c.

export const A = SecondDirectionBoundingType.BLIND;
export const B = BoundingType.SYMMETRIC;
