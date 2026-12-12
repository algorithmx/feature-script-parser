FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

/*
 * ORCA robotic hand - core structural system, reverse engineered from
 * examples/orca/ORCA_v1.step (Autodesk Translation Framework, AP214).
 *
 * This module is the first slice of the conversion. It reconstructs the
 * well-characterized drivetrain elements at measured dimensions; organic
 * castings are added in later slices. Measured values come from an
 * OpenCASCADE 8.0.1 B-rep analysis of the STEP file (see
 * examples/notes/orca-step-conversion.md).
 */

/* Tip land spans about 26% of the angular pitch, each root land about 15%.
 * These reproduce the measured tip/root arc proportions of the 42-tooth gear
 * (2.2 degree tip land inside an 8.571 degree pitch). */
const TIP_LAND_FRACTION = 0.26;
const ROOT_LAND_FRACTION = 0.15;

/* Extra axial length on the boring tool so it clears both faces cleanly. */
const BORE_CLEARANCE = 1 * millimeter;

/* Optional placement offset, applied to every feature so several instances can
 * be laid out in one Part Studio. Defaults keep each part at its own origin. */
const OFFSET_X_BOUNDS =
{
    (meter) : [-0.2, 0, 0.2], (millimeter) : 0, (inch) : 0
} as LengthBoundSpec;

const OFFSET_Y_BOUNDS =
{
    (meter) : [-0.2, 0, 0.2], (millimeter) : 0, (inch) : 0
} as LengthBoundSpec;

const OFFSET_Z_BOUNDS =
{
    (meter) : [-0.2, 0, 0.2], (millimeter) : 0, (inch) : 0
} as LengthBoundSpec;

const TOOTH_COUNT_BOUNDS =
{
    (unitless) : [8, 42, 120]
} as IntegerBoundSpec;

const GEAR_TIP_DIAMETER_BOUNDS =
{
    (meter) : [0.004, 0.026274, 0.15], (millimeter) : 26.274, (inch) : 1.0345
} as LengthBoundSpec;

const GEAR_ROOT_DIAMETER_BOUNDS =
{
    (meter) : [0.002, 0.024710, 0.12], (millimeter) : 24.710, (inch) : 0.9728
} as LengthBoundSpec;

/* The measured inner boundary is a four-lobed opening spanning radii 8.1 to
 * 10.1 mm. A plain bore of radius 9.1 mm is the circular equivalent: it keeps
 * the modelled volume within about 3% of the measured 1499 mm^3. */
const GEAR_BORE_DIAMETER_BOUNDS =
{
    (meter) : [0.002, 0.018200, 0.10], (millimeter) : 18.200, (inch) : 0.7165
} as LengthBoundSpec;

const GEAR_THICKNESS_BOUNDS =
{
    (meter) : [0.001, 0.006200, 0.05], (millimeter) : 6.200, (inch) : 0.2441
} as LengthBoundSpec;

/*
 * Closed gear outline in the sketch plane: for every tooth, a root land, a
 * rising flank, a tip land, a falling flank, and the following root land.
 * Lands are drawn as chords; at these angular widths the sagitta is below
 * 0.002 mm, far under the STEP tolerance.
 */
function gearOutlinePoints(toothCount is number, tipRadius is ValueWithUnits, rootRadius is ValueWithUnits) returns array
{
    const pitch = 2 * PI * radian / toothCount;
    const tipLand = TIP_LAND_FRACTION * pitch;
    const rootLand = ROOT_LAND_FRACTION * pitch;
    var points = [];
    for (var i = 0; i < toothCount; i += 1)
    {
        const centre = i * pitch;
        const corners =
                [
                    [centre, rootRadius],
                    [centre + rootLand, rootRadius],
                    [centre + pitch / 2 - tipLand / 2, tipRadius],
                    [centre + pitch / 2 + tipLand / 2, tipRadius],
                    [centre + pitch - rootLand, rootRadius]
                ];
        for (var j = 0; j < 5; j += 1)
        {
            const angle = corners[j][0];
            const radius = corners[j][1];
            points = append(points, vector(radius * cos(angle), radius * sin(angle)));
        }
    }
    return points;
}

annotation { "Feature Type Name" : "ORCA 42T Drive Gear",
             "Feature Type Description" : "Annular 42-tooth spur gear from the ORCA hand carpals, with a central bore. Tip/root diameters and thickness are measured from ORCA_v1.step." }
