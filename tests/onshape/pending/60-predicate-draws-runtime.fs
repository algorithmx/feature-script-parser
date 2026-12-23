FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 60: a predicate whose body draws a ring, at regeneration (run time, in a scratch Part Studio).
// WHY: check 58 found the editor silent for a predicate whose body is four `skLineSegment` statements
//      and `true;`: decision 1 of PHASE3_PLAN.md, whether a predicate's body is a unit the 2D pass
//      follows, waits for whether regeneration executes those statements. The editor judges a module;
//      a feature is judged when it regenerates. (A predicate that ends in `return true;` is refused
//      at parse, checks 58b and 59: only this form can draw.)
// HOW: as check 55: this text committed to a scratch Feature Studio of the verification document, its
//      feature inserted into a scratch Part Studio (create, fill, commit, delete), the report being
//      the feature's own `regenError`, read from the Part Studio's notices panel. Three sketches on
//      the XY plane, each given the same crossed ring (two regions once drawn) by another hand:
//      [P] a predicate called from the feature, [F] a function called from the feature, [V] the
//      predicate called from that function. For each: the value the call returned, the edges the
//      sketch made (`e`), its regions (`r`); `E(...)` where a step threw.
// OBSERVE: run time: the report of `ZZ chk60 predicate draws` in the Part Studio's notices, and every
//          other notice of the Part Studio; statically: the Feature Studio editor's notices for this
//          text (expected: the unused `e` alone).
// LINTER: `sketch-polygon-self-intersection` (warning) in the body of `zzFunctionRing` alone: the
//         chain checks read a function's body on its own and a predicate's body in no helper; an
//         `unused-variable` (info) on the `e` of the `catch` in `zzRegions`.
// DECISION: not yet observed: the session of 2026-12-23 found the browser signed out, and a
//           signed-out session stops the live work.

predicate zzPredicateRing(s is Sketch)                      // [P] the predicate
{
    skLineSegment(s, "a", { "start" : vector(0, 0) * millimeter, "end" : vector(4, 4) * millimeter });
    skLineSegment(s, "b", { "start" : vector(4, 4) * millimeter, "end" : vector(4, 0) * millimeter });
    skLineSegment(s, "c", { "start" : vector(4, 0) * millimeter, "end" : vector(0, 4) * millimeter });
    skLineSegment(s, "d", { "start" : vector(0, 4) * millimeter, "end" : vector(0, 0) * millimeter });
    true;
}

function zzFunctionRing(s is Sketch) returns boolean    // [F] the function
{
    skLineSegment(s, "a", { "start" : vector(0, 0) * millimeter, "end" : vector(4, 4) * millimeter });
    skLineSegment(s, "b", { "start" : vector(4, 4) * millimeter, "end" : vector(4, 0) * millimeter });
    skLineSegment(s, "c", { "start" : vector(4, 0) * millimeter, "end" : vector(0, 4) * millimeter });
    skLineSegment(s, "d", { "start" : vector(0, 4) * millimeter, "end" : vector(0, 0) * millimeter });
    return true;
}

function zzThroughPredicate(context is Context, sid is Id) returns boolean   // [V] the function that calls the predicate
{
    const s = newSketchOnPlane(context, sid, { "sketchPlane" : XY_PLANE });
    const v = zzPredicateRing(s);
    skSolve(s);
    return v;
}

function zzEdges(context is Context, sid is Id) returns number
{
    return size(evaluateQuery(context, qCreatedBy(sid, EntityType.EDGE)));
}

function zzRegions(context is Context, sid is Id) returns number
{
    try
    {
        return size(evaluateQuery(context, qSketchRegion(sid)));
    }
    catch (e)
    {
        return -1;
    }
}

function zzErr(e) returns string
{
    if (e is map && e.message != undefined)
    {
        var out = toString(e.message);
        if (e.customMessage != undefined)
        {
            out ~= "/" ~ toString(e.customMessage);
        }
        return out;
    }
    return toString(e);
}

annotation { "Feature Type Name" : "ZZ chk60 predicate draws" }
export const chk60 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        var report = "";
        const pid = id + "pred";
        try
        {
            const s = newSketchOnPlane(context, pid, { "sketchPlane" : XY_PLANE });
            const v = zzPredicateRing(s);
            skSolve(s);
            report ~= "PRED v=" ~ toString(v) ~ " e=" ~ zzEdges(context, pid) ~ " r=" ~ zzRegions(context, pid);
        }
        catch (e)
        {
            report ~= "PRED E(" ~ zzErr(e) ~ ")";
        }
        const fid = id + "func";
        try
        {
            const s = newSketchOnPlane(context, fid, { "sketchPlane" : XY_PLANE });
            const v = zzFunctionRing(s);
            skSolve(s);
            report ~= " | FN v=" ~ toString(v) ~ " e=" ~ zzEdges(context, fid) ~ " r=" ~ zzRegions(context, fid);
        }
        catch (e)
        {
            report ~= " | FN E(" ~ zzErr(e) ~ ")";
        }
        const vid = id + "via";
        try
        {
            const v = zzThroughPredicate(context, vid);
            report ~= " | VIA v=" ~ toString(v) ~ " e=" ~ zzEdges(context, vid) ~ " r=" ~ zzRegions(context, vid);
        }
        catch (e)
        {
            report ~= " | VIA E(" ~ zzErr(e) ~ ")";
        }
        throw regenError(report);
    });
