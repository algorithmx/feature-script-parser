FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");

// CHECK 21c: run one skPoint call per regeneration, starting with CONTROL.
export enum Chk21cInput
{
    CONTROL,
    WRONG_ID_TYPE,
    MISSPELLED_POSITION,
    EXTRA_FIELD,
    MISSING_POSITION
}

annotation { "Feature Type Name" : "ZZ chk21c" }
export const chk21c = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Call to run", "Default" : Chk21cInput.CONTROL }
        definition.input is Chk21cInput;
    }
    {
        var sketch = newSketchOnPlane(context, id + "sketch", { "sketchPlane" : plane(vector(0, 0, 0) * meter, vector(0, 0, 1)) });
        println("PROBE 21c.start " ~ definition.input);
        if (definition.input == Chk21cInput.CONTROL)
            skPoint(sketch, "control", { "position" : vector(0, 0) * inch });
        else if (definition.input == Chk21cInput.WRONG_ID_TYPE)
            skPoint(sketch, 3, { "position" : vector(0, 0) * inch });
        else if (definition.input == Chk21cInput.MISSPELLED_POSITION)
            skPoint(sketch, "p2", { "posizion" : vector(1, 0) * inch });
        else if (definition.input == Chk21cInput.EXTRA_FIELD)
            skPoint(sketch, "p3", { "position" : vector(2, 0) * inch, "totallyUnrelated" : true });
        else if (definition.input == Chk21cInput.MISSING_POSITION)
            skPoint(sketch, "p4", { "construction" : true });
        skSolve(sketch);
        println("PROBE 21c.solved " ~ definition.input);
    });
