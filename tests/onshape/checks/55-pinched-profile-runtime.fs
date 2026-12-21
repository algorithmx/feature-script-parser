FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 55: what regeneration makes of sketch profiles that touch (run time, in a scratch Part Studio).
// WHY: `first_self_intersection` reports strict proper crossings alone; collinear overlaps of
//      non-adjacent edges and a vertex lying on a non-adjacent edge are not detected, and the plan
//      left that to evidence: two loops touching at a point may be two valid regions. No run-time
//      observation of a pinched profile was on record, and the harness had no way to make one.
// HOW: the text was committed to a scratch Feature Studio of the verification document and its
//      features inserted into a scratch Part Studio (create, fill, commit, delete); the report
//      is the feature's own `regenError`, read from the Part Studio's notices panel, and the
//      names of the bodies it made. Each case is a sketch on its own plane; its regions are
//      counted and measured (mm^2), then extruded 5 mm, once all together (`xa`) and once the
//      first alone (`x1`): the bodies, and their volumes (mm^3) in the names. `T` is whether an
//      Id joined with `~` is still an Id. `pinchProbeQuiet` is the same without the error.
// OBSERVE: run time: per case the regions, the bodies of each extrusion, and every notice of
//          the Part Studio; statically: the Feature Studio editor's notices for this text.
// LINTER: `call-argument-type` (warning) on the `T` line (a string where an Id is required) and
//         `unused-variable` (info) on the unused `e`; nothing on the profiles:
//         `sketch-polygon-self-intersection` reads the point rings of a table, and these sketches
//         are drawn line by line.
// DECISION: Every profile that touches is two regions with their exact areas, and none fails to
//           regenerate: two triangles at one vertex [K2], a vertex on the edge of another loop
//           [K3], collinear edges overlapping on part of their length [K4], one crossed loop [K5],
//           tangent circles [K7], one polyline that returns to a vertex of its own path [K8].
//           Extruded together they give two bodies where the regions touch at a point and one
//           where they share an edge ([K4], [K6]). The one shape that fails is a hole pinched to
//           the boundary: [K9], a triangle inside a square touching the square's edge, is two
//           regions, and the square minus the triangle does not extrude alone
//           (`ERRx1(EXTRUDE_FAILED)`, `@opExtrude: EXTRUDE_FAILED` in the panel), though the two
//           extrude together into the whole square. `T`: `id ~ "tilde"` is a string (an execution
//           error at run time, and the Part Studio's compile of the module warns where the
//           Feature Studio's editor is silent). The editor itself shows the unused `e` alone.

