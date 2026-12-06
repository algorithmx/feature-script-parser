// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/annotations.html (annotation values do not have access to function local variables)
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
export predicate namedLength(definition is map, label is string)
{
    annotation { "Name" : label }
    isLength(definition.len, LENGTH_BOUNDS);
}

// Expected diagnostics (rule @ line), derived from the cited documentation:
// expect: annotation-local-variable @ 8
