// fixture: doc-derived (ORCA A2/A4 pure-2D literal profile and section-table defects)
// source: https://cad.onshape.com/FsDoc/library.html#opLoft-Context-Id-map
FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

const BOWTIE_SECTIONS = [
    { "position" : 0, "points" : [vector(0, 0), vector(4, 0), vector(4, 4), vector(0, 4)] },
    { "position" : 10, "points" : [vector(0, 0), vector(4, 4), vector(4, 0), vector(0, 4)] }
];

const FLIP_AND_DUP_SECTIONS = [
    { "position" : 0, "points" : [vector(0, 0), vector(4, 0), vector(4, 4), vector(0, 4)] },
    { "position" : 0, "points" : [vector(0, 0), vector(0, 4), vector(4, 4), vector(4, 0)] }
];

const ISLAND_SECTIONS = [
    { "position" : 0, "points" : [vector(0, 0), vector(4, 0), vector(4, 4), vector(0, 4)] },
    { "position" : 1, "points" : [vector(20, 0), vector(24, 0), vector(24, 4), vector(20, 4)] }
];

// Stations written with a unit are stations too.
const LENGTH_STATIONS = [
    { "position" : 0 * millimeter, "points" : [vector(0, 0), vector(4, 0), vector(4, 4), vector(0, 4)] },
    { "position" : 10 * millimeter, "points" : [vector(0, 0), vector(4, 0), vector(4, 4), vector(0, 4)] },
    { "position" : 5 * millimeter, "points" : [vector(0, 0), vector(4, 0), vector(4, 4), vector(0, 4)] }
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

function runLoft(context is Context, id is Id, secs is array)
{
    var qs = [];
    for (var i = 0; i < size(secs); i += 1)
    {
        const pid = id + ("p" ~ i);
        sketchSec(context, pid, secs[i]);
        qs = append(qs, qSketchRegion(pid, true));
    }
    opLoft(context, id + "loft", { "profileSubqueries" : qs, "bodyType" : ToolBodyType.SOLID });
}

export function buildAll(context is Context, id is Id)
{
    runLoft(context, id + "a", BOWTIE_SECTIONS);
    runLoft(context, id + "b", FLIP_AND_DUP_SECTIONS);
    runLoft(context, id + "c", ISLAND_SECTIONS);
    runLoft(context, id + "d", LENGTH_STATIONS);
}

// expect: sketch-polygon-self-intersection @ 8
// expect: loft-section-duplicate-station @ 13
// expect: loft-section-winding-flip @ 13
// expect: loft-section-disconnected @ 18
// expect: loft-section-duplicate-station @ 25
