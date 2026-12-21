FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 54l: an enum beside an imported enum: whose members are seen at a use.
// WHY: with `enum BodyType` beside the std enum `BodyType`, a member access may read the local
//      enum or the import. The linter read the local one; what Onshape reads was never observed.
// OBSERVE: per line: colour, text.
// LINTER: `duplicate-imported-top-level` (error) and `unused-declaration` (warning) on the
//         declaration line; `unknown-enum-member` (error at module level, "Invalid enum access:
//         BodyType.LOCAL_ONLY") at each access to the local enum's member, nothing for a member
//         of the import: the members are the import's.
// DECISION: Onshape reads the import (parser 3149, 2026-12-21): `BodyType.SOLID` is valid and
//           each `BodyType.LOCAL_ONLY` is red "Invalid enum access: BodyType.LOCAL_ONLY", as the
//           linter reports. Onshape adds a red "Multiple declarations for BodyType." at every
//           access, of either member: the use-site notice of a colliding name (checks 54i, 54j),
//           not implemented.

enum BodyType { LOCAL_ONLY }

export const zzSolid = BodyType.SOLID;                          // [A] a member of the import
export const zzLocal = BodyType.LOCAL_ONLY;                      // [B] a member of the local enum
export const zzBoth = BodyType.SOLID == BodyType.LOCAL_ONLY;     // [C] both in one line
