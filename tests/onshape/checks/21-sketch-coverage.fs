// CHECK 21: the documented sketch API — a valid call for every symbol of sketch.fs and the sketch queries that the
// fixtures did not reference before v5 (tests/fixtures/pass/sketch_coverage.fs, pasted as it is: header 2960).
// WHY: v5 wrote these calls from the documentation without an Onshape session ("not tested in Onshape"): newSketch,
//      isIdForSketch, canBeSketch, skArc, skBezier, skEllipse, skEllipticalArc, skFitSpline, skImage, skPoint, skPolyline,
//      skRectangle, skRegularPolygon, skText, sketchEntityQuery, qSketchFilter, qSketchRegion.
// OBSERVE: markers (expect none); whether "ZZ chk21" is offered and regenerates.
// DECISION CRITERIA: a marker here means a documented signature or definition table was misread; fix the index.
// LINTER: clean, as Onshape.
// DECISION: the sketch API signatures and definition tables of the index stand.

FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");

annotation { "Feature Type Name" : "ZZ chk21" }
export const sketchCoverage = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        var sketch = newSketch(context, id + "sketch", { "sketchPlane" : plane(vector(0, 0, 0) * meter, vector(0, 0, 1)) });
        skPoint(sketch, "p1", { "position" : vector(0, 0) * inch });
        skArc(sketch, "arc1", { "start" : vector(0, 0) * inch, "mid" : vector(0.5, 1) * inch, "end" : vector(1, 0) * inch });
        skBezier(sketch, "bez1", { "points" : [vector(0, 0) * inch, vector(1, 1) * inch] });
        skEllipse(sketch, "ell1", { "center" : vector(3, 0) * inch, "majorRadius" : 2 * inch, "minorRadius" : 1 * inch });
        skEllipticalArc(sketch, "earc1", { "center" : vector(6, 0) * inch, "majorAxis" : vector(1, 0), "majorRadius" : 2 * inch, "minorRadius" : 1 * inch, "startParameter" : 0.0, "endParameter" : 0.25 });
        skFitSpline(sketch, "fit1", { "points" : [vector(0, 2) * inch, vector(1, 2) * inch, vector(2, 2) * inch] });
        skImage(sketch, "img1", { "blobInfo" : { "blobId" : "42" }, "firstCorner" : vector(0, 4) * inch, "secondCorner" : vector(2, 5) * inch });
        skPolyline(sketch, "poly1", { "points" : [vector(0, 6) * inch, vector(1, 6) * inch, vector(1, 7) * inch] });
        skRectangle(sketch, "rect1", { "firstCorner" : vector(3, 6) * inch, "secondCorner" : vector(5, 7) * inch });
        skRegularPolygon(sketch, "rp1", { "center" : vector(7, 6) * inch, "firstVertex" : vector(8, 6) * inch, "sides" : 6 });
        skText(sketch, "txt1", { "text" : "Hello", "fontName" : "Arial" });
        const region = qSketchRegion(id + "sketch");
        const nonSketch = qSketchFilter(region, SketchObject.NO);
        const pointEntities = sketchEntityQuery(id + "sketch", EntityType.VERTEX, "p1");
        if (canBeSketch(sketch) && isIdForSketch(context, id + "sketch"))
        {
            println(nonSketch);
            println(pointEntities);
        }
    });
