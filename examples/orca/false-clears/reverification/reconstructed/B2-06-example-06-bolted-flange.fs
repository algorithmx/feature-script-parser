FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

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
        const fusedBody = qCreatedBy(id + "fuse", EntityType.BODY);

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
