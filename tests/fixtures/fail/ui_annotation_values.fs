// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/uispec.html (Feature parameters, UIHints, Lookup tables, Conditional visibility)
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
annotation { "Feature Type Name" : "Annotation values" }
export const f = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : 3 }
        definition.a is boolean;
        annotation { "Name" : "Flip", "UIHint" : "OPPOSITE_DIRECTION" }
        definition.flip is boolean;
        annotation { "Name" : "Table", "Lookup Table" : { "name" : "x" } }
        definition.t is LookupTablePath;
        if (isSomething(definition.a))
        {
            annotation { "Name" : "B" }
            definition.b is boolean;
        }
        println("not a parameter");
    }
    {
        println(definition.a ~ definition.flip ~ definition.t ~ definition.b);
    });

function isSomething(x) { return x == true; }

// Expected diagnostics (rule @ line), derived from the cited documentation:
// expect: annotation-value-type @ 10
// expect: uihint-form @ 12
// expect: lookup-table-form @ 14
// expect: lookup-table-form @ 14
// expect: precondition-condition-form @ 16
// expect: precondition-unrecognized-statement @ 21
