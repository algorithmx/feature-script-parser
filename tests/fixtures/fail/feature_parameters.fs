// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/uispec.html (Feature parameters, Booleans, Strings, Enums, Conditional visibility)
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

// Expected diagnostics (rule @ line), derived from the cited documentation:
// expect: parameter-default-type @ 12
// expect: enum-parameter-not-exported @ 15
// expect: duplicate-parameter @ 17
// expect: condition-references-unspecified-parameter @ 18
// expect: parameter-default-type @ 20
// expect: undeclared-definition-parameter @ 27
// expect: undeclared-definition-parameter @ 28