export const orcaGear42 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Tooth count" }
        isInteger(definition.toothCount, TOOTH_COUNT_BOUNDS);

        annotation { "Name" : "Tip diameter" }
        isLength(definition.tipDiameter, GEAR_TIP_DIAMETER_BOUNDS);

        annotation { "Name" : "Root diameter" }
        isLength(definition.rootDiameter, GEAR_ROOT_DIAMETER_BOUNDS);

        annotation { "Name" : "Bore diameter" }
        isLength(definition.boreDiameter, GEAR_BORE_DIAMETER_BOUNDS);

        annotation { "Name" : "Thickness" }
        isLength(definition.thickness, GEAR_THICKNESS_BOUNDS);
        annotation { "Name" : "Offset X" }
        isLength(definition.offsetX, OFFSET_X_BOUNDS);

        annotation { "Name" : "Offset Y" }
        isLength(definition.offsetY, OFFSET_Y_BOUNDS);

        annotation { "Name" : "Offset Z" }
        isLength(definition.offsetZ, OFFSET_Z_BOUNDS);
    }
    {
        if (definition.toothCount < 3)
        {
            throw regenError("Tooth count must be at least three.", ["toothCount"]);
        }
        if (definition.tipDiameter <= definition.rootDiameter)
        {
            throw regenError("Tip diameter must exceed root diameter.",
                    ["tipDiameter", "rootDiameter"]);
        }
        if (definition.rootDiameter <= definition.boreDiameter)
        {
            throw regenError("Root diameter must exceed bore diameter.",
                    ["rootDiameter", "boreDiameter"]);
        }
        if (definition.thickness <= 0 * millimeter)
        {
            throw regenError("Thickness must be greater than zero.", ["thickness"]);
        }

        const origin = vector(definition.offsetX, definition.offsetY, definition.offsetZ);
        const tipRadius = definition.tipDiameter / 2;
        const rootRadius = definition.rootDiameter / 2;
        const points = gearOutlinePoints(definition.toothCount, tipRadius, rootRadius);

        const profileId = id + "profile";
        const profile = newSketchOnPlane(context, profileId, {
                "sketchPlane" : plane(origin, Z_DIRECTION)
        });
        const segmentCount = size(points);
        for (var i = 0; i < segmentCount; i += 1)
        {
            const next = (i + 1 == segmentCount) ? 0 : i + 1;
            skLineSegment(profile, "tooth" ~ i, {
                    "start" : points[i],
                    "end" : points[next]
            });
        }
        skSolve(profile);

        const extrudeId = id + "gear";
        opExtrude(context, extrudeId, {
                "entities" : qSketchRegion(profileId, true),
                "direction" : Z_DIRECTION,
                "endBound" : BoundingType.BLIND,
                "endDepth" : definition.thickness
        });

        // The extrude consumed the profile region; remove the remaining sketch body.
        opDeleteBodies(context, id + "deleteProfile", {
                "entities" : qCreatedBy(profileId, EntityType.BODY)
        });

        const boreToolId = id + "boreTool";
        fCylinder(context, boreToolId, {
                "bottomCenter" : origin + vector(0, 0, -1) * BORE_CLEARANCE,
                "topCenter" : origin + vector(0, 0, 1) * (definition.thickness + BORE_CLEARANCE),
                "radius" : definition.boreDiameter / 2
        });
        opBoolean(context, id + "bore", {
                "tools" : qCreatedBy(boreToolId, EntityType.BODY),
                "targets" : qCreatedBy(extrudeId, EntityType.BODY),
                "operationType" : BooleanOperationType.SUBTRACTION
        });
    });

const PINION_TOOTH_COUNT_BOUNDS =
{
    (unitless) : [8, 23, 120]
} as IntegerBoundSpec;

/* Only the toothed rim of the 23T pinion is modelled: radius 7.106 over
 * z 0.2..7.2, on a O4.0 bore. The real part also carries a O12.6 hub below the
 * rim and a O20.5 flange; see the work note. */
const PINION_TIP_DIAMETER_BOUNDS =
{
    (meter) : [0.004, 0.014212, 0.15], (millimeter) : 14.212, (inch) : 0.5595
} as LengthBoundSpec;

const PINION_ROOT_DIAMETER_BOUNDS =
{
    (meter) : [0.002, 0.012606, 0.12], (millimeter) : 12.606, (inch) : 0.4963
} as LengthBoundSpec;

const PINION_BORE_DIAMETER_BOUNDS =
{
    (meter) : [0.001, 0.004000, 0.08], (millimeter) : 4.000, (inch) : 0.1575
} as LengthBoundSpec;

const PINION_THICKNESS_BOUNDS =
{
    (meter) : [0.001, 0.007000, 0.06], (millimeter) : 7.000, (inch) : 0.2756
} as LengthBoundSpec;

annotation { "Feature Type Name" : "ORCA 23T Pinion",
             "Feature Type Description" : "23-tooth pinion from the ORCA carpals drive train. Tip and root diameters and thickness are measured from ORCA_v1.step; the flanks are approximated." }
