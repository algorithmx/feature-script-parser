// fixture: Onshape-confirmed (FS 3132), onshape-cases 05
// source: https://cad.onshape.com/FsDoc/annotations.html (annotation values do not have access to function local variables)
// annotations.html says annotation values cannot see function locals, but Onshape 3132
// accepts this with no marker and both labels work (case 05). annotation-local-variable
// is therefore allow-by-default (enable it in .fslint.json for the doc-strict reading).
// expect: none
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
export predicate namedLength(definition is map, label is string)
{
    annotation { "Name" : label }
    isLength(definition.len, LENGTH_BOUNDS);
}

