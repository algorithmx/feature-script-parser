// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/syntax.html ; tokens.html
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
export function a()
{
    var x = (1 + ;
    return x;
}

export function b()
{
    var y = 1;
    y++;
    return y;
}

export function c(
{
    return 2;
}

// Expected diagnostics (rule @ line), derived from the cited documentation:
// expect: syntax-error @ 8
// expect: increment-operator @ 15
// expect: syntax-error @ 15
// expect: syntax-error @ 20