export const orcaPinion23 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Tooth count" }
        isInteger(definition.toothCount, PINION_TOOTH_COUNT_BOUNDS);

        annotation { "Name" : "Tip diameter" }
        isLength(definition.tipDiameter, PINION_TIP_DIAMETER_BOUNDS);

        annotation { "Name" : "Root diameter" }
        isLength(definition.rootDiameter, PINION_ROOT_DIAMETER_BOUNDS);

        annotation { "Name" : "Bore diameter" }
        isLength(definition.boreDiameter, PINION_BORE_DIAMETER_BOUNDS);

        annotation { "Name" : "Thickness" }
        isLength(definition.thickness, PINION_THICKNESS_BOUNDS);
        annotation { "Name" : "Offset X" }
        isLength(definition.offsetX, OFFSET_X_BOUNDS);

        annotation { "Name" : "Offset Y" }
        isLength(definition.offsetY, OFFSET_Y_BOUNDS);

        annotation { "Name" : "Offset Z" }
        isLength(definition.offsetZ, OFFSET_Z_BOUNDS);
    }
    {
        if (definition.toothCount < 3)
        {
            throw regenError("Tooth count must be at least three.", ["toothCount"]);
        }
        if (definition.tipDiameter <= definition.rootDiameter)
        {
            throw regenError("Tip diameter must exceed root diameter.",
                    ["tipDiameter", "rootDiameter"]);
        }
        if (definition.rootDiameter <= definition.boreDiameter)
        {
            throw regenError("Root diameter must exceed bore diameter.",
                    ["rootDiameter", "boreDiameter"]);
        }
        if (definition.thickness <= 0 * millimeter)
        {
            throw regenError("Thickness must be greater than zero.", ["thickness"]);
        }

        const origin = vector(definition.offsetX, definition.offsetY, definition.offsetZ);
        const points = gearOutlinePoints(definition.toothCount, definition.tipDiameter / 2, definition.rootDiameter / 2);

        const profileId = id + "profile";
        const profile = newSketchOnPlane(context, profileId, {
                "sketchPlane" : plane(origin, Z_DIRECTION)
        });
        const segmentCount = size(points);
        for (var i = 0; i < segmentCount; i += 1)
        {
            const next = (i + 1 == segmentCount) ? 0 : i + 1;
            skLineSegment(profile, "tooth" ~ i, {
                    "start" : points[i],
                    "end" : points[next]
            });
        }
        skSolve(profile);

        const extrudeId = id + "pinion";
        opExtrude(context, extrudeId, {
                "entities" : qSketchRegion(profileId, true),
                "direction" : Z_DIRECTION,
                "endBound" : BoundingType.BLIND,
                "endDepth" : definition.thickness
        });

        opDeleteBodies(context, id + "deleteProfile", {
                "entities" : qCreatedBy(profileId, EntityType.BODY)
        });

        const boreToolId = id + "boreTool";
        fCylinder(context, boreToolId, {
                "bottomCenter" : origin + vector(0, 0, -1) * BORE_CLEARANCE,
                "topCenter" : origin + vector(0, 0, 1) * (definition.thickness + BORE_CLEARANCE),
                "radius" : definition.boreDiameter / 2
        });
        opBoolean(context, id + "bore", {
                "tools" : qCreatedBy(boreToolId, EntityType.BODY),
                "targets" : qCreatedBy(extrudeId, EntityType.BODY),
                "operationType" : BooleanOperationType.SUBTRACTION
        });
    });

const BLANK_WIDTH_BOUNDS =
{
    (meter) : [0.02, 0.10454, 0.3], (millimeter) : 104.54, (inch) : 4.1157
} as LengthBoundSpec;

const BLANK_DEPTH_BOUNDS =
{
    (meter) : [0.01, 0.05424, 0.2], (millimeter) : 54.24, (inch) : 2.1354
} as LengthBoundSpec;

const BLANK_HEIGHT_BOUNDS =
{
    (meter) : [0.02, 0.10070, 0.3], (millimeter) : 100.70, (inch) : 3.9646
} as LengthBoundSpec;

const BLANK_CORNER_RADIUS_BOUNDS =
{
    (meter) : [0.0005, 0.006, 0.02], (millimeter) : 6, (inch) : 0.2362
} as LengthBoundSpec;

/* Bounding-box minimum corner of the R-Carpals palm body, measured from the
 * STEP file. The blank is placed to occupy exactly that measured envelope. */
const CARPAL_BLANK_ORIGIN = vector(-51.47, -31.46, -48.13) * millimeter;

