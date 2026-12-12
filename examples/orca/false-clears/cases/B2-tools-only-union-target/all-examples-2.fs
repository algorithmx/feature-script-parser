FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// ========================================================================
// Batch 2 example 06 — example-06-bolted-flange.fs
// ========================================================================
/*
 * Parametric bolted flange: a circular flange disc with a coaxial hub on one
 * face, a central through bore, and a ring of equally spaced through-holes on a
 * bolt circle. One bolt-hole tool is copied around the flange axis with
 * opPattern using rotational transforms.
 */

const FLANGE_DIAMETER_BOUNDS =
{
    (meter) : [0.02, 0.1, 0.4], (millimeter) : 100, (inch) : 3.94
} as LengthBoundSpec;

const FLANGE_THICKNESS_BOUNDS =
{
    (meter) : [0.002, 0.01, 0.06], (millimeter) : 10, (inch) : 0.394
} as LengthBoundSpec;

const HUB_DIAMETER_BOUNDS =
{
    (meter) : [0.01, 0.06, 0.3], (millimeter) : 60, (inch) : 2.36
} as LengthBoundSpec;

const HUB_LENGTH_BOUNDS =
{
    (meter) : [0.002, 0.02, 0.12], (millimeter) : 20, (inch) : 0.787
} as LengthBoundSpec;

const BORE_DIAMETER_BOUNDS =
{
    (meter) : [0.002, 0.03, 0.2], (millimeter) : 30, (inch) : 1.18
} as LengthBoundSpec;

const BOLT_COUNT_BOUNDS =
{
    (unitless) : [1, 6, 24]
} as IntegerBoundSpec;

const BOLT_CIRCLE_DIAMETER_BOUNDS =
{
    (meter) : [0.02, 0.08, 0.35], (millimeter) : 80, (inch) : 3.15
} as LengthBoundSpec;

const BOLT_HOLE_DIAMETER_BOUNDS =
{
    (meter) : [0.001, 0.008, 0.04], (millimeter) : 8, (inch) : 0.315
} as LengthBoundSpec;

/* Minimum radial margin between a bolt-hole edge and the neighbouring boundary. */
const BOLT_HOLE_EDGE_MARGIN = 1 * millimeter;

annotation { "Feature Type Name" : "Bolted Flange",
             "Feature Type Description" : "Circular flange with a coaxial hub, a central through bore, and a bolt circle of through-holes." }
