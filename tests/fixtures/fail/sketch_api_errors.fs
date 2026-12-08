// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/library.html — signature and definition table of skPoint-Sketch-string-map (module sketch.fs). Written for this repo.
// Snippets written for this repo (not tested in Onshape; the v5 phase had no Onshape
// sessions): a wrong arity, a wrong argument type, an unknown definition-map field (near
// miss and not), and a missing required field of the documented sketch calls. In doc-index
// mode the not-near-miss unknown field is only unconfirmed (info); the other diagnostics
// are mode-independent.
// expect: call-argument-type @ 26
// expect: call-arity @ 25
// expect: missing-definition-field @ 27
// expect: missing-definition-field @ 29
// expect: unknown-definition-field @ 27
// expect: unknown-definition-field @ 28
// expect: unknown-definition-field @ 29
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");

annotation { "Feature Type Name" : "Sketch errors" }
export const sketchErrors = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        var sketch = newSketch(context, id + "sketch", { "sketchPlane" : plane(vector(0, 0, 0) * meter, vector(0, 0, 1)) });
        skPoint(sketch, "p1");
        skPoint(sketch, 3, { "position" : vector(0, 0) * inch });
        skPoint(sketch, "p2", { "posizion" : vector(1, 0) * inch });
        skPoint(sketch, "p3", { "position" : vector(2, 0) * inch, "totallyUnrelated" : true });
        skPoint(sketch, "p4", { "construction" : true });
        skSolve(sketch);
    });