annotation { "Feature Type Name" : "ORCA Carpal Core Blank",
             "Feature Type Description" : "Rounded rectangular blank matching the measured bounding envelope of the R-Carpals palm body. Envelope stand-in only: the as-designed casting has ribs, pockets and organic faces that this slice does not reproduce." }
export const orcaCarpalBlank = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Width (X)" }
        isLength(definition.width, BLANK_WIDTH_BOUNDS);

        annotation { "Name" : "Depth (Y)" }
        isLength(definition.depth, BLANK_DEPTH_BOUNDS);

        annotation { "Name" : "Height (Z)" }
        isLength(definition.height, BLANK_HEIGHT_BOUNDS);

        annotation { "Name" : "Corner radius" }
        isLength(definition.cornerRadius, BLANK_CORNER_RADIUS_BOUNDS);
        annotation { "Name" : "Offset X" }
        isLength(definition.offsetX, OFFSET_X_BOUNDS);

        annotation { "Name" : "Offset Y" }
        isLength(definition.offsetY, OFFSET_Y_BOUNDS);

        annotation { "Name" : "Offset Z" }
        isLength(definition.offsetZ, OFFSET_Z_BOUNDS);
    }
    {
        const origin = vector(definition.offsetX, definition.offsetY, definition.offsetZ);
        const shortestSide = min(definition.width, min(definition.depth, definition.height));
        if (definition.cornerRadius <= 0 * millimeter)
        {
            throw regenError("Corner radius must be greater than zero.", ["cornerRadius"]);
        }
        if (definition.cornerRadius >= shortestSide / 2)
        {
            throw regenError("Corner radius must be less than half the shortest side.",
                    ["cornerRadius", "width", "depth", "height"]);
        }

        const blankId = id + "blank";
        fCuboid(context, blankId, {
                "corner1" : CARPAL_BLANK_ORIGIN + origin,
                "corner2" : CARPAL_BLANK_ORIGIN + origin + vector(definition.width, definition.depth, definition.height)
        });
        opFillet(context, id + "cornerFillet", {
                "entities" : qCreatedBy(blankId, EntityType.EDGE),
                "radius" : definition.cornerRadius
        });
    });

const SPACER_OUTER_DIAMETER_BOUNDS =
{
    (meter) : [0.002, 0.008, 0.05], (millimeter) : 8, (inch) : 0.3150
} as LengthBoundSpec;

const SPACER_THICKNESS_BOUNDS =
{
    (meter) : [0.001, 0.003, 0.03], (millimeter) : 3, (inch) : 0.1181
} as LengthBoundSpec;

const SPACER_BORE_DIAMETER_BOUNDS =
{
    (meter) : [0.0005, 0.004, 0.02], (millimeter) : 4, (inch) : 0.1575
} as LengthBoundSpec;

const SPACER_RECESS_DIAMETER_BOUNDS =
{
    (meter) : [0.002, 0.0076, 0.04], (millimeter) : 7.6, (inch) : 0.2992
} as LengthBoundSpec;

const SPACER_RECESS_DEPTH_BOUNDS =
{
    (meter) : [0.00005, 0.0001, 0.001], (millimeter) : 0.1, (inch) : 0.0039
} as LengthBoundSpec;

/* Reconstructed exactly from `4x8x3 v3`: an 8 x 3 spacer flange with a 4 mm
 * through bore and a 0.1 mm deep annular recess on each flat face, spanning
 * radii 2.2 to 3.8 mm. The part occurs ten times across the finger chains.
 * Modelled centred on the world origin, axis on Z, matching its STEP frame. */
annotation { "Feature Type Name" : "ORCA Spacer Flange 8x4x3",
             "Feature Type Description" : "ORCA 4x8x3 standoff: O8 x 3 flange, O4 through bore, 0.1 mm face recesses. Measured from ORCA_v1.step." }
