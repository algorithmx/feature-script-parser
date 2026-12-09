FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 14b: regenerate check 14 with a Plane accepted by newSketchOnPlane.
annotation { "Feature Type Name" : "ZZ chk14b" }
export const chk14b = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        var sketch = newSketchOnPlane(context, id + "sketch", { "sketchPlane" : plane(vector(0, 0, 0) * meter, vector(0, 0, 1)) });
        skLineSegment(sketch, "a", { "start" : vector(0, 0) * inch, "end" : vector(1, 0) * inch });
        skLineSegment(sketch, "b", { "start" : vector(1.2, 0.1) * inch, "end" : vector(2, 1) * inch });
        skConstraint(sketch, "joint", { "constraintType" : ConstraintType.COINCIDENT, "localFirst" : "a.end", "localSecond" : "b.start" });   // [A]
        skConstraint(sketch, "len", { "constraintType" : ConstraintType.LENGTH, "localFirst" : "a", "length" : 1 * inch });                    // [B]
        skSolve(sketch);
        println("PROBE 14b.sketch solved");
    });
