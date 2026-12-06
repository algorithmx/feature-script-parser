// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/syntax.html ; tokens.html
// onshape: calibrated against FS 3132, onshape-cases 21 [M] [N] (postfix ++ accepted)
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

// Expected diagnostics (rule @ line), derived from the cited documentation and calibrated against Onshape FS 3132 where noted:
// note: `y++` (line 15) is not a syntax error: Onshape 3132 accepts postfix ++/-- (onshape-cases 21 [M], [N]),
// so the linter desugars it to `y += 1` and reports increment-operator as info.
// expect: increment-operator @ 16
// expect: syntax-error @ 9
// expect: syntax-error @ 21
