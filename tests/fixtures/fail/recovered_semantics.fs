// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/syntax.html ; uispec.html (Quantities) ; library.html#LengthBoundSpec
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
export function broken()
{
    var x = (1 + ;
    return undefinedName;
}

export const BAD = { (degree) : [0, 1, 2] } as LengthBoundSpec;

export function usesLater()
{
    return laterHelper();
}

function laterHelper( { return 1; }

// Expected diagnostics (rule @ line), derived from the cited documentation and calibrated against Onshape FS 3132 where noted:
// expect: bound-spec-unit-dimension @ 12
// expect: syntax-error @ 8
// expect: syntax-error @ 19
// With the std copy, the interpreter-run typecheck agrees:
