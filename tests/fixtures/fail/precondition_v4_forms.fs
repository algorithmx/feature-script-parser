// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/uispec.html (Conditional visibility; Feature parameters) ; syntax.html (Function call expressions: "x->f(y, z) is equivalent to f(x, y, z)"). Written for this repo.
// A parameter spec written with `->` is the same call; a visibility condition on a parameter
// whose enum type cannot be resolved (here: from an unresolved import) is not reported as a
// non-enum comparison; a condition comparing a string parameter still is (info).
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
import(path : "6a6a6a6a6a6a6a6a6a6a6a6a", version : "7b7b7b7b7b7b7b7b7b7b7b7b");

annotation { "Feature Type Name" : "Forms" }
export const forms = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Depth" }
        definition.depth->isLength(LENGTH_BOUNDS);
        annotation { "Name" : "Mode" }
        definition.mode is ImportedMode;
        if (definition.mode == ImportedMode.DEEP)
        {
            annotation { "Name" : "Count" }
            definition.count->isInteger(POSITIVE_COUNT_BOUNDS);
        }
        annotation { "Name" : "Label" }
        definition.label is string;
        if (definition.label == "x")
        {
            annotation { "Name" : "Flag" }
            definition.flag is boolean;
        }
    }
    {
        println(definition.depth + definition.count * meter);
    });

// expect: unresolved-import @ 8
// expect: precondition-condition-form @ 25
