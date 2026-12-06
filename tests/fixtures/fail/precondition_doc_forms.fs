// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/uispec.html (Lookup tables; Conditional visibility; Feature parameters) ; https://cad.onshape.com/FsDoc/modules.html (export)
// Doc-strict precondition forms that Onshape 3132 was not probed on (unverified against
// Onshape): a lookup table node without "displayName", a visibility condition on a
// length parameter, a precondition statement that is not a parameter form, and an
// unused non-exported function.
// expect: lookup-table-form @ 14
// expect: precondition-condition-form @ 31
// expect: precondition-unrecognized-statement @ 37
// expect: unused-private-symbol @ 16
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
