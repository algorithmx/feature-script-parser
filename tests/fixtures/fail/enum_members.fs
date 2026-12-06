// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/top-level.html (Enumeration declarations); library.html#EntityType
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
enum Color { RED, GREEN }

export function g()
{
    var a = Color.BLUE;
    var b = EntityType.SURFACE;
    var c = "PURPLE" as Color;
    return [a, b, c];
}

// Expected diagnostics (rule @ line), derived from the cited documentation:
// expect: unknown-enum-member @ 10
// expect: unknown-enum-member @ 11
// expect: invalid-enum-cast @ 12