export const orcaSpacer8x4x3 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Outer diameter" }
        isLength(definition.outerDiameter, SPACER_OUTER_DIAMETER_BOUNDS);

        annotation { "Name" : "Thickness" }
        isLength(definition.thickness, SPACER_THICKNESS_BOUNDS);

        annotation { "Name" : "Bore diameter" }
        isLength(definition.boreDiameter, SPACER_BORE_DIAMETER_BOUNDS);

        annotation { "Name" : "Recess diameter" }
        isLength(definition.recessDiameter, SPACER_RECESS_DIAMETER_BOUNDS);

        annotation { "Name" : "Recess depth" }
        isLength(definition.recessDepth, SPACER_RECESS_DEPTH_BOUNDS);
        annotation { "Name" : "Offset X" }
        isLength(definition.offsetX, OFFSET_X_BOUNDS);

        annotation { "Name" : "Offset Y" }
        isLength(definition.offsetY, OFFSET_Y_BOUNDS);

        annotation { "Name" : "Offset Z" }
        isLength(definition.offsetZ, OFFSET_Z_BOUNDS);
    }
    {
        if (definition.outerDiameter <= definition.recessDiameter ||
            definition.recessDiameter <= definition.boreDiameter)
        {
            throw regenError("Diameters must satisfy outer > recess > bore.",
                    ["outerDiameter", "recessDiameter", "boreDiameter"]);
        }
        if (definition.recessDepth <= 0 * millimeter ||
            definition.recessDepth >= definition.thickness / 2)
        {
            throw regenError("Recess depth must be positive and less than half the thickness.",
                    ["recessDepth", "thickness"]);
        }

        const origin = vector(definition.offsetX, definition.offsetY, definition.offsetZ);
        const half = definition.thickness / 2;
        const bodyId = id + "body";
        fCylinder(context, bodyId, {
                "bottomCenter" : origin + vector(0, 0, -1) * half,
                "topCenter" : origin + vector(0, 0, 1) * half,
                "radius" : definition.outerDiameter / 2
        });

        const boreToolId = id + "boreTool";
        fCylinder(context, boreToolId, {
                "bottomCenter" : origin + vector(0, 0, -1) * (half + BORE_CLEARANCE),
                "topCenter" : origin + vector(0, 0, 1) * (half + BORE_CLEARANCE),
                "radius" : definition.boreDiameter / 2
        });

        const recessTopId = id + "recessTopTool";
        fCylinder(context, recessTopId, {
                "bottomCenter" : origin + vector(0, 0, 1) * (half - definition.recessDepth),
                "topCenter" : origin + vector(0, 0, 1) * (half + BORE_CLEARANCE),
                "radius" : definition.recessDiameter / 2
        });

        const recessBottomId = id + "recessBottomTool";
        fCylinder(context, recessBottomId, {
                "bottomCenter" : origin + vector(0, 0, -1) * (half + BORE_CLEARANCE),
                "topCenter" : origin + vector(0, 0, -1) * (half - definition.recessDepth),
                "radius" : definition.recessDiameter / 2
        });

        opBoolean(context, id + "pockets", {
                "tools" : qUnion([
                        qCreatedBy(boreToolId, EntityType.BODY),
                        qCreatedBy(recessTopId, EntityType.BODY),
                        qCreatedBy(recessBottomId, EntityType.BODY)
                ]),
                "targets" : qCreatedBy(bodyId, EntityType.BODY),
                "operationType" : BooleanOperationType.SUBTRACTION
        });
    });

/* Reconstructed exactly from `RatchetRing-combined v8`: a 21 x 2 ring whose
 * bore is a 30-tooth internal ratchet profile (tip radius 8.953, root radius
 * 8.162, root 4.83 degrees past each tip). Every face is planar except the
 * outer cylinder, so the traced polygon reproduces the part. */
const RING_OUTER_DIAMETER_BOUNDS =
{
    (meter) : [0.004, 0.021, 0.1], (millimeter) : 21, (inch) : 0.8268
} as LengthBoundSpec;

const RING_BORE_TIP_DIAMETER_BOUNDS =
{
    (meter) : [0.002, 0.017906, 0.08], (millimeter) : 17.906, (inch) : 0.7050
} as LengthBoundSpec;

const RING_BORE_ROOT_DIAMETER_BOUNDS =
{
    (meter) : [0.002, 0.016324, 0.08], (millimeter) : 16.324, (inch) : 0.6427
} as LengthBoundSpec;

const RING_TOOTH_COUNT_BOUNDS =
{
    (unitless) : [6, 30, 96]
} as IntegerBoundSpec;

const RING_ROOT_OFFSET_BOUNDS =
{
    (degree) : [0.1, 4.83, 11.9], (radian) : 0.0843
} as AngleBoundSpec;

const RING_THICKNESS_BOUNDS =
{
    (meter) : [0.001, 0.002, 0.02], (millimeter) : 2, (inch) : 0.0787
} as LengthBoundSpec;

annotation { "Feature Type Name" : "ORCA Ratchet Ring 30T",
             "Feature Type Description" : "O21 x 2 ring with a 30-tooth internal ratchet bore, measured exactly from ORCA_v1.step." }
