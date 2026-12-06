// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/type-tags.html ; imports.html ; top-level.html (Type declarations); syntax.html
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
Std::import(path : "onshape/std/common.fs", version : "2960.0");

export type Untyped;

export function g(v)
{
    var a is NoSuchType = v;
    var b = Missing::thing();
    var c = Std::noSuchStdFunction();
    var d = @internalThing;
    var e = v->(println)();
    return [a, b, c, d, e];
}

export predicate p(v)
{
    v = 1;
}

// Expected diagnostics (rule @ line), derived from the cited documentation:
// expect: type-without-typecheck @ 8
// expect: unknown-type @ 12
// expect: unknown-namespace @ 13
// expect: unknown-std-symbol @ 14
// expect: builtin-identifier @ 15
// expect: pipe-callee-not-identifier @ 16
// expect: predicate-side-effect @ 22