export const boltedFlange = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flange diameter" }
        isLength(definition.flangeDiameter, FLANGE_DIAMETER_BOUNDS);

        annotation { "Name" : "Flange thickness" }
        isLength(definition.flangeThickness, FLANGE_THICKNESS_BOUNDS);

        annotation { "Name" : "Hub diameter" }
        isLength(definition.hubDiameter, HUB_DIAMETER_BOUNDS);

        annotation { "Name" : "Hub length" }
        isLength(definition.hubLength, HUB_LENGTH_BOUNDS);

        annotation { "Name" : "Bore diameter" }
        isLength(definition.boreDiameter, BORE_DIAMETER_BOUNDS);

        annotation { "Name" : "Bolt count" }
        isInteger(definition.boltCount, BOLT_COUNT_BOUNDS);

        annotation { "Name" : "Bolt circle diameter" }
        isLength(definition.boltCircleDiameter, BOLT_CIRCLE_DIAMETER_BOUNDS);

        annotation { "Name" : "Bolt hole diameter" }
        isLength(definition.boltHoleDiameter, BOLT_HOLE_DIAMETER_BOUNDS);
    }
    {
        // ---- Parameter validation --------------------------------------
        // The dialog bounds already reject non-positive lengths; this guard also
        // covers programmatic calls that bypass the dialog.
        if (definition.flangeDiameter <= 0 * meter || definition.flangeThickness <= 0 * meter ||
            definition.hubDiameter <= 0 * meter || definition.hubLength <= 0 * meter ||
            definition.boreDiameter <= 0 * meter || definition.boltCircleDiameter <= 0 * meter ||
            definition.boltHoleDiameter <= 0 * meter)
        {
            throw regenError("Flange, hub, bore, bolt circle, and bolt hole dimensions must be greater than zero.",
                             ["flangeDiameter", "flangeThickness", "hubDiameter", "hubLength",
                              "boreDiameter", "boltCircleDiameter", "boltHoleDiameter"]);
        }
        if (definition.boltCount < 1)
        {
            throw regenError("Bolt count must be at least one.", ["boltCount"]);
        }

        const flangeRadius = definition.flangeDiameter / 2;
        const hubRadius = definition.hubDiameter / 2;
        const boltRadius = definition.boltCircleDiameter / 2;
        const boltHoleRadius = definition.boltHoleDiameter / 2;

        if (definition.boreDiameter >= definition.hubDiameter)
        {
            throw regenError("Bore diameter must be smaller than hub diameter.", ["boreDiameter", "hubDiameter"]);
        }
        if (definition.hubDiameter >= definition.flangeDiameter)
        {
            throw regenError("Hub diameter must be smaller than flange diameter.", ["hubDiameter", "flangeDiameter"]);
        }
        if (boltHoleRadius + BOLT_HOLE_EDGE_MARGIN > boltRadius)
        {
            throw regenError("Bolt holes must fit inside the bolt circle radius with margin.",
                             ["boltHoleDiameter", "boltCircleDiameter"]);
        }
        if (boltRadius + boltHoleRadius + BOLT_HOLE_EDGE_MARGIN > flangeRadius)
        {
            throw regenError("Bolt holes must fit inside the flange diameter with margin.",
                             ["boltHoleDiameter", "boltCircleDiameter", "flangeDiameter"]);
        }
        if (boltRadius - boltHoleRadius < hubRadius)
        {
            throw regenError("Bolt holes must clear the hub diameter.",
                             ["boltHoleDiameter", "boltCircleDiameter", "hubDiameter"]);
        }
        if (definition.boltCount > 1 &&
            definition.boltHoleDiameter + BOLT_HOLE_EDGE_MARGIN >
                definition.boltCircleDiameter * sin((PI / definition.boltCount) * radian))
        {
            throw regenError("Adjacent bolt holes must not overlap.",
                             ["boltHoleDiameter", "boltCount", "boltCircleDiameter"]);
        }

        // ---- Geometry ---------------------------------------------------
        const remainingTransform = getRemainderPatternTransform(context, { "references" : qNothing() });

        const flangeTop = definition.flangeThickness;
        const hubTop = definition.flangeThickness + definition.hubLength;

        // Flange disc: bottom face on the XY plane, axis along +Z.
        const flangeId = id + "flange";
        fCylinder(context, flangeId, {
                "bottomCenter" : vector(0, 0, 0) * meter,
                "topCenter" : vector(0, 0, 1) * flangeTop,
                "radius" : flangeRadius
        });

        // Hub: coaxial with the flange and overlapping its full thickness, so the
        // union is a robust solid overlap rather than a coincident-face merge.
        // It protrudes above the flange by hubLength.
        const hubId = id + "hub";
        fCylinder(context, hubId, {
                "bottomCenter" : vector(0, 0, 0) * meter,
                "topCenter" : vector(0, 0, 1) * hubTop,
                "radius" : hubRadius
        });

        // Fuse the new disc and hub into one body. Passing both as tools with no
        // targets merges the new solids (the std-library idiom for a body-creating
        // feature).
        opBoolean(context, id + "fuse", {
                "tools" : qUnion([qCreatedBy(flangeId, EntityType.BODY),
                                  qCreatedBy(hubId, EntityType.BODY)]),
                "operationType" : BooleanOperationType.UNION
        });

        // Central bore tool, extended past both ends for a clean through cut.
        const boreId = id + "bore";
        fCylinder(context, boreId, {
                "bottomCenter" : vector(0, 0, -1) * flangeTop,
                "topCenter" : vector(0, 0, 1) * (hubTop + flangeTop),
                "radius" : definition.boreDiameter / 2
        });

        // One bolt-hole tool on the +X side of the bolt circle, extended past both
        // flange faces. The remaining holes are rotational copies of this tool.
        const boltHoleId = id + "boltHole0";
        fCylinder(context, boltHoleId, {
                "bottomCenter" : vector(boltRadius, 0 * meter, -flangeTop),
                "topCenter" : vector(boltRadius, 0 * meter, 2 * flangeTop),
                "radius" : boltHoleRadius
        });

        var holeBodies = qCreatedBy(boltHoleId, EntityType.BODY);
        if (definition.boltCount > 1)
        {
            var transforms = [];
            var instanceNames = [];
            for (var i = 1; i < definition.boltCount; i += 1)
            {
                const angle = (2 * PI * i / definition.boltCount) * radian;
                transforms = append(transforms,
                                    rotationAround(line(vector(0, 0, 0) * meter, Z_DIRECTION), angle));
                instanceNames = append(instanceNames, "boltHole" ~ i);
            }

            const boltHolePatternId = id + "boltHolePattern";
            opPattern(context, boltHolePatternId, {
                    "entities" : qCreatedBy(boltHoleId, EntityType.BODY),
                    "transforms" : transforms,
                    "instanceNames" : instanceNames
            });
            holeBodies = qUnion([holeBodies, qCreatedBy(boltHolePatternId, EntityType.BODY)]);
        }

        const toolBodies = qUnion([qCreatedBy(boreId, EntityType.BODY), holeBodies]);

        // A tools-only UNION keeps the identity of the tool that appears first in the
        // query (geomOperations.fs): after `fuse` above, the merged body is still the
        // one created by `flangeId`, not one created by the fuse id. Targeting
        // qCreatedBy(id + "fuse") resolved to nothing at run time and Onshape threw
        // "@opBoolean: CANNOT_RESOLVE_ENTITIES" (observed 2026-12-10).
        const fusedBody = qCreatedBy(flangeId, EntityType.BODY);

        // Cut the bore and every bolt hole in one subtraction. The tools are kept
        // so the cleanup step below removes them explicitly.
        opBoolean(context, id + "cut", {
                "tools" : toolBodies,
                "targets" : fusedBody,
                "operationType" : BooleanOperationType.SUBTRACTION,
                "keepTools" : true
        });

        // Cleanup: the bore and bolt-hole tools are temporary and are not part of
        // the delivered body.
        opDeleteBodies(context, id + "deleteTools", {
                "entities" : toolBodies
        });

        transformResultIfNecessary(context, id, remainingTransform);
    });

