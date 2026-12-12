// fixture: Onshape-confirmed (FS 3132), onshape-cases 08 [B], 38 [F], checks 16b [A], 16g [I], 20e, 23, 23c [F]
// source: https://cad.onshape.com/FsDoc/uispec.html (Feature annotations, Defining a feature dialog, Feature parameters, Queries, Arrays, Lookup tables)
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

annotation { "Feature Type Description" : "Missing Feature Type Name" }
export const missingTypeName = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {});

annotation { "Feature Type Name" : "Plain function" }
export const badInitializer = function(context is Context, id is Id, definition is map)
    precondition {}
    {};

annotation { "Feature Type Name" : "Parameter forms" }
export const badParameterForms = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Len" }
        isLength(definition.len, 5);

        annotation { "Name" : "Num" }
        definition.num is number;

        annotation { "Name" : "Vec" }
        definition.vec is Vector;

        annotation { "Name" : "Edges" }
        definition.edges is Query;

        annotation { "Name" : "Size" }
        definition.size is LookupTablePath;

        annotation { "Name" : "Orphan", "Item name" : "orphan" }
        definition.orphan is array;

        annotation { "Name" : "Groups", "Item name" : "group" }
        definition.groups is array;
        for (var group in definition.groups)
        {
            annotation { "Name" : "Inner", "Item name" : "inner" }
            group.inner is array;
            for (var inner in group.inner)
            {
                annotation { "Name" : "Flag" }
                inner.flag is boolean;
            }
        }
    }
    {
        println(definition);
    });

// Expected diagnostics (rule @ line), calibrated against Onshape FS 3132:
// expect: feature-missing-type-name @ 8
// expect: feature-initializer @ 13
// expect: precondition-analysis-failed @ 18
// expect: bound-spec-bounds-not-map @ 22
// expect: bound-spec-shape @ 22
// expect: parameter-unrecognized-type @ 25
// expect: parameter-non-enum-type @ 28
// expect: query-parameter-missing-filter @ 30
// expect: lookup-table-missing-annotation @ 33
// expect: array-parameter-without-loop @ 37
// expect: array-parameter-nested @ 44
// expect: array-parameter-nested @ 45
// ignore: unused-variable
