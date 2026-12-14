// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/uispec.html (Lookup tables; Conditional visibility; Feature parameters) ; https://cad.onshape.com/FsDoc/modules.html (export)
// Precondition forms of the documentation. A lookup table node without "displayName" and a
// precondition statement that is not a parameter form are Onshape-confirmed since (checks 23b [F2]
// "Lookup table missing metadata" and 02b "Unexpected expression type (...)": yellow, feature
// hidden, so errors here); the kind name for an arithmetic expression is by analogy (02b observed
// "string" and "box reference"). A visibility condition on a length parameter was still not probed
// (info). The fourth form is an unused non-exported function (Onshape: "Unused declaration", check 26).
// expect: lookup-table-form @ 17
// expect: precondition-analysis-failed @ 25
// expect: precondition-condition-form @ 34
// expect: precondition-unrecognized-statement @ 40
// expect: unused-declaration @ 19
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");

const SIZES = { "name" : "size", "entries" : { "Small" : 1 * meter } };

function neverCalled() returns number
{
    return 1;
}

annotation { "Feature Type Name" : "Doc forms" }
export const docForms = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Size", "Lookup Table" : SIZES }
        definition.size is LookupTablePath;

        annotation { "Name" : "Len" }
        isLength(definition.len, LENGTH_BOUNDS);

        if (definition.len > 1 * meter)
        {
            annotation { "Name" : "Flag" }
            definition.flag is boolean;
        }

        definition.len + 1;
    }
    {
    });

// The same statement cannot be computed either: `definition.len` is a length (the `isLength` specification above), so
// adding a bare number to it fails (refactor phase 2: a feature parameter is what its
// precondition established, inside the precondition too).
// expect: unit-dimension-mismatch @ 40
