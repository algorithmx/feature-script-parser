// fixture: Onshape-confirmed (FS 3132), onshape-cases 40 [A] [B], 08 (Missing export / must have three arguments / Unused declaration)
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

export const g = defineFeature(function(context is Context, definition is map)
    {
        println(definition);
    });

// Expected diagnostics (rule @ line), derived from the cited documentation and calibrated against Onshape FS 3132 where noted:
// expect: feature-not-exported @ 7
// expect: feature-signature @ 17
// expect: unused-declaration @ 7
// ignore: unused-private-symbol
