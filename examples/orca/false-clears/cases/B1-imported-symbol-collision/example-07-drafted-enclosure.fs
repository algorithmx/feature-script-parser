FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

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