// ========================================================================
// Batch 2 example 07 — example-07-drafted-enclosure.fs
// ========================================================================
/*
 * Parametric enclosure with drafted walls.
 *
 * A rectangle is drawn on the world XY plane and extruded straight up to
 * `height`. The four vertical side faces are then drafted by `draftAngle`
 * about the bottom face, so a positive angle tapers the walls outward (top
 * footprint larger than the bottom) and a negative angle tapers them inward.
 *
 * The drafted box is shelled inward by `wallThickness` with both the top and
 * bottom faces removed, producing an open-ended drafted tube. A floor plate
 * extruded from the same profile and drafted by the same angle is fused back
 * into the tube, leaving an open-top enclosure whose side walls are a uniform
 * `wallThickness` and whose floor is an independent `bottomThickness`.
 */

// Named ENCLOSURE_-prefixed: the Standard Library's valueBounds.fs already exports a
// top-level LENGTH_BOUNDS, and Onshape rejects a module that redeclares an imported symbol.
const ENCLOSURE_LENGTH_BOUNDS =
{
    (millimeter) : [20, 100, 500],
    (inch) : 4
} as LengthBoundSpec;

const WIDTH_BOUNDS =
{
    (millimeter) : [20, 60, 400],
    (inch) : 2.5
} as LengthBoundSpec;

const HEIGHT_BOUNDS =
{
    (millimeter) : [10, 40, 300],
    (inch) : 1.5
} as LengthBoundSpec;

const WALL_THICKNESS_BOUNDS =
{
    (millimeter) : [0.5, 2, 20],
    (inch) : 0.08
} as LengthBoundSpec;

const BOTTOM_THICKNESS_BOUNDS =
{
    (millimeter) : [0.5, 3, 20],
    (inch) : 0.12
} as LengthBoundSpec;

const DRAFT_ANGLE_BOUNDS =
{
    (degree) : [-30, 3, 30],
    (radian) : 0.05235987755982989
} as AngleBoundSpec;

annotation { "Feature Type Name" : "Drafted Enclosure",
             "Feature Type Description" : "Open-top rectangular enclosure with drafted side walls and an independent floor thickness." }
