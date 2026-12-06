// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/variables.html (Statement blocks, Variable declarations)
// onshape: calibrated against FS 3132, onshape-cases 28, 09: redeclare / use-before / assign-to-constant / unknown identifier / "set but not used" (info) confirmed; unreachable code has no Onshape marker (info)
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
export function g(p)
{
    var a = 1;
    var a = 2;
    const c = 3;
    c = 4;
    println(b);
    var b = 5;
    var unused = 6;
    println(undefinedThing + a + p);
    return;
    println("never");
}

// Expected diagnostics (rule @ line), derived from the cited documentation and calibrated against Onshape FS 3132 where noted:
// expect: assign-to-constant @ 12
// expect: redeclared-variable @ 10
// expect: unknown-identifier @ 16
// expect: unreachable-code @ 18
// expect: unused-variable @ 11
// expect: unused-variable @ 14
// expect: unused-variable @ 15
// expect: use-before-declaration @ 13
