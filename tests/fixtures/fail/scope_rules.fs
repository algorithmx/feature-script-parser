// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/variables.html (Statement blocks, Variable declarations)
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

// Expected diagnostics (rule @ line), derived from the cited documentation:
// expect: redeclared-variable @ 9
// expect: unused-variable @ 10
// expect: assign-to-constant @ 11
// expect: use-before-declaration @ 12
// expect: unused-variable @ 13
// expect: unused-variable @ 14
// expect: unknown-identifier @ 15
// expect: unreachable-code @ 17