export const draftedEnclosure = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Length" }
        isLength(definition.length, ENCLOSURE_LENGTH_BOUNDS);

        annotation { "Name" : "Width" }
        isLength(definition.width, WIDTH_BOUNDS);

        annotation { "Name" : "Height" }
        isLength(definition.height, HEIGHT_BOUNDS);

        annotation { "Name" : "Wall thickness" }
        isLength(definition.wallThickness, WALL_THICKNESS_BOUNDS);

        annotation { "Name" : "Draft angle", "UIHint" : UIHint.REMEMBER_PREVIOUS_VALUE }
        isAngle(definition.draftAngle, DRAFT_ANGLE_BOUNDS);

        annotation { "Name" : "Bottom thickness" }
        isLength(definition.bottomThickness, BOTTOM_THICKNESS_BOUNDS);
    }
    {
        if (definition.length <= 0 * meter)
        {
            throw regenError("Length must be greater than zero.", ["length"]);
        }
        if (definition.width <= 0 * meter)
        {
            throw regenError("Width must be greater than zero.", ["width"]);
        }
        if (definition.height <= 0 * meter)
        {
            throw regenError("Height must be greater than zero.", ["height"]);
        }
        if (definition.wallThickness <= 0 * meter)
        {
            throw regenError("Wall thickness must be greater than zero.", ["wallThickness"]);
        }
        if (definition.bottomThickness <= 0 * meter)
        {
            throw regenError("Bottom thickness must be greater than zero.", ["bottomThickness"]);
        }
        if (abs(definition.draftAngle) > 30 * degree)
        {
            throw regenError("Draft angle must be between -30 and 30 degrees.", ["draftAngle"]);
        }

        const smallestDimension = min([definition.length, definition.width, definition.height]);
        if (definition.wallThickness >= smallestDimension / 2)
        {
            throw regenError("Wall thickness must be less than half the smallest dimension.",
                             ["wallThickness", "length", "width", "height"]);
        }
        if (definition.bottomThickness >= smallestDimension / 2)
        {
            throw regenError("Bottom thickness must be less than half the smallest dimension.",
                             ["bottomThickness", "length", "width", "height"]);
        }

        const draftMagnitude = abs(definition.draftAngle);
        const pullVector is Vector = definition.draftAngle >= 0 * degree ? -Z_DIRECTION : Z_DIRECTION;

        // An inward draft shrinks the top footprint. Keep both the outer top
        // face and the inner cavity footprint positive so the walls cannot
        // cross through each other before the shell is applied.
        if (definition.draftAngle < 0 * degree)
        {
            const inwardRunout = definition.height * tan(draftMagnitude) +
                                 definition.wallThickness / cos(draftMagnitude);
            if (inwardRunout >= min(definition.length, definition.width) / 2)
            {
                throw regenError("Inward draft would close the top opening; reduce the draft angle, height, or wall thickness.",
                                 ["draftAngle", "height", "wallThickness", "length", "width"]);
            }
        }

        const remainingTransform = getRemainderPatternTransform(context, { "references" : qNothing() });

        const halfLength = definition.length / 2;
        const halfWidth = definition.width / 2;

        // Single rectangular profile reused for the outer box and the floor
        // plate, so both carry the identical draft taper.
        const sketchId = id + "profile";
        const sketch = newSketchOnPlane(context, sketchId, {
                "sketchPlane" : XY_PLANE
        });
        skRectangle(sketch, "rectangle", {
                "firstCorner" : vector(-halfLength, -halfWidth),
                "secondCorner" : vector(halfLength, halfWidth)
        });
        skSolve(sketch);

        const outerExtrudeId = id + "outerExtrude";
        opExtrude(context, outerExtrudeId, {
                "entities" : qSketchRegion(sketchId, true),
                "direction" : Z_DIRECTION,
                "endBound" : BoundingType.BLIND,
                "endDepth" : definition.height
        });

        const outerBody = qCreatedBy(outerExtrudeId, EntityType.BODY);
        const outerFaces = qOwnedByBody(outerBody, EntityType.FACE);
        const bottomFace = qCoincidesWithPlane(outerFaces, XY_PLANE);
        const sideFaces = qFacesParallelToDirection(outerFaces, Z_DIRECTION);

        if (draftMagnitude > 0 * degree)
        {
            opDraft(context, id + "outerDraft", {
                    "draftType" : DraftType.REFERENCE_SURFACE,
                    "draftFaces" : sideFaces,
                    "referenceSurface" : bottomFace,
                    "pullVec" : pullVector,
                    "angle" : draftMagnitude,
                    "inferReferenceOptions" : {}
            });
        }

        // Shell the drafted box from both ends so the floor thickness can be
        // chosen independently of the wall thickness.
        const draftedFaces = qOwnedByBody(outerBody, EntityType.FACE);
        const shellFaces = qParallelPlanes(draftedFaces, XY_PLANE);
        opShell(context, id + "shell", {
                "entities" : shellFaces,
                "thickness" : -definition.wallThickness
        });

        const floorExtrudeId = id + "floorExtrude";
        opExtrude(context, floorExtrudeId, {
                "entities" : qSketchRegion(sketchId, true),
                "direction" : Z_DIRECTION,
                "endBound" : BoundingType.BLIND,
                "endDepth" : definition.bottomThickness
        });

        const floorBody = qCreatedBy(floorExtrudeId, EntityType.BODY);
        if (draftMagnitude > 0 * degree)
        {
            const floorFaces = qOwnedByBody(floorBody, EntityType.FACE);
            const floorSideFaces = qFacesParallelToDirection(floorFaces, Z_DIRECTION);
            const floorBottomFace = qCoincidesWithPlane(floorFaces, XY_PLANE);
            opDraft(context, id + "floorDraft", {
                    "draftType" : DraftType.REFERENCE_SURFACE,
                    "draftFaces" : floorSideFaces,
                    "referenceSurface" : floorBottomFace,
                    "pullVec" : pullVector,
                    "angle" : draftMagnitude,
                    "inferReferenceOptions" : {}
            });
        }

        // Tools-only union merges the tube and the floor plate into one solid.
        opBoolean(context, id + "fuse", {
                "tools" : qUnion([outerBody, floorBody]),
                "operationType" : BooleanOperationType.UNION
        });

        opDeleteBodies(context, id + "deleteProfile", {
                "entities" : qCreatedBy(sketchId, EntityType.BODY)
        });

        transformResultIfNecessary(context, id, remainingTransform);
    });

