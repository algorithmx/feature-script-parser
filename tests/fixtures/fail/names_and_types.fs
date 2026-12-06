// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/type-tags.html ; imports.html ; top-level.html (Type declarations); syntax.html
// onshape: calibrated against FS 3132, onshape-cases 42: only [D] (`@internalThing;` -> red "mismatched input ';' expecting '('") verified; the parse error masked [A]-[C] (unverified)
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

// Expected diagnostics (rule @ line), derived from the cited documentation and calibrated against Onshape FS 3132 where noted:
// expect: builtin-identifier @ 16
// expect: builtin-without-call @ 16
// expect: pipe-callee-not-identifier @ 17
// expect: predicate-side-effect @ 23
// expect: type-without-typecheck @ 9
// expect: unknown-namespace @ 14
// expect: unknown-std-symbol @ 15
// expect: unknown-type @ 13
