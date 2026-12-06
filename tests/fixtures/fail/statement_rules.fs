// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/syntax.html (Statement types); variables.html (Maps)
// onshape: calibrated against FS 3132, onshape-cases 30: [C] "no viable alternative at input 'i)'" and [F] assignment in condition confirmed (red); [B] [D] [E] no Onshape marker
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
export function g(x is number)
{
    if (x)
    {
        println("no implicit boolean");
    }
    x + 1;
    for (var i = 0; i < 3; i)
    {
        println(i);
    }
    var one = 1;
    var m = { one : 1, "k" : 2, "k" : 3 };
    while (x = 2)
    {
        break;
    }
    return m;
}

// Expected diagnostics (rule @ line), derived from the cited documentation and calibrated against Onshape FS 3132 where noted:
// expect: assignment-in-expression @ 20
// expect: duplicate-map-key @ 19
// expect: expression-statement-no-effect @ 13
// expect: for-increment-form @ 14
// expect: map-key-shadows-variable @ 19
// expect: non-boolean-condition @ 9
