FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// Dialog bounds. The first entry carries [minimum, default, maximum] in millimeters;
// the remaining entries are the dialog default for each other length unit.
const BORE_BOUNDS =
{
    (millimeter) : [1, 20, 200],
    (meter) : 0.02,
    (centimeter) : 2,
    (inch) : 0.79,
    (foot) : 0.066,
    (yard) : 0.022
} as LengthBoundSpec;

const OUTER_BOUNDS =
{
    (millimeter) : [2, 35, 500],
    (meter) : 0.035,
    (centimeter) : 3.5,
    (inch) : 1.4,
    (foot) : 0.115,
    (yard) : 0.0385
} as LengthBoundSpec;

const WIDTH_BOUNDS =
{
    (millimeter) : [0.5, 15, 500],
    (meter) : 0.015,
    (centimeter) : 1.5,
    (inch) : 0.6,
    (foot) : 0.05,
    (yard) : 0.0165
} as LengthBoundSpec;

const KEY_WIDTH_BOUNDS =
{
    (millimeter) : [0.5, 6, 50],
    (meter) : 0.006,
    (centimeter) : 0.6,
    (inch) : 0.24,
    (foot) : 0.02,
    (yard) : 0.0066
} as LengthBoundSpec;

const KEY_DEPTH_BOUNDS =
{
    (millimeter) : [0.2, 2.5, 25],
    (meter) : 0.0025,
    (centimeter) : 0.25,
    (inch) : 0.1,
    (foot) : 0.0082,
    (yard) : 0.00275
} as LengthBoundSpec;

const SET_SCREW_BOUNDS =
{
    (millimeter) : [0.5, 4, 25],
    (meter) : 0.004,
    (centimeter) : 0.4,
    (inch) : 0.16,
    (foot) : 0.013,
    (yard) : 0.0044
} as LengthBoundSpec;

annotation { "Feature Type Name" : "Keyed Shaft Collar", "Feature Type Description" : "Ring with a bored keyway and a radial set-screw hole." }
export const keyedShaftCollar = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Bore diameter" }
        isLength(definition.boreDiameter, BORE_BOUNDS);

        annotation { "Name" : "Outer diameter" }
        isLength(definition.outerDiameter, OUTER_BOUNDS);

        annotation { "Name" : "Collar width" }
        isLength(definition.width, WIDTH_BOUNDS);

        annotation { "Name" : "Key width" }
        isLength(definition.keyWidth, KEY_WIDTH_BOUNDS);

        annotation { "Name" : "Key depth" }
        isLength(definition.keyDepth, KEY_DEPTH_BOUNDS);

        annotation { "Name" : "Set screw diameter" }
        isLength(definition.setScrewDiameter, SET_SCREW_BOUNDS);
    }
    {
        const boreRadius = definition.boreDiameter / 2;
        const outerRadius = definition.outerDiameter / 2;
        const halfWidth = definition.width / 2;
        const wallThickness = outerRadius - boreRadius;

        if (definition.width <= 0 * meter)
        {
            throw regenError("Collar width must be greater than zero.", ["width"]);
        }

        if (definition.boreDiameter >= definition.outerDiameter)
        {
            throw regenError("Bore diameter must be smaller than outer diameter.", ["boreDiameter", "outerDiameter"]);
        }

        // The keyway rectangle reaches its largest radius at its outer corners.
        const keywayOuterRadius = sqrt((definition.keyWidth / 2)^2 + (boreRadius + definition.keyDepth)^2);
        if (definition.keyWidth >= definition.boreDiameter || keywayOuterRadius >= outerRadius)
        {
            throw regenError("Key width and key depth must fit inside the collar wall.", ["keyWidth", "keyDepth", "boreDiameter", "outerDiameter"]);
        }

        if (definition.setScrewDiameter >= wallThickness || definition.setScrewDiameter >= definition.width)
        {
            throw regenError("Set screw diameter must fit the collar rim and width.", ["setScrewDiameter", "boreDiameter", "outerDiameter", "width"]);
        }

        // Outer ring.
        fCylinder(context, id + "outer", {
                "bottomCenter" : vector(0, 0, 0) * meter,
                "topCenter" : vector(0, 0, 1) * definition.width,
                "radius" : outerRadius
        });

        // Bore tool, extended past both faces for a clean through cut.
        fCylinder(context, id + "bore", {
                "bottomCenter" : vector(0, 0, -1) * halfWidth,
                "topCenter" : vector(0, 0, 1) * (definition.width + halfWidth),
                "radius" : boreRadius
        });

        // Keyway tool: rectangular slot from the bore center plane out to the key bottom.
        fCuboid(context, id + "keyway", {
                "corner1" : vector(-definition.keyWidth / 2, 0 * meter, -halfWidth),
                "corner2" : vector(definition.keyWidth / 2, boreRadius + definition.keyDepth, definition.width + halfWidth)
        });

        // Radial set-screw tool through the rim on the +X side.
        const rimMargin = definition.setScrewDiameter;
        fCylinder(context, id + "setScrew", {
                "bottomCenter" : vector(boreRadius - rimMargin, 0 * meter, halfWidth),
                "topCenter" : vector(outerRadius + rimMargin, 0 * meter, halfWidth),
                "radius" : definition.setScrewDiameter / 2
        });

        opBoolean(context, id + "collar", {
                "tools" : qUnion([
                        qCreatedBy(id + "bore", EntityType.BODY),
                        qCreatedBy(id + "keyway", EntityType.BODY),
                        qCreatedBy(id + "setScrew", EntityType.BODY)
                ]),
                "targets" : qCreatedBy(id + "outer", EntityType.BODY),
                "operationType" : BooleanOperationType.SUBTRACTION
        });
    });
