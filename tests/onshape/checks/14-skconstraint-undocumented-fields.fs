FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 14: skConstraint definition fields beyond constraintType/length/angle (localFirst, localSecond, ...).
// WHY: library.html lists only constraintType, length, angle for skConstraint, so the linter warns unknown-definition-field (57 hits in 7 models plus std use);
//      the std library itself and sheet-metal models pass localFirst/localSecond. Doc incompleteness vs real behaviour.
// LINTER (baseline): warning unknown-definition-field on [A] and [B].
// OBSERVE: editor markers (expect none) and that "ZZ chk14" regenerates with a solved sketch (a coincident constraint joining two lines).
// LINTER: clean statically: no `unknown-definition-field` for the fields of `skConstraint` that the documentation
//         does not list.
// DECISION: the fields are accepted statically; the runtime half of this check stays open: it needs the feature
//           inserted in Part Studio 1, which the harness does not do (the test file's earlier defect is fixed).
annotation { "Feature Type Name" : "ZZ chk14" }
export const chk14 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        var sketch = newSketchOnPlane(context, id + "sketch", { "sketchPlane" : qCreatedBy(makeId("Top"), EntityType.FACE) });
        skLineSegment(sketch, "a", { "start" : vector(0, 0) * inch, "end" : vector(1, 0) * inch });
        skLineSegment(sketch, "b", { "start" : vector(1.2, 0.1) * inch, "end" : vector(2, 1) * inch });
        skConstraint(sketch, "joint", { "constraintType" : ConstraintType.COINCIDENT, "localFirst" : "a.end", "localSecond" : "b.start" });   // [A]
        skConstraint(sketch, "len", { "constraintType" : ConstraintType.LENGTH, "localFirst" : "a", "length" : 1 * inch });                    // [B]
        skSolve(sketch);
        println("PROBE 14.sketch solved");
    });
