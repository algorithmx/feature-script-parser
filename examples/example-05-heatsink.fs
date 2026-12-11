FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

/*
 * Parametric finned heatsink.
 *
 * A rectangular base plate carries a row of thin fins that run the full length
 * of the base and stand on its top face. The fins are spaced evenly across the
 * base width, patterned from a single seed fin, and fused with the base into a
 * single solid body.
 */

const BASE_LENGTH_BOUNDS =
{
    (meter) : [0.02, 0.08, 0.3],
    (millimeter) : 80,
    (inch) : 3
} as LengthBoundSpec;

const BASE_WIDTH_BOUNDS =
{
    (meter) : [0.02, 0.06, 0.3],
    (millimeter) : 60,
    (inch) : 2.5
} as LengthBoundSpec;

const BASE_THICKNESS_BOUNDS =
{
    (meter) : [0.001, 0.005, 0.05],
    (millimeter) : 5,
    (inch) : 0.2
} as LengthBoundSpec;

const FIN_COUNT_BOUNDS =
{
    (unitless) : [1, 7, 50]
} as IntegerBoundSpec;

const FIN_HEIGHT_BOUNDS =
{
    (meter) : [0.002, 0.025, 0.1],
    (millimeter) : 25,
    (inch) : 1
} as LengthBoundSpec;

const FIN_THICKNESS_BOUNDS =
{
    (meter) : [0.0005, 0.0015, 0.01],
    (millimeter) : 1.5,
    (inch) : 0.06
} as LengthBoundSpec;

annotation { "Feature Type Name" : "Finned Heatsink",
             "Feature Type Description" : "Rectangular base plate with evenly spaced vertical fins, fused into one body." }
export const finnedHeatsink = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Base length" }
        isLength(definition.baseLength, BASE_LENGTH_BOUNDS);

        annotation { "Name" : "Base width" }
        isLength(definition.baseWidth, BASE_WIDTH_BOUNDS);

        annotation { "Name" : "Base thickness" }
        isLength(definition.baseThickness, BASE_THICKNESS_BOUNDS);

        annotation { "Name" : "Fin count" }
        isInteger(definition.finCount, FIN_COUNT_BOUNDS);

        annotation { "Name" : "Fin height" }
        isLength(definition.finHeight, FIN_HEIGHT_BOUNDS);

        annotation { "Name" : "Fin thickness" }
        isLength(definition.finThickness, FIN_THICKNESS_BOUNDS);
    }
    {
        if (definition.baseLength <= 0 * meter)
        {
            throw regenError("Base length must be greater than zero.", ["baseLength"]);
        }
        if (definition.baseWidth <= 0 * meter)
        {
            throw regenError("Base width must be greater than zero.", ["baseWidth"]);
        }
        if (definition.baseThickness <= 0 * meter)
        {
            throw regenError("Base thickness must be greater than zero.", ["baseThickness"]);
        }
        if (definition.finHeight <= 0 * meter)
        {
            throw regenError("Fin height must be greater than zero.", ["finHeight"]);
        }
        if (definition.finThickness <= 0 * meter)
        {
            throw regenError("Fin thickness must be greater than zero.", ["finThickness"]);
        }
        if (definition.finCount < 1)
        {
            throw regenError("Fin count must be at least one.", ["finCount"]);
        }

        const finPitch = definition.baseWidth / definition.finCount;
        if (finPitch <= definition.finThickness)
        {
            throw regenError("Fin thickness times fin count must leave a positive margin across the base width.",
                             ["finThickness", "finCount", "baseWidth"]);
        }

        const remainingTransform = getRemainderPatternTransform(context, { "references" : qNothing() });

        const halfLength = definition.baseLength / 2;
        const halfWidth = definition.baseWidth / 2;
        const baseTop = definition.baseThickness;

        const baseId = id + "base";
        fCuboid(context, baseId, {
                "corner1" : vector(-halfLength, -halfWidth, 0 * meter),
                "corner2" : vector(halfLength, halfWidth, baseTop)
        });

        // First fin sits half a pitch from the base edge, leaving the same
        // margin on both sides and a constant gap between neighbouring fins.
        const firstFinCenter = finPitch / 2 - halfWidth;
        const finId = id + "fin0";
        fCuboid(context, finId, {
                "corner1" : vector(-halfLength, firstFinCenter - definition.finThickness / 2, baseTop),
                "corner2" : vector(halfLength, firstFinCenter + definition.finThickness / 2,
                                   baseTop + definition.finHeight)
        });

        var finBodies = qCreatedBy(finId, EntityType.BODY);
        if (definition.finCount > 1)
        {
            var transforms = [];
            var instanceNames = [];
            for (var i = 1; i < definition.finCount; i += 1)
            {
                transforms = append(transforms, transform(vector(0 * meter, i * finPitch, 0 * meter)));
                instanceNames = append(instanceNames, "fin" ~ i);
            }

            const patternId = id + "finPattern";
            opPattern(context, patternId, {
                    "entities" : qCreatedBy(finId, EntityType.BODY),
                    "transforms" : transforms,
                    "instanceNames" : instanceNames
            });
            finBodies = qUnion([finBodies, qCreatedBy(patternId, EntityType.BODY)]);
        }

        // Fuse every new body in one union. Naming the base as a `target` instead of a
        // tool left the patterned fins unconsumed, and the studio reported eight
        // separate solids (observed in Onshape, 2026-12-10); a tools-only union merges.
        const allBodies = qUnion([qCreatedBy(baseId, EntityType.BODY), finBodies]);
        opBoolean(context, id + "fuse", {
                "tools" : allBodies,
                "operationType" : BooleanOperationType.UNION
        });

        transformResultIfNecessary(context, id, remainingTransform);
    });
