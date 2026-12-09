// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/syntax.html ; tokens.html
// onshape: calibrated against FS 3132, check 52 (postfix ++ is refused)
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
// note: `y++` (line 16) is an error: Onshape 3132 refuses postfix ++/-- with "Autoincrement operators
// (++ and --) are not allowed" (check 52). The linter desugars it to `y += 1`, so that the tree stays whole.
// expect: increment-operator @ 16
// expect: syntax-error @ 9
// expect: syntax-error @ 21
