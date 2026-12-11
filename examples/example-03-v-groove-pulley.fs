FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

/*
 * Parametric V-groove pulley.
 *
 * A solid of revolution about the world Z axis. The radial half-profile is a
 * closed polygon: bore wall, two end faces, and an outer rim carrying a row of
 * V-shaped notches. Revolving that profile 360 degrees produces the pulley
 * body with a central through bore and no extra booleans.
 */

const OUTER_DIAMETER_BOUNDS =
{
    (meter) : [0.01, 0.08, 0.5],
    (centimeter) : 8,
    (millimeter) : 80,
    (inch) : 3.15,
    (foot) : 0.262,
    (yard) : 0.0873
} as LengthBoundSpec;

const BORE_DIAMETER_BOUNDS =
{
    (meter) : [0.001, 0.02, 0.2],
    (centimeter) : 2,
    (millimeter) : 20,
    (inch) : 0.787,
    (foot) : 0.0656,
    (yard) : 0.0219
} as LengthBoundSpec;

const WIDTH_BOUNDS =
{
    (meter) : [0.001, 0.03, 0.2],
    (centimeter) : 3,
    (millimeter) : 30,
    (inch) : 1.18,
    (foot) : 0.0984,
    (yard) : 0.0328
} as LengthBoundSpec;

const GROOVE_DEPTH_BOUNDS =
{
    (meter) : [0.0001, 0.003, 0.02],
    (centimeter) : 0.3,
    (millimeter) : 3,
    (inch) : 0.118,
    (foot) : 0.00984,
    (yard) : 0.00328
} as LengthBoundSpec;

const GROOVE_TOP_WIDTH_BOUNDS =
{
    (meter) : [0.0001, 0.005, 0.05],
    (centimeter) : 0.5,
    (millimeter) : 5,
    (inch) : 0.197,
    (foot) : 0.0164,
    (yard) : 0.00547
} as LengthBoundSpec;

const GROOVE_COUNT_BOUNDS =
{
    (unitless) : [1, 3, 50]
} as IntegerBoundSpec;

annotation { "Feature Type Name" : "V-Groove Pulley",
        "Feature Type Description" : "Revolved pulley rim with a row of V-shaped grooves and a central through bore." }
export const vGroovePulley = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Outer diameter" }
        isLength(definition.outerDiameter, OUTER_DIAMETER_BOUNDS);

        annotation { "Name" : "Bore diameter" }
        isLength(definition.boreDiameter, BORE_DIAMETER_BOUNDS);

        annotation { "Name" : "Width" }
        isLength(definition.width, WIDTH_BOUNDS);

        annotation { "Name" : "Groove count" }
        isInteger(definition.grooveCount, GROOVE_COUNT_BOUNDS);

        annotation { "Name" : "Groove depth" }
        isLength(definition.grooveDepth, GROOVE_DEPTH_BOUNDS);

        annotation { "Name" : "Groove top width" }
        isLength(definition.grooveTopWidth, GROOVE_TOP_WIDTH_BOUNDS);
    }
    {
        const outerRadius = definition.outerDiameter / 2;
        const boreRadius = definition.boreDiameter / 2;
        const halfWidth = definition.width / 2;
        const pitch = definition.width / definition.grooveCount;
        const grooveTopHalf = definition.grooveTopWidth / 2;

        if (definition.width <= 0 * meter)
        {
            throw regenError("Width must be greater than zero.", ["width"]);
        }
        if (definition.grooveCount < 1)
        {
            throw regenError("Groove count must be at least one.", ["grooveCount"]);
        }
        if (definition.boreDiameter >= definition.outerDiameter)
        {
            throw regenError("Bore diameter must be smaller than outer diameter.", ["boreDiameter", "outerDiameter"]);
        }
        if (definition.grooveDepth >= outerRadius - boreRadius)
        {
            throw regenError("Groove depth must leave material between the groove root and the bore.", ["grooveDepth", "outerDiameter", "boreDiameter"]);
        }
        if (definition.grooveTopWidth >= pitch)
        {
            throw regenError("Groove top width must be smaller than the groove pitch (width divided by groove count).", ["grooveTopWidth", "width", "grooveCount"]);
        }

        /*
         * Sketch coordinates on the XZ plane: local x is the world Z axis
         * (axial), local y is the world X axis (radial). The profile therefore
         * has radial coordinate >= boreRadius > 0 and never touches the axis.
         */
        const sketchId = id + "profile";
        const sketch = newSketchOnPlane(context, sketchId, {
                "sketchPlane" : XZ_PLANE
        });

        var points = [vector(-halfWidth, boreRadius)];
        points = append(points, vector(-halfWidth, outerRadius));
        for (var i = 0; i < definition.grooveCount; i += 1)
        {
            const grooveCenter = -halfWidth + pitch * (i + 0.5);
            points = append(points, vector(grooveCenter - grooveTopHalf, outerRadius));
            points = append(points, vector(grooveCenter, outerRadius - definition.grooveDepth));
            points = append(points, vector(grooveCenter + grooveTopHalf, outerRadius));
        }
        points = append(points, vector(halfWidth, outerRadius));
        points = append(points, vector(halfWidth, boreRadius));

        const pointCount = size(points);
        for (var i = 0; i < pointCount; i += 1)
        {
            skLineSegment(sketch, "edge." ~ i, {
                    "start" : points[i],
                    "end" : points[(i + 1) % pointCount]
            });
        }
        skSolve(sketch);

        opRevolve(context, id + "revolve", {
                "entities" : qCreatedBy(sketchId, EntityType.FACE),
                "axis" : line(WORLD_ORIGIN, Z_DIRECTION),
                "angleForward" : 360 * degree
        });

        opDeleteBodies(context, id + "deleteProfile", {
                "entities" : qCreatedBy(sketchId, EntityType.BODY)
        });
    });
