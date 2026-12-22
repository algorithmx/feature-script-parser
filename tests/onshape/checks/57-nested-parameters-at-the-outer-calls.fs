FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 57: a nested function's parameters of the names of Standard Library functions, at the calls of the body that holds it.
// WHY: the 2D pass's inline chain checks took a parameter of a function nested in a body for a
//      declaration of that body: with `function(skLineSegment, vector)` held by a `const`, the
//      outer body's `skLineSegment(...)` and `vector(...)` were not followed, so the crossed ring
//      it draws was not reported (PHASE3_PLAN.md, step 4a and risk 1 of its review). A parameter
//      is in scope in its own function alone; the question is whether Onshape reads the outer
//      calls as the Standard Library's.
// OBSERVE: the notices at the lines that draw each ring and at each `vector(...)`: silence where
//          the call is the Standard Library's, an error where the parameter is taken for the callee.
// LINTER: three `sketch-polygon-self-intersection` warnings, one at each ring: [A], [B] and the
//         control [C] alike, now that the chain checks resolve their callees through the call
//         graph. Onshape shows nothing for any of the three.
// DECISION: Onshape is silent: the calls of the outer body are the Standard Library's, a nested
//           function's parameters being in scope in that function alone. The chain checks resolve
//           their callees through the call graph (step 4a of PHASE3_PLAN.md): the rings of [A] and
//           [B] are read and their crossings reported, as the control's. What Onshape makes of a
//           crossed ring at regeneration stays for a run-time check.

export function withNestedFunction(context is Context, id is Id)
{
    const unused = function(skLineSegment, vector) { return skLineSegment; };           // [A] a function literal held by a const
    const s = newSketchOnPlane(context, id, { "sketchPlane" : plane(WORLD_ORIGIN, Z_DIRECTION, X_DIRECTION) });
    skLineSegment(s, "a", { "start" : vector(0, 0) * millimeter, "end" : vector(4, 4) * millimeter });
    skLineSegment(s, "b", { "start" : vector(4, 4) * millimeter, "end" : vector(4, 0) * millimeter });
    skLineSegment(s, "c", { "start" : vector(4, 0) * millimeter, "end" : vector(0, 4) * millimeter });
    skLineSegment(s, "d", { "start" : vector(0, 4) * millimeter, "end" : vector(0, 0) * millimeter });
    skSolve(s);
    return unused;
}

export function withLambda(context is Context, id is Id)
{
    const unused = (skLineSegment, vector) => skLineSegment;                            // [B] a lambda held by a const
    const s = newSketchOnPlane(context, id, { "sketchPlane" : plane(WORLD_ORIGIN, Z_DIRECTION, X_DIRECTION) });
    skLineSegment(s, "a", { "start" : vector(0, 0) * millimeter, "end" : vector(4, 4) * millimeter });
    skLineSegment(s, "b", { "start" : vector(4, 4) * millimeter, "end" : vector(4, 0) * millimeter });
    skLineSegment(s, "c", { "start" : vector(4, 0) * millimeter, "end" : vector(0, 4) * millimeter });
    skLineSegment(s, "d", { "start" : vector(0, 4) * millimeter, "end" : vector(0, 0) * millimeter });
    skSolve(s);
    return unused;
}

export function plain(context is Context, id is Id)
{
    const s = newSketchOnPlane(context, id, { "sketchPlane" : plane(WORLD_ORIGIN, Z_DIRECTION, X_DIRECTION) });   // [C] control
    skLineSegment(s, "a", { "start" : vector(0, 0) * millimeter, "end" : vector(4, 4) * millimeter });
    skLineSegment(s, "b", { "start" : vector(4, 4) * millimeter, "end" : vector(4, 0) * millimeter });
    skLineSegment(s, "c", { "start" : vector(4, 0) * millimeter, "end" : vector(0, 4) * millimeter });
    skLineSegment(s, "d", { "start" : vector(0, 4) * millimeter, "end" : vector(0, 0) * millimeter });
    skSolve(s);
}