export const orcaRatchetRing = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Outer diameter" }
        isLength(definition.outerDiameter, RING_OUTER_DIAMETER_BOUNDS);

        annotation { "Name" : "Bore tip diameter" }
        isLength(definition.boreTipDiameter, RING_BORE_TIP_DIAMETER_BOUNDS);

        annotation { "Name" : "Bore root diameter" }
        isLength(definition.boreRootDiameter, RING_BORE_ROOT_DIAMETER_BOUNDS);

        annotation { "Name" : "Tooth count" }
        isInteger(definition.toothCount, RING_TOOTH_COUNT_BOUNDS);

        annotation { "Name" : "Root offset angle" }
        isAngle(definition.rootOffsetAngle, RING_ROOT_OFFSET_BOUNDS);

        annotation { "Name" : "Thickness" }
        isLength(definition.thickness, RING_THICKNESS_BOUNDS);
        annotation { "Name" : "Offset X" }
        isLength(definition.offsetX, OFFSET_X_BOUNDS);

        annotation { "Name" : "Offset Y" }
        isLength(definition.offsetY, OFFSET_Y_BOUNDS);

        annotation { "Name" : "Offset Z" }
        isLength(definition.offsetZ, OFFSET_Z_BOUNDS);
    }
    {
        if (definition.outerDiameter <= definition.boreTipDiameter ||
            definition.boreTipDiameter <= definition.boreRootDiameter)
        {
            throw regenError("Diameters must satisfy outer > bore tip > bore root.",
                    ["outerDiameter", "boreTipDiameter", "boreRootDiameter"]);
        }
        const origin = vector(definition.offsetX, definition.offsetY, definition.offsetZ);
        const pitch = 360 * degree / definition.toothCount;
        if (definition.rootOffsetAngle <= 0 * degree ||
            definition.rootOffsetAngle >= pitch)
        {
            throw regenError("Root offset angle must lie inside one tooth pitch.",
                    ["rootOffsetAngle", "toothCount"]);
        }

        const tipRadius = definition.boreTipDiameter / 2;
        const rootRadius = definition.boreRootDiameter / 2;
        var borePoints = [];
        for (var i = 0; i < definition.toothCount; i += 1)
        {
            const centre = i * pitch;
            borePoints = append(borePoints, vector(tipRadius * cos(centre), tipRadius * sin(centre)));
            borePoints = append(borePoints, vector(rootRadius * cos(centre + definition.rootOffsetAngle),
                    rootRadius * sin(centre + definition.rootOffsetAngle)));
        }

        // The STEP part spans z -2..0; the profile is drawn on its bottom plane.
        const profileId = id + "profile";
        const profile = newSketchOnPlane(context, profileId, {
                "sketchPlane" : plane(origin + vector(0, 0, -1) * definition.thickness, Z_DIRECTION)
        });
        skCircle(profile, "outer", {
                "center" : vector(0, 0) * meter,
                "radius" : definition.outerDiameter / 2
        });
        const segmentCount = size(borePoints);
        for (var i = 0; i < segmentCount; i += 1)
        {
            const next = (i + 1 == segmentCount) ? 0 : i + 1;
            skLineSegment(profile, "tooth" ~ i, {
                    "start" : borePoints[i],
                    "end" : borePoints[next]
            });
        }
        skSolve(profile);

        const extrudeId = id + "ring";
        opExtrude(context, extrudeId, {
                "entities" : qSketchRegion(profileId, true),
                "direction" : Z_DIRECTION,
                "endBound" : BoundingType.BLIND,
                "endDepth" : definition.thickness
        });
        opDeleteBodies(context, id + "deleteProfile", {
                "entities" : qCreatedBy(profileId, EntityType.BODY)
        });
    });

/* Pulley flange from `Pulley_Base v9`: O20.5 x 7 disc, a 9.5 mm rounded-square
 * central bore (corner R1.0), four O2.4 through-holes on a O16 bolt circle, four
 * O2.0 through-holes at (+-3.75, +-3.75), and four O3.9 counterbores 3.3 mm deep
 * on the bolt circle. All thirteen cylindrical faces of the STEP solid are
 * accounted for. The STEP axis is Y; this feature builds along Z, centred on
 * the origin, and the flared front opening of the real part is simplified to
 * plain counterbores. */
const PULLEY_OUTER_DIAMETER_BOUNDS =
{
    (meter) : [0.01, 0.0205, 0.1], (millimeter) : 20.5, (inch) : 0.8071
} as LengthBoundSpec;

const PULLEY_THICKNESS_BOUNDS =
{
    (meter) : [0.002, 0.007, 0.05], (millimeter) : 7, (inch) : 0.2756
} as LengthBoundSpec;

const PULLEY_BORE_SIZE_BOUNDS =
{
    (meter) : [0.002, 0.0095, 0.09], (millimeter) : 9.5, (inch) : 0.3740
} as LengthBoundSpec;

const PULLEY_BORE_CORNER_RADIUS_BOUNDS =
{
    (meter) : [0.0002, 0.001, 0.004], (millimeter) : 1.0, (inch) : 0.0394
} as LengthBoundSpec;

