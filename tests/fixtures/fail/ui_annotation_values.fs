// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/uispec.html (Feature parameters, UIHints, Lookup tables, Conditional visibility)
// onshape: calibrated against FS 3132, onshape-cases 41, 06, 07 and check 23d: "Lookup table expression is not an identifier", "No matching predicate declaration for println", precondition analysis failed; "Can not convert OPPOSITE_DIRECTON to UIHint" stands on the specification line (23d [J] [K]); non-string "Name" (41 [A]) has no Onshape marker (info)
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
annotation { "Feature Type Name" : "Annotation values" }
export const f = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : 3 }
        definition.a is boolean;
        annotation { "Name" : "Flip", "UIHint" : "OPPOSITE_DIRECTON" }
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

// Expected diagnostics (rule @ line), derived from the cited documentation and calibrated against Onshape FS 3132 where noted:
// expect: annotation-value-type @ 11
// expect: lookup-table-not-identifier @ 15
// expect: precondition-analysis-failed @ 8
// expect: precondition-no-matching-predicate @ 17
// expect: precondition-no-matching-predicate @ 22
// expect: uihint-form @ 14
