// fixture: Onshape-confirmed (FS 3132), onshape-cases 40 [A] [B], 08 (Missing export / must have three arguments / Unused declaration), check 40b (the signature is checked only with a "Feature Type Name"; three arguments with another constraint: a warning at the argument)
// source: https://cad.onshape.com/FsDoc/uispec.html (Feature type definition); feature-types.html
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
annotation { "Feature Type Name" : "Not exported" }
const f = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        println(definition.flag);
    });

annotation { "Feature Type Name" : "No id" }
export const g = defineFeature(function(context is Context, definition is map)
    precondition
    {
    }
    {
        println(definition);
    });

// Without the key nothing is checked (check 40b [N]; the std's moveFace.fs has such a feature).
export const h = defineFeature(function(context is Context, definition is map)
    precondition
    {
        var helper = 2;
    }
    {
        println(definition);
    });

// Three arguments, another constraint: a warning at the argument (check 40b [A]).
annotation { "Feature Type Name" : "Untyped definition" }
export const k = defineFeature(function(context is Context, id is Id, definition)
    precondition
    {
    }
    {
        println(definition);
    });

// Expected diagnostics (rule @ line), derived from the cited documentation and calibrated against Onshape FS 3132 where noted:
// expect: feature-not-exported @ 7
// expect: feature-signature @ 18
// expect: feature-signature @ 38
// ignore: unused-declaration
// ignore: unused-variable