const PULLEY_BOLT_HOLE_DIAMETER_BOUNDS =
{
    (meter) : [0.0005, 0.0024, 0.01], (millimeter) : 2.4, (inch) : 0.0945
} as LengthBoundSpec;

const PULLEY_BOLT_CIRCLE_DIAMETER_BOUNDS =
{
    (meter) : [0.004, 0.016, 0.08], (millimeter) : 16, (inch) : 0.6299
} as LengthBoundSpec;

const PULLEY_SMALL_HOLE_DIAMETER_BOUNDS =
{
    (meter) : [0.0005, 0.002, 0.01], (millimeter) : 2.0, (inch) : 0.0787
} as LengthBoundSpec;

const PULLEY_SMALL_HOLE_PITCH_BOUNDS =
{
    (meter) : [0.002, 0.0075, 0.06], (millimeter) : 7.5, (inch) : 0.2953
} as LengthBoundSpec;

const PULLEY_COUNTERBORE_DIAMETER_BOUNDS =
{
    (meter) : [0.002, 0.0039, 0.02], (millimeter) : 3.9, (inch) : 0.1535
} as LengthBoundSpec;

const PULLEY_COUNTERBORE_DEPTH_BOUNDS =
{
    (meter) : [0.0005, 0.0033, 0.006], (millimeter) : 3.3, (inch) : 0.1299
} as LengthBoundSpec;

annotation { "Feature Type Name" : "ORCA Pulley Flange",
             "Feature Type Description" : "O20.5 x 7 pulley flange with a rounded-square central bore, bolt circle and counterbores. Measured from ORCA_v1.step; front flare simplified." }
