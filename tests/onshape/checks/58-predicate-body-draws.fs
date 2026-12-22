FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 58: a predicate whose body draws, called from a function that owns a sketch.
// WHY: decision 1 of PHASE3_PLAN.md asks whether a predicate's body is a unit of the 2D pass:
//      the review keeps predicates unfollowed until a check says a predicate can draw geometry.
//      A predicate's body may hold neither a variable declaration nor an assignment (checks 04,
//      04b), so the only form that could draw is straight statements with explicit indices, as
//      here. The body ends in `true;`: `return` in a predicate is a parse error (check 58b).
// OBSERVE: the notices of the predicate's lines and of its call: silence, or an error that says
//          what a predicate's body may not hold.
// LINTER: clean: a predicate is not followed by the 2D pass, so the crossed ring is not read;
//         `predicate-declaration` and `predicate-side-effect` have nothing to report.
// DECISION: The editor is silent: a predicate whose body draws is accepted statically. Whether
//           regeneration draws what its statements make is not observed: that needs a feature
//           inserted in a Part Studio, which is the owner's decision each time. A predicate stays
//           unfollowed by the 2D pass until it is; and the form it would have to read, a ring
//           handed to a helper and drawn through explicit indices, is one the pass reads in no
//           helper.

predicate drawRing(s, pts)
{
    skLineSegment(s, "a", { "start" : pts[0] * millimeter, "end" : pts[1] * millimeter });
    skLineSegment(s, "b", { "start" : pts[1] * millimeter, "end" : pts[2] * millimeter });
    skLineSegment(s, "c", { "start" : pts[2] * millimeter, "end" : pts[3] * millimeter });
    skLineSegment(s, "d", { "start" : pts[3] * millimeter, "end" : pts[0] * millimeter });
    true;
}

export function draw(context is Context, id is Id)
{
    const RING = [vector(0, 0), vector(4, 4), vector(4, 0), vector(0, 4)];
    const s = newSketchOnPlane(context, id, { "sketchPlane" : plane(WORLD_ORIGIN, Z_DIRECTION, X_DIRECTION) });
    drawRing(s, RING);
    skSolve(s);
}
