// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/syntax.html (Statement types); variables.html (Maps)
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

// Expected diagnostics (rule @ line), derived from the cited documentation:
// expect: non-boolean-condition @ 8
// expect: expression-statement-no-effect @ 12
// expect: for-increment-form @ 13
// expect: unused-variable @ 17
// expect: map-key-shadows-variable @ 18
// expect: duplicate-map-key @ 18
// expect: assignment-in-expression @ 19