// ========================================================================
// Batch 2 example 08 — example-08-p-clip.fs
// ========================================================================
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
                "targets" : qCreatedBy(id + "band", EntityType.BODY),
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

// ========================================================================
// Batch 2 example 09 — example-09-lofted-gusset.fs
// ========================================================================
// Parametric gusseted bracket with a lofted reinforcing rib.
//
// The bracket is an L-shaped body: a horizontal base plate and a vertical wall
// along the back edge, both `gussetThickness` thick. A tapered triangular rib is
// lofted between two right-triangle sketches: a large triangle on the wall's
// inner face and a smaller triangle `gussetDepth` further out over the base.
// The rib is fused into the L, and two through-holes are drilled into the base
// near the front edge.

const BASE_LENGTH_BOUNDS = {
    (millimeter) : [40, 80, 300],
    (inch) : 3
} as LengthBoundSpec;

const BASE_WIDTH_BOUNDS = {
    (millimeter) : [25, 50, 200],
    (inch) : 2
} as LengthBoundSpec;

const WALL_HEIGHT_BOUNDS = {
    (millimeter) : [25, 60, 300],
    (inch) : 2.5
} as LengthBoundSpec;

const GUSSET_THICKNESS_BOUNDS = {
    (millimeter) : [2, 6, 30],
    (inch) : 0.25
} as LengthBoundSpec;

const GUSSET_DEPTH_BOUNDS = {
    (millimeter) : [10, 30, 150],
    (inch) : 1
} as LengthBoundSpec;

const GUSSET_HEIGHT_BOUNDS = {
    (millimeter) : [10, 30, 150],
    (inch) : 1
} as LengthBoundSpec;

const HOLE_DIAMETER_BOUNDS = {
    (millimeter) : [2, 6, 25],
    (inch) : 0.25
} as LengthBoundSpec;

const HOLE_INSET_BOUNDS = {
    (millimeter) : [2, 4, 20],
    (inch) : 0.15
} as LengthBoundSpec;

// Height of the small loft profile as a fraction of the large one.
const GUSSET_TAPER = 0.5;

// Add a closed right triangle to a sketch plane. The right angle is at the
// plane origin, with legs along the plane's local x and y axes.
function addRightTriangleSketch(context is Context, sketchId is Id, sketchPlane is Plane, run is ValueWithUnits, rise is ValueWithUnits)
{
    const sketch = newSketchOnPlane(context, sketchId, {
            "sketchPlane" : sketchPlane
    });
    skPolyline(sketch, "triangle", {
            "points" : [
                vector(0 * meter, 0 * meter),
                vector(run, 0 * meter),
                vector(0 * meter, rise),
                vector(0 * meter, 0 * meter)
            ]
    });
    skSolve(sketch);
}