export const orcaPulleyFlange = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Outer diameter" }
        isLength(definition.outerDiameter, PULLEY_OUTER_DIAMETER_BOUNDS);

        annotation { "Name" : "Thickness" }
        isLength(definition.thickness, PULLEY_THICKNESS_BOUNDS);

        annotation { "Name" : "Central bore size" }
        isLength(definition.boreSize, PULLEY_BORE_SIZE_BOUNDS);

        annotation { "Name" : "Bore corner radius" }
        isLength(definition.boreCornerRadius, PULLEY_BORE_CORNER_RADIUS_BOUNDS);

        annotation { "Name" : "Bolt hole diameter" }
        isLength(definition.boltHoleDiameter, PULLEY_BOLT_HOLE_DIAMETER_BOUNDS);

        annotation { "Name" : "Bolt circle diameter" }
        isLength(definition.boltCircleDiameter, PULLEY_BOLT_CIRCLE_DIAMETER_BOUNDS);

        annotation { "Name" : "Small hole diameter" }
        isLength(definition.smallHoleDiameter, PULLEY_SMALL_HOLE_DIAMETER_BOUNDS);

        annotation { "Name" : "Small hole pitch" }
        isLength(definition.smallHolePitch, PULLEY_SMALL_HOLE_PITCH_BOUNDS);

        annotation { "Name" : "Counterbore diameter" }
        isLength(definition.counterboreDiameter, PULLEY_COUNTERBORE_DIAMETER_BOUNDS);

        annotation { "Name" : "Counterbore depth" }
        isLength(definition.counterboreDepth, PULLEY_COUNTERBORE_DEPTH_BOUNDS);
        annotation { "Name" : "Offset X" }
        isLength(definition.offsetX, OFFSET_X_BOUNDS);

        annotation { "Name" : "Offset Y" }
        isLength(definition.offsetY, OFFSET_Y_BOUNDS);

        annotation { "Name" : "Offset Z" }
        isLength(definition.offsetZ, OFFSET_Z_BOUNDS);
    }
    {
        const origin = vector(definition.offsetX, definition.offsetY, definition.offsetZ);
        const outerRadius = definition.outerDiameter / 2;
        const boltRadius = definition.boltCircleDiameter / 2;
        if (boltRadius + definition.counterboreDiameter / 2 >= outerRadius)
        {
            throw regenError("Counterbores must fit inside the outer diameter.",
                    ["boltCircleDiameter", "counterboreDiameter", "outerDiameter"]);
        }
        if (definition.boreCornerRadius > definition.boreSize / 2)
        {
            throw regenError("Bore corner radius must not exceed half the bore size.",
                    ["boreCornerRadius", "boreSize"]);
        }
        if (definition.counterboreDepth >= definition.thickness)
        {
            throw regenError("Counterbore depth must be less than the thickness.",
                    ["counterboreDepth", "thickness"]);
        }

        const half = definition.thickness / 2;
        const bodyId = id + "body";
        fCylinder(context, bodyId, {
                "bottomCenter" : origin + vector(0, 0, -1) * half,
                "topCenter" : origin + vector(0, 0, 1) * half,
                "radius" : outerRadius
        });

        var tools = [];

        // Rounded-square central bore, drawn on a plane just below the disc.
        const side = definition.boreSize / 2;
        const corner = definition.boreCornerRadius;
        const straight = side - corner;
        const diagonal = cos(45 * degree);
        const boreProfileId = id + "boreProfile";
        const boreProfile = newSketchOnPlane(context, boreProfileId, {
                "sketchPlane" : plane(origin + vector(0, 0, -1) * (half + BORE_CLEARANCE), Z_DIRECTION)
        });
        skLineSegment(boreProfile, "bottom", {
                "start" : vector(-straight, -side), "end" : vector(straight, -side)
        });
        skArc(boreProfile, "bottomRight", {
                "start" : vector(straight, -side),
                "mid" : vector(straight + corner * diagonal, -straight - corner * diagonal),
                "end" : vector(side, -straight)
        });
        skLineSegment(boreProfile, "right", {
                "start" : vector(side, -straight), "end" : vector(side, straight)
        });
        skArc(boreProfile, "topRight", {
                "start" : vector(side, straight),
                "mid" : vector(straight + corner * diagonal, straight + corner * diagonal),
                "end" : vector(straight, side)
        });
        skLineSegment(boreProfile, "top", {
                "start" : vector(straight, side), "end" : vector(-straight, side)
        });
        skArc(boreProfile, "topLeft", {
                "start" : vector(-straight, side),
                "mid" : vector(-straight - corner * diagonal, straight + corner * diagonal),
                "end" : vector(-side, straight)
        });
        skLineSegment(boreProfile, "left", {
                "start" : vector(-side, straight), "end" : vector(-side, -straight)
        });
        skArc(boreProfile, "bottomLeft", {
                "start" : vector(-side, -straight),
                "mid" : vector(-straight - corner * diagonal, -straight - corner * diagonal),
                "end" : vector(-straight, -side)
        });
        skSolve(boreProfile);
        const boreExtrudeId = id + "boreExtrude";
        opExtrude(context, boreExtrudeId, {
                "entities" : qSketchRegion(boreProfileId, true),
                "direction" : Z_DIRECTION,
                "endBound" : BoundingType.BLIND,
                "endDepth" : definition.thickness + 2 * BORE_CLEARANCE
        });
        opDeleteBodies(context, id + "deleteBoreProfile", {
                "entities" : qCreatedBy(boreProfileId, EntityType.BODY)
        });
        tools = append(tools, qCreatedBy(boreExtrudeId, EntityType.BODY));

        // Four bolt holes and their counterbores, on the X and Y axes.
        for (var i = 0; i < 4; i += 1)
        {
            const angle = i * 90 * degree;
            const cx = boltRadius * cos(angle);
            const cy = boltRadius * sin(angle);

            const holeId = id + ("boltHole" ~ i);
            fCylinder(context, holeId, {
                    "bottomCenter" : origin + vector(cx, cy, -1 * (half + BORE_CLEARANCE)),
                    "topCenter" : origin + vector(cx, cy, 1 * (half + BORE_CLEARANCE)),
                    "radius" : definition.boltHoleDiameter / 2
            });
            tools = append(tools, qCreatedBy(holeId, EntityType.BODY));

            const cbId = id + ("counterbore" ~ i);
            fCylinder(context, cbId, {
                    "bottomCenter" : origin + vector(cx, cy, 1 * (half - definition.counterboreDepth)),
                    "topCenter" : origin + vector(cx, cy, 1 * (half + BORE_CLEARANCE)),
                    "radius" : definition.counterboreDiameter / 2
            });
            tools = append(tools, qCreatedBy(cbId, EntityType.BODY));
        }

        // Four small holes on the diagonals.
        const offset = definition.smallHolePitch / 2;
        for (var i = 0; i < 4; i += 1)
        {
            const sx = (i % 2 == 0) ? -offset : offset;
            const sy = (i < 2) ? -offset : offset;
            const holeId = id + ("smallHole" ~ i);
            fCylinder(context, holeId, {
                    "bottomCenter" : origin + vector(sx, sy, -1 * (half + BORE_CLEARANCE)),
                    "topCenter" : origin + vector(sx, sy, 1 * (half + BORE_CLEARANCE)),
                    "radius" : definition.smallHoleDiameter / 2
            });
            tools = append(tools, qCreatedBy(holeId, EntityType.BODY));
        }

        opBoolean(context, id + "cut", {
                "tools" : qUnion(tools),
                "targets" : qCreatedBy(bodyId, EntityType.BODY),
                "operationType" : BooleanOperationType.SUBTRACTION
        });
    });
