// fixture: Onshape-confirmed (FS 3132), onshape-cases 33 (yellow "Invalid enum access" x2, `Type error: value "PURPLE" cannot be enum ...`)
// source: https://cad.onshape.com/FsDoc/top-level.html (Enumeration declarations); library.html#EntityType
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
enum C33Color { RED, GREEN }

export function g()
{
    var a = C33Color.BLUE;
    var b = EntityType.SURFACE;
    var c = "PURPLE" as C33Color;
    return [a, b, c];
}

// Expected diagnostics (rule @ line), derived from the cited documentation and calibrated against Onshape FS 3132 where noted:
// expect: unknown-enum-member @ 10
// expect: unknown-enum-member @ 11
// expect: invalid-enum-cast @ 12
