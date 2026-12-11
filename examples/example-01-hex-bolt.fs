FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// Dialog bounds. The first unit entry sets the minimum, default and maximum;
// the later entries only override the default shown for that unit.
const SHANK_DIAMETER_BOUNDS =
{
    (meter) : [0.001, 0.008, 0.05],
    (millimeter) : 8,
    (inch) : 0.315
} as LengthBoundSpec;

const SHANK_LENGTH_BOUNDS =
{
    (meter) : [0.001, 0.025, 0.2],
    (millimeter) : 25,
    (inch) : 1.0
} as LengthBoundSpec;

const HEAD_SIZE_ACROSS_FLATS_BOUNDS =
{
    (meter) : [0.003, 0.013, 0.1],
    (millimeter) : 13,
    (inch) : 0.5
} as LengthBoundSpec;

const HEAD_HEIGHT_BOUNDS =
{
    (meter) : [0.001, 0.006, 0.05],
    (millimeter) : 6,
    (inch) : 0.25
} as LengthBoundSpec;

const HEAD_CHAMFER_BOUNDS =
{
    (meter) : [0.0002, 0.001, 0.01],
    (millimeter) : 1,
    (inch) : 0.04
} as LengthBoundSpec;

annotation { "Feature Type Name" : "Hex Head Bolt" }
export const hexBolt = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Shank diameter" }
        isLength(definition.shankDiameter, SHANK_DIAMETER_BOUNDS);

        annotation { "Name" : "Shank length" }
        isLength(definition.shankLength, SHANK_LENGTH_BOUNDS);

        annotation { "Name" : "Head size across flats" }
        isLength(definition.headSizeAcrossFlats, HEAD_SIZE_ACROSS_FLATS_BOUNDS);

        annotation { "Name" : "Head height" }
        isLength(definition.headHeight, HEAD_HEIGHT_BOUNDS);

        annotation { "Name" : "Head chamfer" }
        isLength(definition.headChamfer, HEAD_CHAMFER_BOUNDS);
    }
    {
        if (definition.shankDiameter <= 0 * millimeter ||
            definition.shankLength <= 0 * millimeter ||
            definition.headSizeAcrossFlats <= 0 * millimeter ||
            definition.headHeight <= 0 * millimeter ||
            definition.headChamfer <= 0 * millimeter)
        {
            throw regenError("All lengths must be greater than zero.",
                    ["shankDiameter", "shankLength", "headSizeAcrossFlats", "headHeight", "headChamfer"]);
        }

        // The hexagon's inscribed circle must contain the shank cross-section.
        if (definition.headSizeAcrossFlats <= definition.shankDiameter)
        {
            throw regenError("Head size across flats must be greater than the shank diameter.",
                    ["headSizeAcrossFlats", "shankDiameter"]);
        }

        // Keep the chamfer clear of the head's mid-height and of the hexagon center.
        if (definition.headChamfer >= definition.headHeight / 2)
        {
            throw regenError("Head chamfer must be less than half the head height.",
                    ["headChamfer", "headHeight"]);
        }
        if (definition.headChamfer >= definition.headSizeAcrossFlats / 2)
        {
            throw regenError("Head chamfer must be less than half the head size across flats.",
                    ["headChamfer", "headSizeAcrossFlats"]);
        }

        // A regular hexagon's circumradius is its across-flats size divided by sqrt(3).
        const hexagonCircumradius = definition.headSizeAcrossFlats / sqrt(3);
        const headTop = definition.shankLength + definition.headHeight;

        // Cylindrical shank, from the origin up to the underside of the head.
        fCylinder(context, id + "shank", {
                "bottomCenter" : vector(0, 0, 0) * meter,
                "topCenter" : vector(0, 0, 1) * definition.shankLength,
                "radius" : definition.shankDiameter / 2
        });

        // Hexagonal head profile on the plane where the shank ends.
        const headProfileId = id + "headProfile";
        const headSketch = newSketchOnPlane(context, headProfileId, {
                "sketchPlane" : plane(vector(0, 0, 1) * definition.shankLength, Z_DIRECTION)
        });
        skRegularPolygon(headSketch, "hexagon", {
                "center" : vector(0, 0) * meter,
                "firstVertex" : vector(hexagonCircumradius, 0 * meter),
                "sides" : 6
        });
        skSolve(headSketch);

        const headExtrudeId = id + "head";
        opExtrude(context, headExtrudeId, {
                "entities" : qSketchRegion(headProfileId, true),
                "direction" : Z_DIRECTION,
                "endBound" : BoundingType.BLIND,
                "endDepth" : definition.headHeight
        });

        // The extrude consumed the sketch region; remove the remaining sketch body.
        opDeleteBodies(context, id + "deleteHeadProfile", {
                "entities" : qCreatedBy(headProfileId, EntityType.BODY)
        });

        // Chamfer only the six outer edges lying in the head's top plane.
        const headTopPlane = plane(vector(0, 0, 1) * headTop, Z_DIRECTION);
        opChamfer(context, id + "headChamfer", {
                "entities" : qCoincidesWithPlane(qCreatedBy(headExtrudeId, EntityType.EDGE), headTopPlane),
                "chamferType" : ChamferType.EQUAL_OFFSETS,
                "width" : definition.headChamfer
        });

        // Merge the chamfered head with the shank into one new body.
        opBoolean(context, id + "union", {
                "tools" : qUnion([
                        qCreatedBy(id + "shank", EntityType.BODY),
                        qCreatedBy(headExtrudeId, EntityType.BODY)
                ]),
                "operationType" : BooleanOperationType.UNION
        });
    });