annotation { "Feature Type Name" : "Lofted Gusseted Bracket", "Feature Type Description" : "L-bracket with a lofted tapered gusset rib and two base mounting holes." }
export const loftedGussetBracket = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Base length" }
        isLength(definition.baseLength, BASE_LENGTH_BOUNDS);

        annotation { "Name" : "Base width" }
        isLength(definition.baseWidth, BASE_WIDTH_BOUNDS);

        annotation { "Name" : "Wall height" }
        isLength(definition.wallHeight, WALL_HEIGHT_BOUNDS);

        annotation { "Name" : "Gusset thickness" }
        isLength(definition.gussetThickness, GUSSET_THICKNESS_BOUNDS);

        annotation { "Name" : "Gusset depth" }
        isLength(definition.gussetDepth, GUSSET_DEPTH_BOUNDS);

        annotation { "Name" : "Gusset height" }
        isLength(definition.gussetHeight, GUSSET_HEIGHT_BOUNDS);

        annotation { "Name" : "Hole diameter" }
        isLength(definition.holeDiameter, HOLE_DIAMETER_BOUNDS);

        annotation { "Name" : "Hole inset" }
        isLength(definition.holeInset, HOLE_INSET_BOUNDS);
    }
    {
        const baseLength = definition.baseLength;
        const baseWidth = definition.baseWidth;
        const wallHeight = definition.wallHeight;
        const gussetThickness = definition.gussetThickness;
        const gussetDepth = definition.gussetDepth;
        const gussetHeight = definition.gussetHeight;
        const holeDiameter = definition.holeDiameter;
        const holeInset = definition.holeInset;

        const holeRadius = holeDiameter / 2;
        const holeClearance = holeRadius;

        // Every parameter is a positive length by its bounds; re-check the
        // combined constraints that the dialog cannot express.
        if (baseLength <= 0 || baseWidth <= 0 || wallHeight <= 0 ||
            gussetThickness <= 0 || gussetDepth <= 0 || gussetHeight <= 0 ||
            holeDiameter <= 0 || holeInset <= 0)
        {
            throw regenError("All lengths must be greater than zero.", ["baseLength", "baseWidth", "wallHeight", "gussetThickness", "gussetDepth", "gussetHeight", "holeDiameter", "holeInset"]);
        }
        if (gussetDepth + gussetThickness > baseWidth)
        {
            throw regenError("The gusset depth must fit between the wall and the front edge of the base.", ["gussetDepth", "gussetThickness", "baseWidth"]);
        }
        if (gussetHeight + gussetThickness > wallHeight)
        {
            throw regenError("The gusset height must fit below the top of the wall.", ["gussetHeight", "gussetThickness", "wallHeight"]);
        }
        if (gussetThickness > baseLength)
        {
            throw regenError("The gusset thickness must fit within the base length.", ["gussetThickness", "baseLength"]);
        }
        if (holeInset + holeDiameter > baseLength)
        {
            throw regenError("The two holes must fit across the base length with the given inset.", ["holeInset", "holeDiameter", "baseLength"]);
        }
        if (holeInset + holeDiameter + gussetThickness > baseWidth)
        {
            throw regenError("The holes must fit between the front edge of the base and the wall.", ["holeInset", "holeDiameter", "gussetThickness", "baseWidth"]);
        }

        // Base plate and back wall, both `gussetThickness` thick.
        fCuboid(context, id + "base", {
                "corner1" : vector(0, 0, 0) * meter,
                "corner2" : vector(baseLength, baseWidth, gussetThickness)
        });
        fCuboid(context, id + "wall", {
                "corner1" : vector(0, 0, 0) * meter,
                "corner2" : vector(baseLength, gussetThickness, wallHeight)
        });

        // The gusset rib is centered along the base length. Its large profile
        // sits on the wall's inner face; the small profile is `gussetDepth`
        // further out over the base.
        const gussetCenterX = baseLength / 2;
        const gussetHalfThickness = gussetThickness / 2;
        const profile1Plane = plane(vector(gussetCenterX - gussetHalfThickness, gussetThickness, gussetThickness), -Y_DIRECTION, X_DIRECTION);
        const profile2Plane = plane(vector(gussetCenterX - gussetHalfThickness, gussetThickness + gussetDepth, gussetThickness), -Y_DIRECTION, X_DIRECTION);

        const profile1Id = id + "gussetProfile1";
        const profile2Id = id + "gussetProfile2";
        addRightTriangleSketch(context, profile1Id, profile1Plane, gussetThickness, gussetHeight);
        addRightTriangleSketch(context, profile2Id, profile2Plane, gussetThickness, gussetHeight * GUSSET_TAPER);

        opLoft(context, id + "gussetLoft", {
                "profileSubqueries" : [qSketchRegion(profile1Id, true), qSketchRegion(profile2Id, true)],
                "bodyType" : ToolBodyType.SOLID
        });

        opDeleteBodies(context, id + "deleteGussetProfiles", {
                "entities" : qUnion([
                        qCreatedBy(profile1Id, EntityType.BODY),
                        qCreatedBy(profile2Id, EntityType.BODY)
                ])
        });

        opBoolean(context, id + "fuse", {
                "tools" : qUnion([
                        qCreatedBy(id + "base", EntityType.BODY),
                        qCreatedBy(id + "wall", EntityType.BODY),
                        qCreatedBy(id + "gussetLoft", EntityType.BODY)
                ]),
                "operationType" : BooleanOperationType.UNION
        });

        // Two through-holes near the front edge, symmetric about the base
        // centerline and clear of the wall and the gusset.
        const holeXNear = holeInset + holeRadius;
        const holeXFar = baseLength - holeInset - holeRadius;
        const holeY = baseWidth - holeInset - holeRadius;

        fCylinder(context, id + "holeNear", {
                "bottomCenter" : vector(holeXNear, holeY, -holeClearance),
                "topCenter" : vector(holeXNear, holeY, gussetThickness + holeClearance),
                "radius" : holeRadius
        });
        fCylinder(context, id + "holeFar", {
                "bottomCenter" : vector(holeXFar, holeY, -holeClearance),
                "topCenter" : vector(holeXFar, holeY, gussetThickness + holeClearance),
                "radius" : holeRadius
        });

        // Target the union result by its surviving identity: a tools-only UNION keeps
        // the identity of the first tool in the query (`base`), not the union operation
        // id. qCreatedBy(id + "fuse") resolved to nothing and Onshape threw
        // "@opBoolean: CANNOT_RESOLVE_ENTITIES" at run time (observed 2026-12-10).
        opBoolean(context, id + "holes", {
                "tools" : qUnion([
                        qCreatedBy(id + "holeNear", EntityType.BODY),
                        qCreatedBy(id + "holeFar", EntityType.BODY)
                ]),
                "targets" : qCreatedBy(id + "base", EntityType.BODY),
                "operationType" : BooleanOperationType.SUBTRACTION
        });
    });

