// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/uispec.html (Feature parameters, Booleans, Strings, Enums, Conditional visibility)
// onshape: calibrated against FS 3132, onshape-cases 39: boolean default, unexported enum, condition reference confirmed; 39 [C] [E] [F] [G] have no Onshape marker
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
enum Hidden { A, B }

annotation { "Feature Type Name" : "Params" }
export const f = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag", "Default" : "yes" }
        definition.flag is boolean;
        annotation { "Name" : "Choice" }
        definition.choice is Hidden;
        annotation { "Name" : "Flag again" }
        definition.flag is boolean;
        if (definition.later)
        {
            annotation { "Name" : "Text", "Default" : 3 }
            definition.text is string;
        }
        annotation { "Name" : "Later" }
        definition.later is boolean;
    }
    {
        println(definition.flag ~ definition.choice ~ definition.text ~ definition.missing);
    }, { "flag" : false, "nope" : 1 });

// Expected diagnostics (rule @ line), derived from the cited documentation and calibrated against Onshape FS 3132 where noted:
// expect: condition-references-unspecified-parameter @ 19
// expect: duplicate-parameter @ 18
// expect: enum-parameter-not-exported @ 16
// expect: parameter-default-type @ 13
// expect: parameter-default-type @ 21
// expect: precondition-analysis-failed @ 10
// expect: undeclared-definition-parameter @ 28
// expect: undeclared-definition-parameter @ 29
