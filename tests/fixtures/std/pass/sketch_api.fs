// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/library.html#newSketchOnPlane-Context-Id-map ; #skLineSegment-Sketch-string-map ; #skCircle-Sketch-string-map ; #skConstraint-Sketch-string-map ; #skSolve-Sketch ; #ConstraintType (signatures, definition tables). Written for this repo; needs the std copy (skConstraint's localFirst/localSecond are read by the std source, basis std-source).
// expect: none
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");

annotation { "Feature Type Name" : "Sketch API" }
export const sketchApi = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Radius" }
        isLength(definition.radius, LENGTH_BOUNDS);
    }
    {
        var sketch = newSketchOnPlane(context, id + "sketch", { "sketchPlane" : plane(vector(0, 0, 0) * meter, vector(0, 0, 1)) });
        skLineSegment(sketch, "line1", { "start" : vector(0, 0) * inch, "end" : vector(1, 0) * inch });
        skLineSegment(sketch, "line2", { "start" : vector(1, 0) * inch, "end" : vector(1, 1) * inch, "construction" : true });
        skCircle(sketch, "circle1", { "center" : vector(2, 2) * inch, "radius" : definition.radius });
        skConstraint(sketch, "perp", { "constraintType" : ConstraintType.PERPENDICULAR, "localFirst" : "line1", "localSecond" : "line2" });
        skConstraint(sketch, "dia", { "constraintType" : ConstraintType.DIAMETER, "localFirst" : "circle1", "length" : 2 * definition.radius });
        skSolve(sketch);
        const lines = qCreatedBy(id + "sketch", EntityType.EDGE);
        if (isQueryEmpty(context, lines))
        {
            throw regenError("No sketch edges", ["radius"]);
        }
    });