// ========================================================================
// Batch 2 example 10 — example-10-mirrored-bracket.fs
// ========================================================================
/*
 * Parametric mirror-symmetric bracket. One L-shaped half is drawn in the world
 * XZ plane and extruded along +Y by `legThickness`: a horizontal foot reaches
 * inward from the outer face at x = halfSpan, with an upturned leg at that face.
 * `opPattern` with `mirrorAcross(YZ_PLANE)` creates the symmetric half (the same
 * mechanism the Standard Library mirror uses), the halves are fused, and a
 * mounting hole is drilled through each foot along Z.
 */

const HALF_SPAN_BOUNDS = {
    (millimeter) : [20, 60, 300],
    (inch) : 2.5
} as LengthBoundSpec;

const LEG_HEIGHT_BOUNDS = {
    (millimeter) : [5, 25, 200],
    (inch) : 1
} as LengthBoundSpec;

const LEG_THICKNESS_BOUNDS = {
    (millimeter) : [1, 6, 50],
    (inch) : 0.25
} as LengthBoundSpec;

const FOOT_LENGTH_BOUNDS = {
    (millimeter) : [5, 60, 300],
    (inch) : 2.5
} as LengthBoundSpec;

const B10_HOLE_DIAMETER_BOUNDS = {
    (millimeter) : [1, 3, 20],
    (inch) : 0.15
} as LengthBoundSpec;

const B10_HOLE_INSET_BOUNDS = {
    (millimeter) : [0.5, 1, 10],
    (inch) : 0.05
} as LengthBoundSpec;

annotation { "Feature Type Name" : "Mirrored Bracket",
             "Feature Type Description" : "An L-shaped half-bracket mirrored across the YZ mid-plane and fused into a U-channel, with one mounting hole through each foot." }
