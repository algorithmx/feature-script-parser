// fixture: doc-derived (clean CCW loft section table and non-lofted skewed table)
// source: https://cad.onshape.com/FsDoc/library.html#opLoft-Context-Id-map
// expect: none
FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

const CLEAN_SECTIONS = [
    { "position" : 0, "points" : [vector(0, 0), vector(4, 0), vector(4, 4), vector(0, 4)] },
    { "position" : 5, "points" : [vector(1, 1), vector(5, 1), vector(5, 5), vector(1, 5)] },
    { "position" : 10, "points" : [vector(2, 2), vector(6, 2), vector(6, 6), vector(2, 6)] }
];

// A number that comes first and never changes is not the station.
const SCALED_SECTIONS = [
    { "scale" : 1, "position" : 0, "points" : [vector(0, 0), vector(4, 0), vector(4, 4), vector(0, 4)] },
    { "scale" : 1, "position" : 5, "points" : [vector(1, 1), vector(5, 1), vector(5, 5), vector(1, 5)] },
    { "scale" : 1, "position" : 10, "points" : [vector(2, 2), vector(6, 2), vector(6, 6), vector(2, 6)] }
];

function sketchSec(context is Context, id is Id, sec is map)
{
    const s = newSketchOnPlane(context, id, { "sketchPlane" : plane(vector(0, 0, sec.position) * millimeter, Z_DIRECTION, X_DIRECTION) });
    const pts = sec.points;
    const count = size(pts);
    for (var i = 0; i < count; i += 1)
    {
        const next = (i + 1 == count) ? 0 : i + 1;
        skLineSegment(s, "seg" ~ i, { "start" : pts[i] * millimeter, "end" : pts[next] * millimeter });
    }
    skSolve(s);
}

export function buildClean(context is Context, id is Id)
{
    var qs = [];
    for (var i = 0; i < size(CLEAN_SECTIONS); i += 1)
    {
        const pid = id + ("p" ~ i);
        sketchSec(context, pid, CLEAN_SECTIONS[i]);
        qs = append(qs, qSketchRegion(pid, true));
    }
    opLoft(context, id + "loft", { "profileSubqueries" : qs, "bodyType" : ToolBodyType.SOLID });

    var scaled = [];
    for (var i = 0; i < size(SCALED_SECTIONS); i += 1)
    {
        const sid = id + ("s" ~ i);
        sketchSec(context, sid, SCALED_SECTIONS[i]);
        scaled = append(scaled, qSketchRegion(sid, true));
    }
    opLoft(context, id + "scaled", { "profileSubqueries" : scaled, "bodyType" : ToolBodyType.SOLID });
}
