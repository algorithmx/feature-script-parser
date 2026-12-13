FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

/*
 * Parametric P-clip / hose clamp band. A thin band is swept along a circular
 * arc spanning 360 - gapAngle degrees, leaving an opening centered on +X.
 * The swept section is bandThickness (radial) by bandWidth (axial). Two flat
 * tabs run from the free ends into the opening, overlap, and take one bolt hole.
 */

// Dialog bounds. The first entry carries [minimum, default, maximum]; the
// remaining entries are the dialog default for each other length unit.
const BAND_DIAMETER_BOUNDS =
{
    (millimeter) : [5, 50, 500], (meter) : 0.05, (centimeter) : 5,
    (inch) : 1.97, (foot) : 0.164, (yard) : 0.0547
} as LengthBoundSpec;

const BAND_WIDTH_BOUNDS =
{
    (millimeter) : [1, 12, 200], (meter) : 0.012, (centimeter) : 1.2,
    (inch) : 0.472, (foot) : 0.0394, (yard) : 0.0131
} as LengthBoundSpec;

const BAND_THICKNESS_BOUNDS =
{
    (millimeter) : [0.2, 1.5, 20], (meter) : 0.0015, (centimeter) : 0.15,
    (inch) : 0.0591, (foot) : 0.00492, (yard) : 0.00164
} as LengthBoundSpec;

const GAP_ANGLE_BOUNDS =
{
    (degree) : [1, 30, 359], (radian) : 0.5236
} as AngleBoundSpec;

const TAB_LENGTH_BOUNDS =
{
    (millimeter) : [2, 15, 200], (meter) : 0.015, (centimeter) : 1.5,
    (inch) : 0.591, (foot) : 0.0492, (yard) : 0.0164
} as LengthBoundSpec;

const TAB_HOLE_BOUNDS =
{
    (millimeter) : [1, 5, 25], (meter) : 0.005, (centimeter) : 0.5,
    (inch) : 0.197, (foot) : 0.0164, (yard) : 0.00547
} as LengthBoundSpec;

annotation { "Feature Type Name" : "P-Clip Hose Clamp Band",
        "Feature Type Description" : "Swept band with a centered opening and two overlapping flat mounting tabs drilled for one bolt." }
