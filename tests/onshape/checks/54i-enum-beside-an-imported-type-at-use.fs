FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");

// CHECK 54i: an enum beside an imported type, and what Onshape says where the name is used.
// WHY: the fixture `tests/fixtures/fail/enum_members.fs` had `enum Color` beside the type `Color`
//      of `common.fs`, on record as two yellow "Invalid enum access" alone; Onshape now marks the
//      declaration a duplicate. What it says at the uses of a name declared twice was never observed.
// OBSERVE: per line: colour, text.
// LINTER: `duplicate-imported-top-level` (error) and `unused-declaration` (warning) on the
//         `enum Color` line (a declaration that duplicates an import is unused to Onshape, check
//         54a); `unknown-enum-member` (warning) on the `EntityType.SURFACE` line alone. With the
//         import in place of the enum, `Color` is the type: `Color.BLUE` is no enum access and the
//         cast is no enum cast (the linter checks a member access of a type name nowhere).
// DECISION: red "Duplicate top level symbol name 'Color'" and yellow "Unused declaration: Color" on
//           the `enum Color` line (parser 3149, 2026-12-21). At the uses Onshape adds notices the
//           linter does not report: yellow "Multiple declarations for Color.", "Expected constant or
//           enum: Color" and "Variable Color not found." on the `Color.BLUE` line, and yellow
//           "Multiple different type declarations for Color." on the cast line. They stand in
//           `results.json`, not implemented. The fixture names its enum `C33Color` again.

enum Color { RED, GREEN }

export function g()
{
    var a = Color.BLUE;
    var b = EntityType.SURFACE;
    var c = "PURPLE" as Color;
    return [a, b, c];
}