function zzNum(v is number) returns string
{
    return toString(round(v * 100) / 100);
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

function zzLoops(k is number) returns array
{
    const m = millimeter;
    if (k == 1)
    {
        return [[vector(0, 0) * m, vector(10, 0) * m, vector(0, 10) * m], [vector(20, 0) * m, vector(30, 0) * m, vector(20, 10) * m]];
    }
    if (k == 2)
    {
        return [[vector(0, 0) * m, vector(10, 0) * m, vector(0, 10) * m], [vector(0, 0) * m, vector(-10, 0) * m, vector(0, -10) * m]];
    }
    if (k == 3)
    {
        return [[vector(0, 0) * m, vector(12, 0) * m, vector(0, 12) * m], [vector(5, 0) * m, vector(4, -5) * m, vector(6, -5) * m]];
    }
    if (k == 4)
    {
        return [[vector(0, 0) * m, vector(10, 0) * m, vector(10, 10) * m, vector(0, 10) * m], [vector(4, 0) * m, vector(14, 0) * m, vector(14, -6) * m, vector(4, -6) * m]];
    }
    if (k == 5)
    {
        return [[vector(0, 0) * m, vector(10, 10) * m, vector(10, 0) * m, vector(0, 10) * m]];
    }
    if (k == 6)
    {
        return [[vector(0, 0) * m, vector(10, 0) * m, vector(10, 10) * m, vector(0, 10) * m], [vector(10, 0) * m, vector(20, 0) * m, vector(20, 10) * m, vector(10, 10) * m]];
    }
    if (k == 8)
    {
        return [[vector(0, 0) * m, vector(5, 0) * m, vector(4, -5) * m, vector(6, -5) * m, vector(5, 0) * m, vector(10, 0) * m, vector(0, 10) * m]];
    }
    return [[vector(0, 0) * m, vector(10, 0) * m, vector(10, 10) * m, vector(0, 10) * m], [vector(5, 0) * m, vector(4, 3) * m, vector(6, 3) * m]];
}

function zzPolyline(sk is Sketch, tag is string, pts is array)
{
    const n = size(pts);
    for (var i = 0; i < n; i += 1)
    {
        skLineSegment(sk, tag ~ i, { "start" : pts[i], "end" : pts[(i + 1) % n] });
    }
}

/** `[a,b]`: the area (mm^2) or the volume (mm^3) of each entity the query resolves to. */
function zzMeasures(context is Context, q is Query, area is boolean) returns string
{
    const es = evaluateQuery(context, q);
    var out = "[";
    for (var i = 0; i < size(es); i += 1)
    {
        // A function cannot be named as a value: each call is written out.
        const v = area ? evArea(context, { "entities" : es[i] }) : evVolume(context, { "entities" : es[i], "accuracy" : VolumeAccuracy.HIGH });
        const unit = area ? millimeter * millimeter : millimeter * millimeter * millimeter;
        out = out ~ (i == 0 ? "" : ",") ~ zzNum(v / unit);
    }
    return out ~ "]";
}

/** The regions of the sketch, `[]` where they cannot be evaluated. */
function zzRegions(context is Context, skId is Id) returns array
{
    try
    {
        return evaluateQuery(context, qSketchRegion(skId));
    }
    catch (e)
    {
        return [];
    }
}

/** `<bodies>[volume,...]` after an extrusion of `q`: the count, then the volumes where they can be had. */
function zzExtrude(context is Context, xid is Id, q is Query) returns map
{
    opExtrude(context, xid, { "entities" : q, "direction" : vector(0, 0, 1), "endBound" : BoundingType.BLIND, "endDepth" : 5 * millimeter });
    const bodies = qCreatedBy(xid, EntityType.BODY);
    const n = size(evaluateQuery(context, bodies));
    try
    {
        return { "n" : n, "text" : n ~ zzMeasures(context, bodies, false) };
    }
    catch (e)
    {
        return { "n" : n, "text" : n ~ "[ERR(" ~ zzErr(e) ~ ")]" };
    }
}

function zzCase(context is Context, id is Id, k is number) returns map
{
    const skId = id + ("sk" ~ k);
    const xa = id + ("xa" ~ k);
    const x1 = id + ("x1" ~ k);
    try
    {
        const skPlane = plane(vector(40 * k, 0, 0) * millimeter, vector(0, 0, 1), vector(1, 0, 0));
        const sk = newSketchOnPlane(context, skId, { "sketchPlane" : skPlane });
        if (k == 7)
        {
            skCircle(sk, "c1", { "center" : vector(0, 0) * millimeter, "radius" : 5 * millimeter });
            skCircle(sk, "c2", { "center" : vector(10, 0) * millimeter, "radius" : 5 * millimeter });
        }
        else
        {
            const loops = zzLoops(k);
            for (var j = 0; j < size(loops); j += 1)
            {
                zzPolyline(sk, "p" ~ j ~ "l", loops[j]);
            }
        }
        skSolve(sk);
    }
    catch (e)
    {
        return { "full" : " K" ~ k ~ " ERRsketch(" ~ zzErr(e) ~ ")", "brief" : " K" ~ k ~ " s=E" };
    }
    // `facts` names the bodies; `brief` is the same in few words, for the report the panel truncates.
    var facts = "";
    var brief = "";
    const regions = zzRegions(context, skId);
    try
    {
        const areas = zzMeasures(context, qSketchRegion(skId), true);
        facts ~= " n=" ~ size(regions) ~ " a=" ~ areas;
        brief ~= " n=" ~ size(regions) ~ " a=" ~ replace(areas, "]", "");
    }
    catch (e)
    {
        facts ~= " ERRregion(" ~ zzErr(e) ~ ")";
        brief ~= " r=E";
    }
    try
    {
        const xa = zzExtrude(context, xa, qSketchRegion(skId));
        facts ~= " xa:" ~ xa.text;
        brief ~= " xa=" ~ xa.n;
    }
    catch (e)
    {
        facts ~= " ERRxa(" ~ zzErr(e) ~ ")";
        brief ~= " xa=E";
    }
    if (size(regions) > 0)
    {
        try
        {
            const first = zzExtrude(context, x1, regions[0]);
            facts ~= " x1:" ~ first.text;
            brief ~= " x1=" ~ first.n;
        }
        catch (e)
        {
            facts ~= " ERRx1(" ~ zzErr(e) ~ ")";
            brief ~= " x1=E";
        }
    }
    // The bodies of the case, named with what was measured.
    const made = qUnion([qCreatedBy(xa, EntityType.BODY), qCreatedBy(x1, EntityType.BODY)]);
    try
    {
        const nb = size(evaluateQuery(context, made));
        facts ~= " b=" ~ nb;
        if (nb > 0)
        {
            setProperty(context, { "entities" : made, "propertyType" : PropertyType.NAME, "value" : "K" ~ k ~ facts });
        }
    }
    catch (e)
    {
        facts ~= " ERRname(" ~ zzErr(e) ~ ")";
    }
    return { "full" : " K" ~ k ~ facts, "brief" : " K" ~ k ~ brief };
}

function zzRun(context is Context, id is Id, reportAtEnd is boolean)
{
    // The notices panel shows the first 300 characters of a message: the last cases come first.
    var report = "PINCHPROBE";
    for (var k = 9; k >= 1; k -= 1)
    {
        try
        {
            report ~= zzCase(context, id, k).brief;
        }
        catch (e)
        {
            report ~= " K" ~ k ~ " E(" ~ zzErr(e) ~ ")";
        }
    }
    // Whether an Id joined with `~` is still an Id where one is required.
    try
    {
        report ~= " T=" ~ size(evaluateQuery(context, qCreatedBy(id ~ "tilde", EntityType.BODY)));
    }
    catch (e)
    {
        report ~= " T=ERR(" ~ zzErr(e) ~ ")";
    }
    if (reportAtEnd)
    {
        throw regenError(report);
    }
}

annotation { "Feature Type Name" : "Pinch probe" }
export const pinchProbe = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        zzRun(context, id, true);
    });

annotation { "Feature Type Name" : "Pinch probe quiet" }
export const pinchProbeQuiet = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        zzRun(context, id, false);
    });
