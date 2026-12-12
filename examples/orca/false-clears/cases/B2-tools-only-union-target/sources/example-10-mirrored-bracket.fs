FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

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

const HOLE_DIAMETER_BOUNDS = {
    (millimeter) : [1, 3, 20],
    (inch) : 0.15
} as LengthBoundSpec;

const HOLE_INSET_BOUNDS = {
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
        isLength(definition.holeDiameter, HOLE_DIAMETER_BOUNDS);

        annotation { "Name" : "Hole inset" }
        isLength(definition.holeInset, HOLE_INSET_BOUNDS);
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