export const pClipBand = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Band diameter" }
        isLength(definition.bandDiameter, BAND_DIAMETER_BOUNDS);

        annotation { "Name" : "Band width" }
        isLength(definition.bandWidth, BAND_WIDTH_BOUNDS);

        annotation { "Name" : "Band thickness" }
        isLength(definition.bandThickness, BAND_THICKNESS_BOUNDS);

        annotation { "Name" : "Gap angle" }
        isAngle(definition.gapAngle, GAP_ANGLE_BOUNDS);

        annotation { "Name" : "Tab length" }
        isLength(definition.tabLength, TAB_LENGTH_BOUNDS);

        annotation { "Name" : "Tab hole diameter" }
        isLength(definition.tabHoleDiameter, TAB_HOLE_BOUNDS);
    }
    {
        const radius = definition.bandDiameter / 2;
        const halfThickness = definition.bandThickness / 2;
        const halfWidth = definition.bandWidth / 2;
        const halfGap = definition.gapAngle / 2;
        const quarterGap = definition.gapAngle / 4;
        const cosHalfGap = cos(halfGap);
        const sinHalfGap = sin(halfGap);
        const cosQuarter = cos(quarterGap);
        const sinQuarter = sin(quarterGap);

        if (definition.bandThickness <= 0 * meter || definition.bandWidth <= 0 * meter)
        {
            throw regenError("Band thickness and band width must be greater than zero.", ["bandThickness", "bandWidth"]);
        }
        if (definition.bandThickness >= definition.bandDiameter || definition.bandWidth >= definition.bandDiameter)
        {
            throw regenError("Band thickness and band width must be smaller than the band diameter.", ["bandThickness", "bandWidth", "bandDiameter"]);
        }
        if (definition.gapAngle <= 0 * degree || definition.gapAngle >= 360 * degree)
        {
            throw regenError("Gap angle must be greater than 0 degrees and less than 360 degrees.", ["gapAngle"]);
        }
        if (definition.tabLength <= 0 * meter || definition.tabHoleDiameter <= 0 * meter)
        {
            throw regenError("Tab length and tab hole diameter must be greater than zero.", ["tabLength", "tabHoleDiameter"]);
        }

        // The tabs run from each band end toward the gap center at (radius, 0).
        // Its centerline is a chord of the band circle, so the tabs meet after
        // this distance and the bolt hole sits at the meeting point.
        const chord = 2 * radius * sinQuarter;
        if (definition.tabLength <= chord + definition.tabHoleDiameter / 2)
        {
            throw regenError("Tab length must let the tabs overlap and carry the bolt hole.", ["tabLength", "gapAngle", "bandDiameter", "tabHoleDiameter"]);
        }
        if (definition.tabHoleDiameter >= definition.bandWidth)
        {
            throw regenError("Tab hole diameter must be smaller than the band width.", ["tabHoleDiameter", "bandWidth"]);
        }
        if (definition.tabHoleDiameter >= 2 * radius * sinHalfGap)
        {
            throw regenError("Tab hole diameter must clear the band ends at the gap.", ["tabHoleDiameter", "gapAngle", "bandDiameter"]);
        }

        const startPoint = vector(radius * cosHalfGap, radius * sinHalfGap, 0 * meter);

        // Swept section: a centered rectangle, radial by axial, on a plane whose
        // normal is the path tangent at the start of the arc.
        const profileSketchId = id + "profile";
        const profilePlane = plane(startPoint,
                vector(-sinHalfGap, cosHalfGap, 0),
                vector(cosHalfGap, sinHalfGap, 0));
        const profileSketch = newSketchOnPlane(context, profileSketchId, {
                "sketchPlane" : profilePlane
        });
        skRectangle(profileSketch, "section", {
                "firstCorner" : vector(-halfThickness, -halfWidth),
                "secondCorner" : vector(halfThickness, halfWidth)
        });
        skSolve(profileSketch);

        // Path: the major arc that spans 360 - gapAngle, centered on +X.
        const pathSketchId = id + "path";
        const pathSketch = newSketchOnPlane(context, pathSketchId, {
                "sketchPlane" : XY_PLANE
        });
        skArc(pathSketch, "arc", {
                "start" : vector(radius * cosHalfGap, radius * sinHalfGap),
                "mid" : vector(-radius, 0 * meter),
                "end" : vector(radius * cosHalfGap, -radius * sinHalfGap)
        });
        skSolve(pathSketch);

        opSweep(context, id + "band", {
                "profiles" : qSketchRegion(profileSketchId, true),
                "path" : qCreatedBy(pathSketchId, EntityType.EDGE)
        });

        // Flat tabs: rectangles in the band plane, thickness bandThickness, run
        // from inside the band end toward the gap center and past it.
        const p0 = vector(radius * cosHalfGap, radius * sinHalfGap);
        const p1 = vector(radius * cosHalfGap, -radius * sinHalfGap);
        const dirA = vector(sinQuarter, -cosQuarter);
        const dirB = vector(sinQuarter, cosQuarter);
        const nA = vector(cosQuarter, sinQuarter);
        const nB = vector(cosQuarter, -sinQuarter);

        const a0 = p0 - definition.bandThickness * dirA - halfWidth * nA;
        const a1 = p0 - definition.bandThickness * dirA + halfWidth * nA;
        const a2 = p0 + definition.tabLength * dirA + halfWidth * nA;
        const a3 = p0 + definition.tabLength * dirA - halfWidth * nA;
        const b0 = p1 - definition.bandThickness * dirB - halfWidth * nB;
        const b1 = p1 - definition.bandThickness * dirB + halfWidth * nB;
        const b2 = p1 + definition.tabLength * dirB + halfWidth * nB;
        const b3 = p1 + definition.tabLength * dirB - halfWidth * nB;

        const tabSketchId = id + "tabSketch";
        const tabSketch = newSketchOnPlane(context, tabSketchId, {
                "sketchPlane" : XY_PLANE
        });
        skLineSegment(tabSketch, "tabA0", { "start" : a0, "end" : a1 });
        skLineSegment(tabSketch, "tabA1", { "start" : a1, "end" : a2 });
        skLineSegment(tabSketch, "tabA2", { "start" : a2, "end" : a3 });
        skLineSegment(tabSketch, "tabA3", { "start" : a3, "end" : a0 });
        skLineSegment(tabSketch, "tabB0", { "start" : b0, "end" : b1 });
        skLineSegment(tabSketch, "tabB1", { "start" : b1, "end" : b2 });
        skLineSegment(tabSketch, "tabB2", { "start" : b2, "end" : b3 });
        skLineSegment(tabSketch, "tabB3", { "start" : b3, "end" : b0 });
        skSolve(tabSketch);

        opExtrude(context, id + "tabs", {
                "entities" : qSketchRegion(tabSketchId, true),
                "direction" : Z_DIRECTION,
                "endBound" : BoundingType.BLIND,
                "endDepth" : halfThickness,
                "startBound" : BoundingType.BLIND,
                "startDepth" : halfThickness
        });

        // Bolt hole through both overlapping tabs, along the band axis.
        const holeToolId = id + "holeTool";
        fCylinder(context, holeToolId, {
                "bottomCenter" : vector(radius, 0 * meter, -definition.bandThickness),
                "topCenter" : vector(radius, 0 * meter, definition.bandThickness),
                "radius" : definition.tabHoleDiameter / 2
        });

        opBoolean(context, id + "merge", {
                "tools" : qUnion([
                        qCreatedBy(id + "band", EntityType.BODY),
                        qCreatedBy(id + "tabs", EntityType.BODY)
                ]),
                "operationType" : BooleanOperationType.UNION
        });

        // A tools-only UNION keeps the identity of the tool that appears first in the
        // query (geomOperations.fs), so after `merge` the body is still the band's;
        // qCreatedBy(id + "merge") resolved to nothing and Onshape threw
        // "@opBoolean: CANNOT_RESOLVE_ENTITIES" at run time (observed 2026-12-10).
        opBoolean(context, id + "boltHole", {
                "tools" : qCreatedBy(holeToolId, EntityType.BODY),
                "targets" : qCreatedBy(id + "merge", EntityType.BODY),
                "operationType" : BooleanOperationType.SUBTRACTION
        });

        opDeleteBodies(context, id + "deleteSketches", {
                "entities" : qUnion([
                        qCreatedBy(profileSketchId, EntityType.BODY),
                        qCreatedBy(pathSketchId, EntityType.BODY),
                        qCreatedBy(tabSketchId, EntityType.BODY)
                ])
        });
    });