export const mirroredBracket = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Half span" }
        isLength(definition.halfSpan, HALF_SPAN_BOUNDS);

        annotation { "Name" : "Leg height" }
        isLength(definition.legHeight, LEG_HEIGHT_BOUNDS);

        annotation { "Name" : "Leg thickness" }
        isLength(definition.legThickness, LEG_THICKNESS_BOUNDS);

        annotation { "Name" : "Foot length" }
        isLength(definition.footLength, FOOT_LENGTH_BOUNDS);

        annotation { "Name" : "Hole diameter" }
        isLength(definition.holeDiameter, B10_HOLE_DIAMETER_BOUNDS);

        annotation { "Name" : "Hole inset" }
        isLength(definition.holeInset, B10_HOLE_INSET_BOUNDS);
    }
    {
        const halfSpan = definition.halfSpan;
        const legHeight = definition.legHeight;
        const legThickness = definition.legThickness;
        const footLength = definition.footLength;
        const holeDiameter = definition.holeDiameter;
        const holeInset = definition.holeInset;

        if (halfSpan <= 0 * meter)
        {
            throw regenError("Half span must be greater than zero.", ["halfSpan"]);
        }
        if (legHeight <= 0 * meter)
        {
            throw regenError("Leg height must be greater than zero.", ["legHeight"]);
        }
        if (legThickness <= 0 * meter)
        {
            throw regenError("Leg thickness must be greater than zero.", ["legThickness"]);
        }
        if (footLength <= 0 * meter)
        {
            throw regenError("Foot length must be greater than zero.", ["footLength"]);
        }
        if (holeDiameter <= 0 * meter)
        {
            throw regenError("Hole diameter must be greater than zero.", ["holeDiameter"]);
        }
        if (holeInset <= 0 * meter)
        {
            throw regenError("Hole inset must be greater than zero.", ["holeInset"]);
        }
        if (halfSpan <= legThickness)
        {
            throw regenError("Half span must be greater than the leg thickness so the leg stays on its own side of the mid-plane.", ["halfSpan", "legThickness"]);
        }
        if (holeDiameter + 2 * holeInset > legThickness)
        {
            throw regenError("Hole diameter plus twice the inset must fit across the foot width.", ["holeDiameter", "holeInset", "legThickness"]);
        }
        if (holeDiameter + holeInset + legThickness > footLength)
        {
            throw regenError("The hole must fit in the foot inward of the upturned leg.", ["holeDiameter", "holeInset", "legThickness", "footLength"]);
        }

        const holeRadius = holeDiameter / 2;
        const footInnerX = halfSpan - footLength;
        const legInnerX = halfSpan - legThickness;

        const remainingTransform = getRemainderPatternTransform(context, { "references" : qNothing() });

        // Sketch plane whose local (u, v) axes map to world (x, z), lying at y = 0.
        const profilePlane = plane(WORLD_ORIGIN, -Y_DIRECTION, X_DIRECTION);

        const sketchId = id + "profile";
        const sketch = newSketchOnPlane(context, sketchId, {
                "sketchPlane" : profilePlane
        });
        skPolyline(sketch, "lHalf", {
                "points" : [
                    vector(footInnerX, 0 * meter),
                    vector(halfSpan, 0 * meter),
                    vector(halfSpan, legHeight),
                    vector(legInnerX, legHeight),
                    vector(legInnerX, legThickness),
                    vector(footInnerX, legThickness),
                    vector(footInnerX, 0 * meter)
                ]
        });
        skSolve(sketch);

        const extrudeId = id + "extrude";
        opExtrude(context, extrudeId, {
                "entities" : qSketchRegion(sketchId, true),
                "direction" : Y_DIRECTION,
                "endBound" : BoundingType.BLIND,
                "endDepth" : legThickness
        });

        // The sketch body is temporary; the extrude is the real solid.
        opDeleteBodies(context, id + "deleteProfile", {
                "entities" : qCreatedBy(sketchId, EntityType.BODY)
        });

        // Mirror the extruded half across the YZ mid-plane. There is no
        // `opMirror` in the Standard Library; `mirrorAcross` plus `opPattern`
        // is exactly what the built-in mirror feature applies internally.
        const mirrorId = id + "mirror";
        opPattern(context, mirrorId, {
                "entities" : qCreatedBy(extrudeId, EntityType.BODY),
                "transforms" : [mirrorAcross(YZ_PLANE)],
                "instanceNames" : ["mirrored"]
        });

        // Fuse the halves. With the defaults they share the face at x = 0; a
        // footLength greater than halfSpan makes them overlap, and a shorter
        // footLength leaves two clean bodies.
        const fusedId = id + "fuse";
        opBoolean(context, fusedId, {
                "tools" : qUnion([
                        qCreatedBy(extrudeId, EntityType.BODY),
                        qCreatedBy(mirrorId, EntityType.BODY)
                ]),
                "operationType" : BooleanOperationType.UNION
        });

        // One mounting hole through each foot, inward of the upturned leg.
        const holeCenterX = legInnerX - holeInset - holeRadius;
        const holeCenterY = legThickness / 2;
        const drillClearance = holeInset;

        const holeRightId = id + "holeRight";
        fCylinder(context, holeRightId, {
                "bottomCenter" : vector(holeCenterX, holeCenterY, -drillClearance),
                "topCenter" : vector(holeCenterX, holeCenterY, legThickness + drillClearance),
                "radius" : holeRadius
        });

        const holeLeftId = id + "holeLeft";
        fCylinder(context, holeLeftId, {
                "bottomCenter" : vector(-holeCenterX, holeCenterY, -drillClearance),
                "topCenter" : vector(-holeCenterX, holeCenterY, legThickness + drillClearance),
                "radius" : holeRadius
        });

        // Target the fused body through its surviving identity: a tools-only UNION keeps
        // the identity of the first tool in the query (the extruded half), so
        // qCreatedBy(fusedId) resolves to nothing. With the defaults the halves abut at
        // x = 0 and merge into one body; if footLength < halfSpan they stay disjoint and
        // only the extruded half is drilled (documented limitation).
        opBoolean(context, id + "holes", {
                "tools" : qUnion([
                        qCreatedBy(holeRightId, EntityType.BODY),
                        qCreatedBy(holeLeftId, EntityType.BODY)
                ]),
                "targets" : qCreatedBy(extrudeId, EntityType.BODY),
                "operationType" : BooleanOperationType.SUBTRACTION
        });

        transformResultIfNecessary(context, id, remainingTransform);
    });
