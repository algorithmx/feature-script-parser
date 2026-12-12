FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

/*
 * ORCA index finger and shared tip carrier, reconstructed from ORCA_v1.step.
 * Local coordinates match the six measured XCAF definitions. Organic B-spline
 * boundaries are deliberately simplified to measured polygons and pairwise
 * ruled section lofts; this module does not claim exact spline equivalence.
 */

const INDEX_OFFSET_X_BOUNDS =
{
    (meter) : [-0.2, 0, 0.2], (millimeter) : 0, (inch) : 0
} as LengthBoundSpec;
const INDEX_OFFSET_Y_BOUNDS =
{
    (meter) : [-0.2, 0, 0.2], (millimeter) : 0, (inch) : 0
} as LengthBoundSpec;
const INDEX_OFFSET_Z_BOUNDS =
{
    (meter) : [-0.2, 0, 0.2], (millimeter) : 0, (inch) : 0
} as LengthBoundSpec;

const INDEX_PROXIMAL_JOINT_BORE_BOUNDS =
{
    (meter) : [0.002, 0.007, 0.02], (millimeter) : 7, (inch) : 0.2756
} as LengthBoundSpec;
const INDEX_PROXIMAL_WEB_BOUNDS =
{
    (meter) : [0.0005, 0.00205, 0.01], (millimeter) : 2.05, (inch) : 0.0807
} as LengthBoundSpec;
const INDEX_PROXIMAL_SKIN_WALL_BOUNDS =
{
    (meter) : [0.0005, 0.002, 0.008], (millimeter) : 2, (inch) : 0.0787
} as LengthBoundSpec;
const INDEX_INTERMEDIATE_JOINT_BORE_BOUNDS =
{
    (meter) : [0.004, 0.0082, 0.016], (millimeter) : 8.2, (inch) : 0.3228
} as LengthBoundSpec;
const INDEX_INTERMEDIATE_PIN_BORE_BOUNDS =
{
    (meter) : [0.002, 0.007, 0.014], (millimeter) : 7, (inch) : 0.2756
} as LengthBoundSpec;
const INDEX_INTERMEDIATE_END_BORE_BOUNDS =
{
    (meter) : [0.003, 0.0058, 0.012], (millimeter) : 5.8, (inch) : 0.2283
} as LengthBoundSpec;
const INDEX_TIP_CARRIER_WALL_BOUNDS =
{
    (meter) : [0.0005, 0.002, 0.006], (millimeter) : 2, (inch) : 0.0787
} as LengthBoundSpec;
const INDEX_DISTAL_PIN_BORE_BOUNDS =
{
    (meter) : [0.0005, 0.0015, 0.004], (millimeter) : 1.5, (inch) : 0.0591
} as LengthBoundSpec;
const INDEX_DISTAL_WEB_BOUNDS =
{
    (meter) : [0.0005, 0.00175, 0.008], (millimeter) : 1.75, (inch) : 0.0689
} as LengthBoundSpec;
const INDEX_DISTAL_SKIN_WALL_BOUNDS =
{
    (meter) : [0.0005, 0.002, 0.0045], (millimeter) : 2, (inch) : 0.0787
} as LengthBoundSpec;

/* Dominant measured XZ wires. Curve samples become straight chords. */
const INDEX_PROXIMAL_WEB = [
    vector(-4.9987, 30.56) * millimeter,
    vector(-0.4167, 19.9638) * millimeter,
    vector(-0.7281, 1.9361) * millimeter,
    vector(-2.3414, 1.05) * millimeter,
    vector(-6.3948, 6.4367) * millimeter,
    vector(-7.602, 3.8026) * millimeter,
    vector(-8.5, 0) * millimeter,
    vector(0, -8.5) * millimeter,
    vector(5.5, -8.5) * millimeter,
    vector(6.8125, -8.1977) * millimeter,
    vector(0.7281, 1.9361) * millimeter,
    vector(6.3369, 27.3621) * millimeter,
    vector(3.4735, 28.4043) * millimeter,
    vector(2.6869, 23.8398) * millimeter,
    vector(0.7836, 23.6127) * millimeter,
    vector(-1.9398, 29.9109) * millimeter,
    vector(-4.1887, 30.9574) * millimeter
];
const INDEX_PROXIMAL_BASE = [
    vector(-4.0163, 8.5) * millimeter,
    vector(7, 8.5) * millimeter,
    vector(7, -5.5) * millimeter,
    vector(5.5, -7) * millimeter,
    vector(0, -7) * millimeter,
    vector(-7, 0) * millimeter,
    vector(-6.2604, 3.1316) * millimeter
];
const INDEX_PROXIMAL_TAB = [
    vector(-5.0768, 32.5374) * millimeter,
    vector(-6.1086, 35.1423) * millimeter,
    vector(-6.148, 40.7649) * millimeter,
    vector(-3.3549, 39.6033) * millimeter,
    vector(0.5, 41.5) * millimeter,
    vector(3.4019, 41.0016) * millimeter,
    vector(6.0606, 43.7515056) * millimeter,
    vector(8.5, 38) * millimeter,
    vector(8.5, 28.1711) * millimeter,
    vector(1.2766, 30.8002) * millimeter,
    vector(0.0769, 31.0113) * millimeter,
    vector(-1.4896, 31.3466) * millimeter
];

const INDEX_INTERMEDIATE_BASE = [
    vector(10.6312, -1.45) * millimeter,
    vector(11.2221, -1.1944) * millimeter,
    vector(11.6419, -1.11) * millimeter,
    vector(11.8637, -1.1092) * millimeter,
    vector(12.3564, -0.7151) * millimeter,
    vector(12.3564, 0.3151) * millimeter,
    vector(11.4378, 1.05) * millimeter,
    vector(7.9788, 1.05) * millimeter,
    vector(8.0464, 1.5389) * millimeter,
    vector(8.1419, 1.8966) * millimeter,
    vector(9.9347, 6.8288) * millimeter,
    vector(8.6591, 7.3515) * millimeter,
    vector(7.2889, 7.7586) * millimeter,
    vector(5.878, 8.0604) * millimeter,
    vector(4.4787, 8.2696) * millimeter,
    vector(3.1421, 8.4005) * millimeter,
    vector(1.9181, 8.4698) * millimeter,
    vector(0, 8.5) * millimeter,
    vector(-1.1605, 8.4204) * millimeter,
    vector(-2.2993, 8.1831) * millimeter,
    vector(-2.1354, 3.5) * millimeter,
    vector(-0.0745, 4.0993) * millimeter,
    vector(2.0068, 3.5753) * millimeter,
    vector(3.5382, 2.0715) * millimeter,
    vector(4.1, 0) * millimeter,
    vector(3.5382, -2.0715) * millimeter,
    vector(2.0068, -3.5753) * millimeter,
    vector(-0.0745, -4.0993) * millimeter,
    vector(-2.1354, -3.5) * millimeter,
    vector(-2.1354, -8.2274) * millimeter,
    vector(-1.0764, -8.4316) * millimeter,
    vector(0, -8.5) * millimeter,
    vector(1.4395, -8.4852) * millimeter,
    vector(2.6589, -8.4333) * millimeter,
    vector(4.7401, -8.2365) * millimeter,
    vector(5.1122, -6.8478) * millimeter,
    vector(5.328, -6.2594) * millimeter,
    vector(5.6452, -5.7189) * millimeter,
    vector(6.2695, -4.9693) * millimeter,
    vector(6.6004, -4.5205) * millimeter,
    vector(7.1645, -3.5594) * millimeter,
    vector(7.5897, -2.5292) * millimeter,
    vector(7.8675, -1.45) * millimeter,
    vector(10.2858, -1.45) * millimeter
];
const INDEX_INTERMEDIATE_END = [
    vector(21.4041, -6.8577) * millimeter,
    vector(20.468, -4.2857) * millimeter,
    vector(20.4329, -4.1461) * millimeter,
    vector(20.4509, -3.8602) * millimeter,
    vector(20.582, -3.6055) * millimeter,
    vector(20.6837, -3.5036) * millimeter,
    vector(21.9653, -2.8961) * millimeter,
    vector(22.7869, -2.1174) * millimeter,
    vector(23.3169, -1.1171) * millimeter,
    vector(23.5, 0) * millimeter,
    vector(23.3169, 1.1171) * millimeter,
    vector(22.7869, 2.1174) * millimeter,
    vector(21.9653, 2.8961) * millimeter,
    vector(20.6837, 3.5036) * millimeter,
    vector(20.582, 3.6055) * millimeter,
    vector(20.4509, 3.8602) * millimeter,
    vector(20.4329, 4.1461) * millimeter,
    vector(20.468, 4.2857) * millimeter,
    vector(21.4041, 6.8577) * millimeter,
    vector(20.8812, 6.9443) * millimeter,
    vector(20.3533, 6.9911) * millimeter,
    vector(18.1732, 7.0258) * millimeter,
    vector(16.3477, 7.1024) * millimeter,
    vector(14.5251, 7.229) * millimeter,
    vector(12.7057, 7.3964) * millimeter,
    vector(12.7058, -7.3968) * millimeter,
    vector(14.5251, -7.229) * millimeter,
    vector(16.3477, -7.1024) * millimeter,
    vector(18.1732, -7.0258) * millimeter,
    vector(20.3533, -6.9911) * millimeter,
    vector(21.2306, -6.891) * millimeter
];
const INDEX_INTERMEDIATE_BOSS = [
    vector(-2.1354, -6.6663) * millimeter,
    vector(-2.1354, -3.5) * millimeter,
    vector(-1.8229, -2.9878) * millimeter,
    vector(-0.0636, -3.4994) * millimeter,
    vector(1.7132, -3.0521) * millimeter,
    vector(3.0204, -1.7683) * millimeter,
    vector(3.5, 0) * millimeter,
    vector(3.0204, 1.7683) * millimeter,
    vector(1.7132, 3.0521) * millimeter,
    vector(-0.0636, 3.4994) * millimeter,
    vector(-1.8229, 2.9878) * millimeter,
    vector(-2.1354, 3.5) * millimeter,
    vector(-2.2449, 6.6303) * millimeter,
    vector(-1.4184, 6.8548) * millimeter,
    vector(-0.8549, 6.9476) * millimeter,
    vector(-0.2856, 6.9942) * millimeter,
    vector(2.1033, 6.9605) * millimeter,
    vector(4.2, 6.7922) * millimeter,
    vector(4.2, -6.7922) * millimeter,
    vector(2.1033, -6.9605) * millimeter,
    vector(0, -7) * millimeter,
    vector(-0.542, -6.979) * millimeter,
    vector(-1.0807, -6.9161) * millimeter,
    vector(-1.8756, -6.7441) * millimeter
];
const INDEX_TIP_TAB = [
    vector(0, -3.6195) * millimeter,
    vector(1.2804, -2.8038) * millimeter,
    vector(5.1364, -4.6019) * millimeter,
    vector(5.9521, -4.9823) * millimeter,
    vector(7.6425449263, -1.357) * millimeter,
    vector(6.8269, -0.9767) * millimeter,
    vector(0.5196, 1.9644) * millimeter,
    vector(0, 2.7801) * millimeter
];
const INDEX_DISTAL_BASE = [
    vector(6, -6.5) * millimeter,
    vector(6.5, -6) * millimeter,
    vector(6.5, 8) * millimeter,
    vector(-2.7738, 8) * millimeter,
    vector(-5.3211, 3.7331) * millimeter,
    vector(-8, 0) * millimeter,
    vector(0, -6.5) * millimeter
];
const INDEX_DISTAL_WEB = [
    vector(7.5646, -7.2458) * millimeter,
    vector(6, -8) * millimeter,
    vector(0, -8) * millimeter,
    vector(-8, 0) * millimeter,
    vector(-6.5491, 4.5945) * millimeter,
    vector(-6.2215, 5.0701) * millimeter,
    vector(2, 9) * millimeter,
    vector(2, 12) * millimeter,
    vector(5, 12) * millimeter,
    vector(5, 9) * millimeter,
    vector(4.0257, 0.453) * millimeter,
    vector(4.5359, -2) * millimeter
];
const INDEX_DISTAL_SIDE = [
    vector(1.205, 12) * millimeter,
    vector(5.505, 12) * millimeter,
    vector(8, 14) * millimeter,
    vector(8, 22.1662031) * millimeter,
    vector(6.5, 21.4667) * millimeter,
    vector(3.3546, 20) * millimeter,
    vector(-1.2909, 17.8338) * millimeter
];

function INDEX_chamferedRect(u0 is ValueWithUnits, u1 is ValueWithUnits,
        v0 is ValueWithUnits, v1 is ValueWithUnits, corner is ValueWithUnits) returns array
{
    const c = min(corner, min((u1 - u0) / 2, (v1 - v0) / 2));
    return [
        vector(u0 + c, v0), vector(u1 - c, v0),
        vector(u1, v0 + c), vector(u1, v1 - c),
        vector(u1 - c, v1), vector(u0 + c, v1),
        vector(u0, v1 - c), vector(u0, v0 + c)
    ];
}

/* Flattened circular opening measured at the three bearing interfaces. */
function INDEX_stadium(cx is ValueWithUnits, cy is ValueWithUnits,
        radius is ValueWithUnits, flat is ValueWithUnits) returns array
{
    const theta = acos(flat / radius);
    const segments = 6;
    var points = [
        vector(cx + flat, cy - radius * sin(theta)),
        vector(cx + flat, cy + radius * sin(theta))
    ];
    for (var i = 1; i <= segments; i += 1)
    {
        const angle = theta + (PI * radian - 2 * theta) * i / segments;
        points = append(points, vector(cx + radius * cos(angle), cy + radius * sin(angle)));
    }
    points = append(points, vector(cx - flat, cy - radius * sin(theta)));
    for (var i = 1; i < segments; i += 1)
    {
        const angle = PI * radian + theta + (PI * radian - 2 * theta) * i / segments;
        points = append(points, vector(cx + radius * cos(angle), cy + radius * sin(angle)));
    }
    return points;
}

function INDEX_sketch(context is Context, profileId is Id, sketchPlane is Plane, points is array) returns Sketch
{
    const profile = newSketchOnPlane(context, profileId, { "sketchPlane" : sketchPlane });
    const count = size(points);
    for (var i = 0; i < count; i += 1)
    {
        const next = (i + 1 == count) ? 0 : i + 1;
        skLineSegment(profile, "segment" ~ i, {
                "start" : points[i], "end" : points[next]
        });
    }
    skSolve(profile);
    return profile;
}

function INDEX_extrude(context is Context, solidId is Id, offset is Vector,
        origin is Vector, sketchNormal is Vector, xDirection is Vector,
        extrudeDirection is Vector, points is array, depth is ValueWithUnits)
{
    const profileId = solidId + "profile";
    INDEX_sketch(context, profileId,
            plane(origin + offset, sketchNormal, xDirection), points);
    opExtrude(context, solidId, {
            "entities" : qSketchRegion(profileId, true),
            "direction" : extrudeDirection,
            "endBound" : BoundingType.BLIND,
            "endDepth" : depth
    });
    opDeleteBodies(context, solidId + "deleteProfile", {
            "entities" : qCreatedBy(profileId, EntityType.BODY)
    });
}

/* XZ sketches use a -Y plane normal so local sketch Y is world +Z. */
function INDEX_extrudeXZ(context is Context, solidId is Id, offset is Vector,
        y0 is ValueWithUnits, y1 is ValueWithUnits, points is array)
{
    INDEX_extrude(context, solidId, offset, vector(0 * millimeter, y0, 0 * millimeter),
            -Y_DIRECTION, X_DIRECTION, Y_DIRECTION, points, y1 - y0);
}

function INDEX_extrudeXY(context is Context, solidId is Id, offset is Vector,
        z0 is ValueWithUnits, z1 is ValueWithUnits, points is array)
{
    INDEX_extrude(context, solidId, offset, vector(0 * millimeter, 0 * millimeter, z0),
            Z_DIRECTION, X_DIRECTION, Z_DIRECTION, points, z1 - z0);
}

function INDEX_unionBodies(context is Context, unionId is Id, bodyIds is array)
{
    if (size(bodyIds) < 2)
    {
        return;
    }
    var tools = [];
    for (var i = 0; i < size(bodyIds); i += 1)
    {
        tools = append(tools, qCreatedBy(bodyIds[i], EntityType.BODY));
    }
    opBoolean(context, unionId + "boolean", {
            "tools" : qUnion(tools),
            "operationType" : BooleanOperationType.UNION
    });
}

function INDEX_subtractBodies(context is Context, cutId is Id, targetId is Id, toolIds is array)
{
    if (size(toolIds) == 0)
    {
        return;
    }
    var tools = [];
    for (var i = 0; i < size(toolIds); i += 1)
    {
        tools = append(tools, qCreatedBy(toolIds[i], EntityType.BODY));
    }
    opBoolean(context, cutId + "boolean", {
            "tools" : qUnion(tools),
            "targets" : qCreatedBy(targetId, EntityType.BODY),
            "operationType" : BooleanOperationType.SUBTRACTION
    });
}

/* Each adjacent pair is a separate two-section ruled span, matching the
 * OpenCASCADE mirror and avoiding smooth-loft overshoot beyond measured data. */
function INDEX_loft(context is Context, loftId is Id, offset is Vector,
        sections is array, normal is Vector, xDirection is Vector) returns Id
{
    var spanIds = [];
    for (var i = 0; i < size(sections) - 1; i += 1)
    {
        const spanId = loftId + ("span" ~ i);
        const startProfileId = spanId + "startProfile";
        const endProfileId = spanId + "endProfile";
        INDEX_sketch(context, startProfileId,
                plane(sections[i].origin + offset, normal, xDirection), sections[i].points);
        INDEX_sketch(context, endProfileId,
                plane(sections[i + 1].origin + offset, normal, xDirection), sections[i + 1].points);
        const solidId = spanId + "loft";
        opLoft(context, solidId, {
                "profileSubqueries" : [
                    qSketchRegion(startProfileId, true),
                    qSketchRegion(endProfileId, true)
                ],
                "bodyType" : ToolBodyType.SOLID
        });
        opDeleteBodies(context, spanId + "deleteProfiles", {
                "entities" : qUnion([
                    qCreatedBy(startProfileId, EntityType.BODY),
                    qCreatedBy(endProfileId, EntityType.BODY)
                ])
        });
        spanIds = append(spanIds, solidId);
    }
    INDEX_unionBodies(context, loftId + "spanUnion", spanIds);
    return spanIds[0];
}

annotation { "Feature Type Name" : "ORCA Index Proximal Body",
             "Feature Type Description" : "Measured R-I-PP v44 structural web, bearing openings, reinforcing walls and distal clevis. Organic blends are polygonal simplifications." }
export const orcaIndexProximalBody = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Distal joint bore" }
        isLength(definition.jointBoreDiameter, INDEX_PROXIMAL_JOINT_BORE_BOUNDS);
        annotation { "Name" : "Central web thickness" }
        isLength(definition.webThickness, INDEX_PROXIMAL_WEB_BOUNDS);
        annotation { "Name" : "Offset X" }
        isLength(definition.offsetX, INDEX_OFFSET_X_BOUNDS);
        annotation { "Name" : "Offset Y" }
        isLength(definition.offsetY, INDEX_OFFSET_Y_BOUNDS);
        annotation { "Name" : "Offset Z" }
        isLength(definition.offsetZ, INDEX_OFFSET_Z_BOUNDS);
    }
    {
        if (definition.webThickness <= 0 * millimeter || definition.jointBoreDiameter <= 0 * millimeter)
        {
            throw regenError("Web thickness and joint bore must be positive.", ["webThickness", "jointBoreDiameter"]);
        }
        const offset = vector(definition.offsetX, definition.offsetY, definition.offsetZ);
        const webId = id + "web";
        const reinforcementId = id + "reinforcement";
        const baseId = id + "base";
        const backWallId = id + "backWall";
        const tabId = id + "distalTab";
        INDEX_extrudeXZ(context, webId, offset, 0.75 * millimeter,
                0.75 * millimeter + definition.webThickness, INDEX_PROXIMAL_WEB);
        INDEX_extrudeXZ(context, reinforcementId, offset, -2.5 * millimeter,
                -1.5 * millimeter, INDEX_PROXIMAL_WEB);
        INDEX_extrudeXZ(context, baseId, offset, -4.35 * millimeter,
                4.35 * millimeter, INDEX_PROXIMAL_BASE);
        const basePocketPositiveId = id + "basePocketPositiveTool";
        const basePocketNegativeId = id + "basePocketNegativeTool";
        INDEX_extrudeXZ(context, basePocketPositiveId, offset, 3.5 * millimeter,
                4.35 * millimeter, INDEX_stadium(0 * millimeter, 0 * millimeter,
                        2.9 * millimeter, 2.634 * millimeter));
        INDEX_extrudeXZ(context, basePocketNegativeId, offset, -4.35 * millimeter,
                -3.5 * millimeter, INDEX_stadium(0 * millimeter, 0 * millimeter,
                        2.9 * millimeter, 2.634 * millimeter));
        INDEX_subtractBodies(context, id + "basePockets", baseId,
                [basePocketPositiveId, basePocketNegativeId]);
        fCuboid(context, backWallId, {
                "corner1" : offset + vector(7, -8, -5.5) * millimeter,
                "corner2" : offset + vector(8.5, 8, 38) * millimeter
        });
        INDEX_extrudeXZ(context, tabId, offset, -8 * millimeter,
                8 * millimeter, INDEX_PROXIMAL_TAB);
        INDEX_unionBodies(context, id + "initialUnion",
                [webId, reinforcementId, baseId, backWallId, tabId]);

        const jointBoreId = id + "jointBoreTool";
        fCylinder(context, jointBoreId, {
                "bottomCenter" : offset + vector(0.5, -9.6, 38) * millimeter,
                "topCenter" : offset + vector(0.5, 9.6, 38) * millimeter,
                "radius" : definition.jointBoreDiameter / 2
        });
        INDEX_subtractBodies(context, id + "articulationCuts", webId, [jointBoreId]);

        const bossPositiveId = id + "bossPositive";
        const bossNegativeId = id + "bossNegative";
        fCylinder(context, bossPositiveId, {
                "bottomCenter" : offset + vector(0, 3.5, 0) * millimeter,
                "topCenter" : offset + vector(0, 9.5, 0) * millimeter,
                "radius" : 1.9 * millimeter
        });
        fCylinder(context, bossNegativeId, {
                "bottomCenter" : offset + vector(0, -9.5, 0) * millimeter,
                "topCenter" : offset + vector(0, -3.5, 0) * millimeter,
                "radius" : 1.9 * millimeter
        });
        INDEX_unionBodies(context, id + "bossUnion", [webId, bossPositiveId, bossNegativeId]);
    });

annotation { "Feature Type Name" : "ORCA Index Proximal Skin",
             "Feature Type Description" : "Open-ended I-PP-Skin v3 shell lofted through measured sections, with measured lower cavity and simplified upper wall." }
export const orcaIndexProximalSkin = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "End wall thickness" }
        isLength(definition.wallThickness, INDEX_PROXIMAL_SKIN_WALL_BOUNDS);
        annotation { "Name" : "Offset X" }
        isLength(definition.offsetX, INDEX_OFFSET_X_BOUNDS);
        annotation { "Name" : "Offset Y" }
        isLength(definition.offsetY, INDEX_OFFSET_Y_BOUNDS);
        annotation { "Name" : "Offset Z" }
        isLength(definition.offsetZ, INDEX_OFFSET_Z_BOUNDS);
    }
    {
        if (definition.wallThickness <= 0 * millimeter)
        {
            throw regenError("Wall thickness must be positive.", ["wallThickness"]);
        }
        const offset = vector(definition.offsetX, definition.offsetY, definition.offsetZ);
        const outerSections = [
            { "origin" : vector(0, 0, 4.1254308257) * millimeter,
              "points" : INDEX_chamferedRect(-8.9357670773 * millimeter, 10.5 * millimeter,
                        -10.31165531 * millimeter, 10.3135759248 * millimeter, 3 * millimeter) },
            { "origin" : vector(0, 0, 12.1226074091) * millimeter,
              "points" : INDEX_chamferedRect(-7.199 * millimeter, 10.5 * millimeter,
                        -9.581 * millimeter, 9.581 * millimeter, 3.5 * millimeter) },
            { "origin" : vector(0, 0, 20.75) * millimeter,
              "points" : INDEX_chamferedRect(-8.901 * millimeter, 10.5 * millimeter,
                        -9.905 * millimeter, 9.905 * millimeter, 4 * millimeter) },
            { "origin" : vector(0, 0, 31.05572819) * millimeter,
              "points" : INDEX_chamferedRect(-8.279 * millimeter, 10.474 * millimeter,
                        -9.636 * millimeter, 9.636 * millimeter, 3.5 * millimeter) }
        ];
        const innerSections = [
            { "origin" : vector(0, 0, 3.9) * millimeter,
              "points" : INDEX_chamferedRect(-8.9357670773 * millimeter + definition.wallThickness,
                        10.5 * millimeter - definition.wallThickness,
                        -10.31165531 * millimeter + definition.wallThickness,
                        10.3135759248 * millimeter - definition.wallThickness, 2.5 * millimeter) },
            { "origin" : vector(0, 0, 12.1226074091) * millimeter,
              "points" : INDEX_chamferedRect(-4.537 * millimeter, 8.5 * millimeter,
                        -4.467 * millimeter, 4.467 * millimeter, 1.5 * millimeter) },
            { "origin" : vector(0, 0, 20.75) * millimeter,
              "points" : INDEX_chamferedRect(-3.611 * millimeter, 8.5 * millimeter,
                        -6.08 * millimeter, 6.081 * millimeter, 1.5 * millimeter) },
            { "origin" : vector(0, 0, 31.3) * millimeter,
              "points" : INDEX_chamferedRect(-8.279 * millimeter + definition.wallThickness,
                        10.474 * millimeter - definition.wallThickness,
                        -9.636 * millimeter + definition.wallThickness,
                        9.636 * millimeter - definition.wallThickness, 2 * millimeter) }
        ];
        const outerId = INDEX_loft(context, id + "outer", offset, outerSections, Z_DIRECTION, X_DIRECTION);
        const innerId = INDEX_loft(context, id + "inner", offset, innerSections, Z_DIRECTION, X_DIRECTION);
        INDEX_subtractBodies(context, id + "hollow", outerId, [innerId]);
    });

annotation { "Feature Type Name" : "ORCA Index Intermediate Body",
             "Feature Type Description" : "R-AP-NoSensor v17 right-angle link with measured 8.2 mm pivot, 7 mm pin opening and flattened distal bearing opening." }
export const orcaIndexIntermediateBody = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Proximal pivot bore" }
        isLength(definition.jointBoreDiameter, INDEX_INTERMEDIATE_JOINT_BORE_BOUNDS);
        annotation { "Name" : "Outer pin bore" }
        isLength(definition.pinBoreDiameter, INDEX_INTERMEDIATE_PIN_BORE_BOUNDS);
        annotation { "Name" : "Distal bearing diameter" }
        isLength(definition.endBoreDiameter, INDEX_INTERMEDIATE_END_BORE_BOUNDS);
        annotation { "Name" : "Offset X" }
        isLength(definition.offsetX, INDEX_OFFSET_X_BOUNDS);
        annotation { "Name" : "Offset Y" }
        isLength(definition.offsetY, INDEX_OFFSET_Y_BOUNDS);
        annotation { "Name" : "Offset Z" }
        isLength(definition.offsetZ, INDEX_OFFSET_Z_BOUNDS);
    }
    {
        if (definition.jointBoreDiameter <= definition.pinBoreDiameter || definition.endBoreDiameter <= 0 * millimeter)
        {
            throw regenError("Pivot bore must exceed pin bore; distal bearing must be positive.",
                    ["jointBoreDiameter", "pinBoreDiameter", "endBoreDiameter"]);
        }
        const offset = vector(definition.offsetX, definition.offsetY, definition.offsetZ);
        const baseId = id + "base";
        const endId = id + "end";
        const bridgeId = id + "bridge";
        INDEX_extrudeXZ(context, baseId, offset, -8 * millimeter, 8 * millimeter, INDEX_INTERMEDIATE_BASE);
        INDEX_extrudeXY(context, endId, offset, -4.35 * millimeter, 4.35 * millimeter, INDEX_INTERMEDIATE_END);
        fCuboid(context, bridgeId, {
                "corner1" : offset + vector(7.8, -4.65, -1.45) * millimeter,
                "corner2" : offset + vector(13, 4.65, 1.05) * millimeter
        });
        INDEX_unionBodies(context, id + "initialUnion", [baseId, endId, bridgeId]);

        const pivotToolId = id + "pivotTool";
        fCylinder(context, pivotToolId, {
                "bottomCenter" : offset + vector(0, -9.6, 0) * millimeter,
                "topCenter" : offset + vector(0, 9.6, 0) * millimeter,
                "radius" : definition.jointBoreDiameter / 2
        });
        const endBoreId = id + "endBoreTool";
        const endRadius = definition.endBoreDiameter / 2;
        INDEX_extrudeXY(context, endBoreId, offset, -4.5 * millimeter, 4.5 * millimeter,
                INDEX_stadium(20 * millimeter, 0 * millimeter, endRadius, endRadius * (2.634 / 2.9)));
        const recessPositiveId = id + "recessPositiveTool";
        const recessNegativeId = id + "recessNegativeTool";
        fCylinder(context, recessPositiveId, {
                "bottomCenter" : offset + vector(18.727, 5.351, -1.65) * millimeter,
                "topCenter" : offset + vector(18.727, 5.351, 1.25) * millimeter,
                "radius" : 2 * millimeter
        });
        fCylinder(context, recessNegativeId, {
                "bottomCenter" : offset + vector(18.727, -5.351, -1.65) * millimeter,
                "topCenter" : offset + vector(18.727, -5.351, 1.25) * millimeter,
                "radius" : 2 * millimeter
        });
        INDEX_subtractBodies(context, id + "interfaceCuts", baseId,
                [pivotToolId, endBoreId, recessPositiveId, recessNegativeId]);

        const bossCylinderPositiveId = id + "bossCylinderPositive";
        const bossCylinderNegativeId = id + "bossCylinderNegative";
        const bossLugPositiveId = id + "bossLugPositive";
        const bossLugNegativeId = id + "bossLugNegative";
        fCylinder(context, bossCylinderPositiveId, {
                "bottomCenter" : offset + vector(0, 4.65, 0) * millimeter,
                "topCenter" : offset + vector(0, 8.2, 0) * millimeter,
                "radius" : definition.jointBoreDiameter / 2
        });
        fCylinder(context, bossCylinderNegativeId, {
                "bottomCenter" : offset + vector(0, -8.2, 0) * millimeter,
                "topCenter" : offset + vector(0, -4.65, 0) * millimeter,
                "radius" : definition.jointBoreDiameter / 2
        });
        INDEX_extrudeXZ(context, bossLugPositiveId, offset, 8.2 * millimeter,
                9.5 * millimeter, INDEX_INTERMEDIATE_BOSS);
        INDEX_extrudeXZ(context, bossLugNegativeId, offset, -9.5 * millimeter,
                -8.2 * millimeter, INDEX_INTERMEDIATE_BOSS);
        INDEX_unionBodies(context, id + "bossUnion",
                [baseId, bossCylinderPositiveId, bossCylinderNegativeId,
                 bossLugPositiveId, bossLugNegativeId]);

        const pinPositiveId = id + "pinPositiveTool";
        const pinNegativeId = id + "pinNegativeTool";
        fCylinder(context, pinPositiveId, {
                "bottomCenter" : offset + vector(0, 4.65, 0) * millimeter,
                "topCenter" : offset + vector(0, 9.6, 0) * millimeter,
                "radius" : definition.pinBoreDiameter / 2
        });
        fCylinder(context, pinNegativeId, {
                "bottomCenter" : offset + vector(0, -9.6, 0) * millimeter,
                "topCenter" : offset + vector(0, -4.65, 0) * millimeter,
                "radius" : definition.pinBoreDiameter / 2
        });
        const trimPositiveId = id + "trimPositiveTool";
        const trimNegativeId = id + "trimNegativeTool";
        fCuboid(context, trimPositiveId, {
                "corner1" : offset + vector(-4.2, 4.5, -4.2) * millimeter,
                "corner2" : offset + vector(-2.2992577, 9.6, 4.2) * millimeter
        });
        fCuboid(context, trimNegativeId, {
                "corner1" : offset + vector(-4.2, -9.6, -4.2) * millimeter,
                "corner2" : offset + vector(-2.2992577, -4.5, 4.2) * millimeter
        });
        INDEX_subtractBodies(context, id + "pinAndTrim", baseId,
                [pinPositiveId, pinNegativeId, trimPositiveId, trimNegativeId]);
    });

annotation { "Feature Type Name" : "ORCA Shared Tip Carrier",
             "Feature Type Description" : "Shared DP-Free v10 carrier. Measured YZ sections form a ruled loft and the angled terminal tab is a measured polygonal extrusion." }
export const orcaTipCarrier = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Carrier sheet thickness" }
        isLength(definition.wallThickness, INDEX_TIP_CARRIER_WALL_BOUNDS);
        annotation { "Name" : "Offset X" }
        isLength(definition.offsetX, INDEX_OFFSET_X_BOUNDS);
        annotation { "Name" : "Offset Y" }
        isLength(definition.offsetY, INDEX_OFFSET_Y_BOUNDS);
        annotation { "Name" : "Offset Z" }
        isLength(definition.offsetZ, INDEX_OFFSET_Z_BOUNDS);
    }
    {
        if (definition.wallThickness <= 0 * millimeter)
        {
            throw regenError("Carrier sheet thickness must be positive.", ["wallThickness"]);
        }
        const offset = vector(definition.offsetX, definition.offsetY, definition.offsetZ);
        const sections = [
            { "origin" : vector(-25.0004262732, 0, 0) * millimeter,
              "points" : INDEX_chamferedRect(0.4156 * millimeter, 0.4156 * millimeter + definition.wallThickness,
                        5.5 * millimeter, 7.5 * millimeter, 0.2 * millimeter) },
            { "origin" : vector(-17.0791618659, 0, 0) * millimeter,
              "points" : INDEX_chamferedRect(-0.95 * millimeter, 0.4156 * millimeter + definition.wallThickness,
                        0.703 * millimeter, 12.297 * millimeter, 0.6 * millimeter) },
            { "origin" : vector(-8.8364441809, 0, 0) * millimeter,
              "points" : INDEX_chamferedRect(-2.596 * millimeter, 2.982 * millimeter,
                        0.181 * millimeter, 12.818 * millimeter, 0.8 * millimeter) },
            { "origin" : vector(-0.5937264959, 0, 0) * millimeter,
              "points" : INDEX_chamferedRect(-5.1256730292 * millimeter, 5.1256730292 * millimeter,
                        0 * millimeter, 13 * millimeter, 1.5 * millimeter) },
            { "origin" : vector(0, 0, 0) * millimeter,
              "points" : INDEX_chamferedRect(-5.1256730292 * millimeter, 5.1256730292 * millimeter,
                        0 * millimeter, 13 * millimeter, 1.5 * millimeter) }
        ];
        const carrierId = INDEX_loft(context, id + "carrier", offset, sections, X_DIRECTION, Y_DIRECTION);
        const tabId = id + "terminalTab";
        INDEX_extrudeXY(context, tabId, offset, 2.5 * millimeter, 10.5 * millimeter, INDEX_TIP_TAB);
        INDEX_unionBodies(context, id + "tabUnion", [carrierId, tabId]);
        const openingToolId = id + "openingTool";
        fCylinder(context, openingToolId, {
                "bottomCenter" : offset + vector(-18, 1.1199, 2.2593) * millimeter,
                "topCenter" : offset + vector(-18, 1.1199, 10.7407) * millimeter,
                "radius" : 2 * millimeter
        });
        INDEX_subtractBodies(context, id + "openingCut", carrierId, [openingToolId]);
    });

annotation { "Feature Type Name" : "ORCA Index Distal Body",
             "Feature Type Description" : "R-IP v49 distal structural body with measured bearing opening, central web, side walls and 1.5 mm tip-pin bore." }
export const orcaIndexDistalBody = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Tip pin bore" }
        isLength(definition.tipPinDiameter, INDEX_DISTAL_PIN_BORE_BOUNDS);
        annotation { "Name" : "Central web thickness" }
        isLength(definition.webThickness, INDEX_DISTAL_WEB_BOUNDS);
        annotation { "Name" : "Offset X" }
        isLength(definition.offsetX, INDEX_OFFSET_X_BOUNDS);
        annotation { "Name" : "Offset Y" }
        isLength(definition.offsetY, INDEX_OFFSET_Y_BOUNDS);
        annotation { "Name" : "Offset Z" }
        isLength(definition.offsetZ, INDEX_OFFSET_Z_BOUNDS);
    }
    {
        if (definition.tipPinDiameter <= 0 * millimeter || definition.webThickness <= 0 * millimeter)
        {
            throw regenError("Tip pin bore and web thickness must be positive.", ["tipPinDiameter", "webThickness"]);
        }
        const offset = vector(definition.offsetX, definition.offsetY, definition.offsetZ);
        const baseId = id + "base";
        const webId = id + "web";
        const backWallId = id + "backWall";
        const sidePositiveId = id + "sidePositive";
        const sideNegativeId = id + "sideNegative";
        const capId = id + "cap";
        INDEX_extrudeXZ(context, baseId, offset, -4.35 * millimeter, 4.35 * millimeter, INDEX_DISTAL_BASE);
        const bearingPocketPositiveId = id + "bearingPocketPositiveTool";
        const bearingPocketNegativeId = id + "bearingPocketNegativeTool";
        INDEX_extrudeXZ(context, bearingPocketPositiveId, offset, 3.5 * millimeter,
                4.35 * millimeter, INDEX_stadium(0 * millimeter, 0 * millimeter,
                        2.9 * millimeter, 2.634 * millimeter));
        INDEX_extrudeXZ(context, bearingPocketNegativeId, offset, -4.35 * millimeter,
                -3.5 * millimeter, INDEX_stadium(0 * millimeter, 0 * millimeter,
                        2.9 * millimeter, 2.634 * millimeter));
        INDEX_subtractBodies(context, id + "bearingPockets", baseId,
                [bearingPocketPositiveId, bearingPocketNegativeId]);
        INDEX_extrudeXZ(context, webId, offset, -definition.webThickness / 2,
                definition.webThickness / 2, INDEX_DISTAL_WEB);
        fCuboid(context, backWallId, {
                "corner1" : offset + vector(6.5, -5, -6) * millimeter,
                "corner2" : offset + vector(8, 5, 22.1662031) * millimeter
        });
        INDEX_extrudeXZ(context, sidePositiveId, offset, 4.15 * millimeter, 6.5 * millimeter, INDEX_DISTAL_SIDE);
        INDEX_extrudeXZ(context, sideNegativeId, offset, -6.5 * millimeter, -4.15 * millimeter, INDEX_DISTAL_SIDE);
        fCuboid(context, capId, {
                "corner1" : offset + vector(-1.2909, -4.15, 20) * millimeter,
                "corner2" : offset + vector(8, 4.15, 22.1662031) * millimeter
        });
        INDEX_unionBodies(context, id + "initialUnion",
                [baseId, webId, backWallId, sidePositiveId, sideNegativeId, capId]);

        const pinToolId = id + "pinTool";
        fCylinder(context, pinToolId, {
                "bottomCenter" : offset + vector(-1.5, 0, 16) * millimeter,
                "topCenter" : offset + vector(8.2, 0, 16) * millimeter,
                "radius" : definition.tipPinDiameter / 2
        });
        const counterboreToolId = id + "counterboreTool";
        fCylinder(context, counterboreToolId, {
                "bottomCenter" : offset + vector(6.4, 0, 16) * millimeter,
                "topCenter" : offset + vector(8.2, 0, 16) * millimeter,
                "radius" : 1.75 * millimeter
        });
        INDEX_subtractBodies(context, id + "interfaceCuts", baseId,
                [pinToolId, counterboreToolId]);

        const bossPositiveId = id + "bossPositive";
        const bossNegativeId = id + "bossNegative";
        fCylinder(context, bossPositiveId, {
                "bottomCenter" : offset + vector(0, 3.5, 0) * millimeter,
                "topCenter" : offset + vector(0, 7.5, 0) * millimeter,
                "radius" : 1.9 * millimeter
        });
        fCylinder(context, bossNegativeId, {
                "bottomCenter" : offset + vector(0, -7.5, 0) * millimeter,
                "topCenter" : offset + vector(0, -3.5, 0) * millimeter,
                "radius" : 1.9 * millimeter
        });
        INDEX_unionBodies(context, id + "bossUnion", [baseId, bossPositiveId, bossNegativeId]);
    });

annotation { "Feature Type Name" : "ORCA Index Distal Skin",
             "Feature Type Description" : "One DP-Skin-Round v46 skin: open proximal end, measured-section hollow loft and closed 2 mm tip. The source XCAF definition contains two coincident copies; this feature intentionally creates one." }
export const orcaIndexDistalSkin = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Tip closure thickness" }
        isLength(definition.wallThickness, INDEX_DISTAL_SKIN_WALL_BOUNDS);
        annotation { "Name" : "Offset X" }
        isLength(definition.offsetX, INDEX_OFFSET_X_BOUNDS);
        annotation { "Name" : "Offset Y" }
        isLength(definition.offsetY, INDEX_OFFSET_Y_BOUNDS);
        annotation { "Name" : "Offset Z" }
        isLength(definition.offsetZ, INDEX_OFFSET_Z_BOUNDS);
    }
    {
        if (definition.wallThickness <= 0 * millimeter || definition.wallThickness > 4.5 * millimeter)
        {
            throw regenError("Tip closure thickness must be greater than zero and at most 4.5 mm to preserve ordered loft sections.", ["wallThickness"]);
        }
        const offset = vector(definition.offsetX, definition.offsetY, definition.offsetZ);
        const outerSections = [
            { "origin" : vector(0, 0, 6.558789131) * millimeter,
              "points" : INDEX_chamferedRect(-3.964 * millimeter, 9.5735868598 * millimeter,
                        -9 * millimeter, 9 * millimeter, 2 * millimeter) },
            { "origin" : vector(0, 0, 20.29472631) * millimeter,
              "points" : INDEX_chamferedRect(-4.942 * millimeter, 9.456 * millimeter,
                        -9.9381632857 * millimeter, 9.9381632852 * millimeter, 3 * millimeter) },
            { "origin" : vector(0, 0, 37.5330327053) * millimeter,
              "points" : INDEX_chamferedRect(-12.7183617252 * millimeter, -1.289 * millimeter,
                        -8.039 * millimeter, 8.039 * millimeter, 2 * millimeter) },
            { "origin" : vector(0, 0, 42.215590531) * millimeter,
              "points" : INDEX_chamferedRect(-8.724 * millimeter, -6.546 * millimeter,
                        -4.744 * millimeter, 4.744 * millimeter, 1 * millimeter) }
        ];
        const innerSections = [
            { "origin" : vector(0, 0, 6.3) * millimeter,
              "points" : INDEX_chamferedRect(-2.116 * millimeter, 8 * millimeter,
                        -5 * millimeter, 5 * millimeter, 1.5 * millimeter) },
            { "origin" : vector(0, 0, 20.29472631) * millimeter,
              "points" : INDEX_chamferedRect(-2.116 * millimeter, 8 * millimeter,
                        -6.5 * millimeter, 6.5 * millimeter, 1.5 * millimeter) },
            { "origin" : vector(0, 0, 37.5330327053) * millimeter,
              "points" : INDEX_chamferedRect(-5.093 * millimeter, -2.156 * millimeter,
                        -5.733 * millimeter, 5.733 * millimeter, 1 * millimeter) },
            { "origin" : vector(0, 0, 42.215590531) * millimeter - vector(0, 0, 1) * definition.wallThickness,
              "points" : INDEX_chamferedRect(-7.9 * millimeter, -6.8 * millimeter,
                        -3.5 * millimeter, 3.5 * millimeter, 0.5 * millimeter) }
        ];
        const outerId = INDEX_loft(context, id + "outer", offset, outerSections, Z_DIRECTION, X_DIRECTION);
        const innerId = INDEX_loft(context, id + "inner", offset, innerSections, Z_DIRECTION, X_DIRECTION);
        INDEX_subtractBodies(context, id + "hollow", outerId, [innerId]);
    });
/*
 * ORCA middle finger, reconstructed from the exact XCAF definitions in
 * examples/orca/measurements/middle/measurements.json.  Organic B-spline
 * boundaries are deliberately simplified to measured polygons and pairwise
 * ruled section lofts; this module does not claim exact spline equivalence.
 *
 * MiddleFinger v28:2 reuses these five definitions through an assembly
 * transform.  No duplicate ring part features are defined here.
 */

const MIDDLE_OFFSET_X_BOUNDS =
{
    (meter) : [-0.2, 0, 0.2], (millimeter) : 0, (inch) : 0
} as LengthBoundSpec;
const MIDDLE_OFFSET_Y_BOUNDS =
{
    (meter) : [-0.2, 0, 0.2], (millimeter) : 0, (inch) : 0
} as LengthBoundSpec;
const MIDDLE_OFFSET_Z_BOUNDS =
{
    (meter) : [-0.2, 0, 0.2], (millimeter) : 0, (inch) : 0
} as LengthBoundSpec;

const MIDDLE_PROXIMAL_JOINT_BORE_BOUNDS =
{
    (meter) : [0.002, 0.007, 0.02], (millimeter) : 7, (inch) : 0.2756
} as LengthBoundSpec;
const MIDDLE_PROXIMAL_WEB_BOUNDS =
{
    (meter) : [0.0005, 0.00205, 0.01], (millimeter) : 2.05, (inch) : 0.0807
} as LengthBoundSpec;
const MIDDLE_PROXIMAL_SKIN_WALL_BOUNDS =
{
    (meter) : [0.0005, 0.002, 0.006], (millimeter) : 2, (inch) : 0.0787
} as LengthBoundSpec;
const MIDDLE_INTERMEDIATE_JOINT_BORE_BOUNDS =
{
    (meter) : [0.004, 0.0082, 0.016], (millimeter) : 8.2, (inch) : 0.3228
} as LengthBoundSpec;
const MIDDLE_INTERMEDIATE_PIN_BORE_BOUNDS =
{
    (meter) : [0.002, 0.007, 0.014], (millimeter) : 7, (inch) : 0.2756
} as LengthBoundSpec;
const MIDDLE_INTERMEDIATE_END_BORE_BOUNDS =
{
    (meter) : [0.003, 0.0058, 0.012], (millimeter) : 5.8, (inch) : 0.2283
} as LengthBoundSpec;
const MIDDLE_DISTAL_PIN_BORE_BOUNDS =
{
    (meter) : [0.0005, 0.0015, 0.004], (millimeter) : 1.5, (inch) : 0.0591
} as LengthBoundSpec;
const MIDDLE_DISTAL_WEB_BOUNDS =
{
    (meter) : [0.0005, 0.00175, 0.008], (millimeter) : 1.75, (inch) : 0.0689
} as LengthBoundSpec;
const MIDDLE_DISTAL_SKIN_WALL_BOUNDS =
{
    (meter) : [0.0005, 0.002, 0.0045], (millimeter) : 2, (inch) : 0.0787
} as LengthBoundSpec;

/* Dominant measured XZ wires. Curve samples become straight chords. */
const MIDDLE_PROXIMAL_WEB = [
    vector(-5.3934, 38.573) * millimeter,
    vector(-4.6107, 39.0059) * millimeter,
    vector(-2.6208, 38.358) * millimeter,
    vector(0.7428, 28.6468) * millimeter,
    vector(2.6779, 28.8341) * millimeter,
    vector(3.7342, 36.3094) * millimeter,
    vector(6.6957, 35.2315) * millimeter,
    vector(0.7421, 1.9403) * millimeter,
    vector(1.6837, 0.0731) * millimeter,
    vector(6.8125, -8.1977) * millimeter,
    vector(5.5, -8.5) * millimeter,
    vector(0, -8.5) * millimeter,
    vector(-8.5, 0) * millimeter,
    vector(-7.8982, 3.1413) * millimeter,
    vector(-6.6068, 6.6924) * millimeter,
    vector(-2.2815, 1.42) * millimeter,
    vector(-2.3488, 1.05) * millimeter,
    vector(-0.7421, 1.9403) * millimeter,
    vector(-0.037, 21.9507) * millimeter,
    vector(-0.3436, 23.9922) * millimeter
];
const MIDDLE_PROXIMAL_REINFORCEMENT = [
    vector(1.8062, 8.5616) * millimeter,
    vector(1.4907, 7.6053) * millimeter,
    vector(4.8678, 6.0305) * millimeter,
    vector(5.3975, 6.8869) * millimeter,
    vector(6.7029, 5.6244) * millimeter,
    vector(8.5, 4.7864) * millimeter,
    vector(8.5, -2.0767) * millimeter,
    vector(7.6282, -4.2864) * millimeter,
    vector(8.4873, -5.7762) * millimeter,
    vector(5.5, -8.5) * millimeter,
    vector(0, -8.5) * millimeter,
    vector(-7.8982, 3.1413) * millimeter,
    vector(-5.4501, 10.6546) * millimeter,
    vector(0, 8.75) * millimeter
];
const MIDDLE_PROXIMAL_BASE = [
    vector(-4.4797, 8.5) * millimeter,
    vector(7, 8.5) * millimeter,
    vector(7, -5.5) * millimeter,
    vector(5.5, -7) * millimeter,
    vector(0, -7) * millimeter,
    vector(-7, 0) * millimeter,
    vector(-6.5044, 2.587) * millimeter
];
const MIDDLE_PROXIMAL_TAB = [
    vector(-5.3146, 40.5445) * millimeter,
    vector(-6.3035, 43.6436) * millimeter,
    vector(-6.1201, 48.831) * millimeter,
    vector(-3.2698, 47.6121) * millimeter,
    vector(0.5, 49.5) * millimeter,
    vector(3.5346, 48.7571) * millimeter,
    vector(6.4211, 51.3797) * millimeter,
    vector(8.5, 46) * millimeter,
    vector(8.5, 36.1711) * millimeter,
    vector(1.2766, 38.8002) * millimeter,
    vector(0.0769, 39.0113) * millimeter,
    vector(-1.4896, 39.3466) * millimeter
];
const MIDDLE_PROXIMAL_CHEEK = [
    vector(-2.722, 16.697) * millimeter,
    vector(7, 16.697) * millimeter,
    vector(8.5, 24.948) * millimeter,
    vector(8.5, 36.171) * millimeter,
    vector(1.2766, 38.8002) * millimeter,
    vector(-5.626, 38.673) * millimeter,
    vector(-3.732, 24.924) * millimeter
];

/* Measured Z sections; values are millimetres and converted by the helpers. */
const MIDDLE_PROXIMAL_SKIN_OUTER = [
    { "position" : 4.1254308257, "u0" : -8.682135034, "u1" : 10.5, "v0" : -10.490027015, "v1" : 10.4901389973, "corner" : 3 },
    { "position" : 13.854266343, "u0" : -6.767216, "u1" : 10.5, "v0" : -9.623243, "v1" : 9.623152, "corner" : 3.5 },
    { "position" : 24.570652174, "u0" : -8.665327, "u1" : 10.5, "v0" : -10.124155, "v1" : 10.1242, "corner" : 4 },
    { "position" : 35.287038005, "u0" : -7.853911, "u1" : 10.5, "v0" : -10.488162, "v1" : 10.488162, "corner" : 3.5 },
    { "position" : 39.05572819, "u0" : -8.27, "u1" : 9.27, "v0" : -7.122, "v1" : 7.122, "corner" : 2.5 }
];
const MIDDLE_PROXIMAL_SKIN_INNER_MIDDLE = [
    { "position" : 13.854266343, "u0" : -4.735401, "u1" : 8.5, "v0" : -4.512299, "v1" : 4.512299, "corner" : 1.5 },
    { "position" : 24.570652174, "u0" : -3.728557, "u1" : 8.5, "v0" : -6.206669, "v1" : 6.206669, "corner" : 1.5 },
    { "position" : 35.287038005, "u0" : -5.565874, "u1" : 8.5, "v0" : -8.762747, "v1" : 8.762747, "corner" : 2 }
];
const MIDDLE_PROXIMAL_SKIN_INNER_START_Z = 3.9;
const MIDDLE_PROXIMAL_SKIN_INNER_END_Z = 39.3;
const MIDDLE_PROXIMAL_SKIN_MAX_WALL = 6;
const MIDDLE_PROXIMAL_BASE_POCKET_Y = 1.75;
const MIDDLE_PROXIMAL_BASE_POCKET_OUTER_Y = 9.6;
const MIDDLE_PROXIMAL_BOSS_OUTER_Y = 7.5;
const MIDDLE_PROXIMAL_POST_X = 1.2988;
const MIDDLE_PROXIMAL_POST_Z = 1.05;
const MIDDLE_PROXIMAL_POST_RADIUS = 1.05;
const MIDDLE_PROXIMAL_POST_Y = 7.5;
const MIDDLE_INTERMEDIATE_BRIDGE_SLOT_X0 = 9.3887;
const MIDDLE_INTERMEDIATE_BRIDGE_SLOT_X1 = 11.4378;

const MIDDLE_INTERMEDIATE_BASE = [
    vector(10.6312, -1.45) * millimeter,
    vector(12.3564, -0.7151) * millimeter,
    vector(12.3564, 0.3151) * millimeter,
    vector(11.4378, 1.05) * millimeter,
    vector(7.9788, 1.05) * millimeter,
    vector(8.1821, 2.0134) * millimeter,
    vector(9.9347, 6.8288) * millimeter,
    vector(0, 8.5) * millimeter,
    vector(-2.2992577, 8.1831) * millimeter,
    vector(-2.1354, 3.5) * millimeter,
    vector(-2.1354, -8.2274) * millimeter,
    vector(0, -8.5) * millimeter,
    vector(4.7401, -8.2365) * millimeter,
    vector(5.9081, -5.3939) * millimeter,
    vector(7.8675, -1.45) * millimeter
];
const MIDDLE_INTERMEDIATE_END = [
    vector(20.468, -4.2857) * millimeter,
    vector(20.9381, -3.3719) * millimeter,
    vector(23.5, 0) * millimeter,
    vector(20.9381, 3.3719) * millimeter,
    vector(20.468, 4.2857) * millimeter,
    vector(21.4041, 6.8577) * millimeter,
    vector(20, 7) * millimeter,
    vector(12.7058, 7.3968) * millimeter,
    vector(12.7058, -7.3964) * millimeter,
    vector(20, -7) * millimeter,
    vector(21.4041, -6.8577) * millimeter
];

const MIDDLE_DISTAL_BASE = [
    vector(6, -6.5) * millimeter,
    vector(6.5, -6) * millimeter,
    vector(6.5, 8) * millimeter,
    vector(-2.7738, 8) * millimeter,
    vector(-5.3211, 3.7331) * millimeter,
    vector(-8, 0) * millimeter,
    vector(0, -6.5) * millimeter
];
const MIDDLE_DISTAL_WEB = [
    vector(7.5646, -7.2458) * millimeter,
    vector(6, -8) * millimeter,
    vector(0, -8) * millimeter,
    vector(-8, 0) * millimeter,
    vector(-6.5491, 4.5945) * millimeter,
    vector(-6.2215, 5.0701) * millimeter,
    vector(2, 9) * millimeter,
    vector(2, 12) * millimeter,
    vector(5, 12) * millimeter,
    vector(5, 9) * millimeter,
    vector(4.0257, 0.453) * millimeter,
    vector(4.5359, -2) * millimeter
];
const MIDDLE_DISTAL_SIDE = [
    vector(1.205, 12) * millimeter,
    vector(5.505, 12) * millimeter,
    vector(8, 14) * millimeter,
    vector(8, 22.1662031) * millimeter,
    vector(6.5, 21.4667) * millimeter,
    vector(3.3546, 20) * millimeter,
    vector(-1.2909, 17.8338) * millimeter
];

const MIDDLE_DISTAL_SKIN_OUTER = [
    [6.558789131, [-3.964, 9.5735868598, -9, 9, 2]],
    [20.29472631, [-4.942, 9.456, -9.9381632857, 9.9381632852, 3]],
    [37.5330327053, [-12.7183617252, -1.289, -8.039, 8.039, 2]],
    [42.215590531, [-8.724, -6.546, -4.744, 4.744, 1]]
];
const MIDDLE_DISTAL_SKIN_INNER_FIXED = [
    [6.3, [-2.116, 8, -5, 5, 1.5]],
    [20.29472631, [-2.116, 8, -6.5, 6.5, 1.5]],
    [37.5330327053, [-5.093, -2.156, -5.733, 5.733, 1]]
];
const MIDDLE_DISTAL_SKIN_CAP = [-7.9, -6.8, -3.5, 3.5, 0.5];
const MIDDLE_DISTAL_SKIN_TIP_Z = 42.215590531;
const MIDDLE_DISTAL_SKIN_PRIOR_INNER_Z = 37.5330327053;
const MIDDLE_DISTAL_SKIN_MAX_WALL = 4.5;
const MIDDLE_DISTAL_BEARING_POCKET_Y = 2;

function MIDDLE_chamferedRect(u0 is ValueWithUnits, u1 is ValueWithUnits,
        v0 is ValueWithUnits, v1 is ValueWithUnits, corner is ValueWithUnits) returns array
{
    const c = min(corner, min((u1 - u0) / 2, (v1 - v0) / 2));
    return [
        vector(u0 + c, v0), vector(u1 - c, v0),
        vector(u1, v0 + c), vector(u1, v1 - c),
        vector(u1 - c, v1), vector(u0 + c, v1),
        vector(u0, v1 - c), vector(u0, v0 + c)
    ];
}

function MIDDLE_sectionPoints(spec is map) returns array
{
    return MIDDLE_chamferedRect(spec.u0 * millimeter, spec.u1 * millimeter,
            spec.v0 * millimeter, spec.v1 * millimeter, spec.corner * millimeter);
}

/* Flattened circular opening measured at the articulation interfaces. */
function MIDDLE_stadium(cx is ValueWithUnits, cy is ValueWithUnits,
        radius is ValueWithUnits, flat is ValueWithUnits) returns array
{
    const theta = acos(flat / radius);
    const segments = 6;
    var points = [
        vector(cx + flat, cy - radius * sin(theta)),
        vector(cx + flat, cy + radius * sin(theta))
    ];
    for (var i = 1; i <= segments; i += 1)
    {
        const angle = theta + (PI * radian - 2 * theta) * i / segments;
        points = append(points, vector(cx + radius * cos(angle), cy + radius * sin(angle)));
    }
    points = append(points, vector(cx - flat, cy - radius * sin(theta)));
    for (var i = 1; i < segments; i += 1)
    {
        const angle = PI * radian + theta + (PI * radian - 2 * theta) * i / segments;
        points = append(points, vector(cx + radius * cos(angle), cy + radius * sin(angle)));
    }
    return points;
}

function MIDDLE_sketch(context is Context, profileId is Id, sketchPlane is Plane, points is array) returns Sketch
{
    const profile = newSketchOnPlane(context, profileId, { "sketchPlane" : sketchPlane });
    const count = size(points);
    for (var i = 0; i < count; i += 1)
    {
        const next = (i + 1 == count) ? 0 : i + 1;
        skLineSegment(profile, "segment" ~ i, {
                "start" : points[i], "end" : points[next]
        });
    }
    skSolve(profile);
    return profile;
}

function MIDDLE_extrude(context is Context, solidId is Id, offset is Vector,
        origin is Vector, sketchNormal is Vector, xDirection is Vector,
        extrudeDirection is Vector, points is array, depth is ValueWithUnits)
{
    const profileId = solidId + "profile";
    MIDDLE_sketch(context, profileId,
            plane(origin + offset, sketchNormal, xDirection), points);
    opExtrude(context, solidId, {
            "entities" : qSketchRegion(profileId, true),
            "direction" : extrudeDirection,
            "endBound" : BoundingType.BLIND,
            "endDepth" : depth
    });
    opDeleteBodies(context, solidId + "deleteProfile", {
            "entities" : qCreatedBy(profileId, EntityType.BODY)
    });
}

/* XZ sketches use a -Y plane normal so local sketch Y is world +Z. */
function MIDDLE_extrudeXZ(context is Context, solidId is Id, offset is Vector,
        y0 is ValueWithUnits, y1 is ValueWithUnits, points is array)
{
    MIDDLE_extrude(context, solidId, offset, vector(0 * millimeter, y0, 0 * millimeter),
            -Y_DIRECTION, X_DIRECTION, Y_DIRECTION, points, y1 - y0);
}

function MIDDLE_extrudeXY(context is Context, solidId is Id, offset is Vector,
        z0 is ValueWithUnits, z1 is ValueWithUnits, points is array)
{
    MIDDLE_extrude(context, solidId, offset, vector(0 * millimeter, 0 * millimeter, z0),
            Z_DIRECTION, X_DIRECTION, Z_DIRECTION, points, z1 - z0);
}

function MIDDLE_unionBodies(context is Context, unionId is Id, bodyIds is array)
{
    if (size(bodyIds) < 2)
    {
        return;
    }
    var tools = [];
    for (var i = 0; i < size(bodyIds); i += 1)
    {
        tools = append(tools, qCreatedBy(bodyIds[i], EntityType.BODY));
    }
    opBoolean(context, unionId + "boolean", {
            "tools" : qUnion(tools),
            "operationType" : BooleanOperationType.UNION
    });
}

function MIDDLE_subtractBodies(context is Context, cutId is Id, targetId is Id, toolIds is array)
{
    if (size(toolIds) == 0)
    {
        return;
    }
    var tools = [];
    for (var i = 0; i < size(toolIds); i += 1)
    {
        tools = append(tools, qCreatedBy(toolIds[i], EntityType.BODY));
    }
    opBoolean(context, cutId + "boolean", {
            "tools" : qUnion(tools),
            "targets" : qCreatedBy(targetId, EntityType.BODY),
            "operationType" : BooleanOperationType.SUBTRACTION
    });
}

/* Each adjacent pair is a separate two-section ruled span. */
function MIDDLE_loft(context is Context, loftId is Id, offset is Vector,
        sections is array, normal is Vector, xDirection is Vector) returns Id
{
    var spanIds = [];
    for (var i = 0; i < size(sections) - 1; i += 1)
    {
        const spanId = loftId + ("span" ~ i);
        const startProfileId = spanId + "startProfile";
        const endProfileId = spanId + "endProfile";
        MIDDLE_sketch(context, startProfileId,
                plane(sections[i].origin + offset, normal, xDirection), sections[i].points);
        MIDDLE_sketch(context, endProfileId,
                plane(sections[i + 1].origin + offset, normal, xDirection), sections[i + 1].points);
        const solidId = spanId + "loft";
        opLoft(context, solidId, {
                "profileSubqueries" : [
                    qSketchRegion(startProfileId, true),
                    qSketchRegion(endProfileId, true)
                ],
                "bodyType" : ToolBodyType.SOLID
        });
        opDeleteBodies(context, spanId + "deleteProfiles", {
                "entities" : qUnion([
                    qCreatedBy(startProfileId, EntityType.BODY),
                    qCreatedBy(endProfileId, EntityType.BODY)
                ])
        });
        spanIds = append(spanIds, solidId);
    }
    MIDDLE_unionBodies(context, loftId + "spanUnion", spanIds);
    return spanIds[0];
}

function MIDDLE_loftSpecs(context is Context, loftId is Id, offset is Vector,
        specs is array) returns Id
{
    var sections = [];
    for (var i = 0; i < size(specs); i += 1)
    {
        sections = append(sections, {
                "origin" : vector(0, 0, specs[i].position) * millimeter,
                "points" : MIDDLE_sectionPoints(specs[i])
        });
    }
    return MIDDLE_loft(context, loftId, offset, sections, Z_DIRECTION, X_DIRECTION);
}

function MIDDLE_proximalSkinInnerSpecs(wallMM is number) returns array
{
    if (wallMM <= 0 || wallMM > MIDDLE_PROXIMAL_SKIN_MAX_WALL)
    {
        throw regenError("Proximal-skin wall thickness must be in (0, 6] mm.", ["wallThickness"]);
    }
    const outerFirst = MIDDLE_PROXIMAL_SKIN_OUTER[0];
    const outerLast = MIDDLE_PROXIMAL_SKIN_OUTER[size(MIDDLE_PROXIMAL_SKIN_OUTER) - 1];
    var sections = [
        {
            "position" : MIDDLE_PROXIMAL_SKIN_INNER_START_Z,
            "u0" : outerFirst.u0 + wallMM,
            "u1" : outerFirst.u1 - wallMM,
            "v0" : outerFirst.v0 + wallMM,
            "v1" : outerFirst.v1 - wallMM,
            "corner" : 2.5
        }
    ];
    for (var i = 0; i < size(MIDDLE_PROXIMAL_SKIN_INNER_MIDDLE); i += 1)
    {
        const item = MIDDLE_PROXIMAL_SKIN_INNER_MIDDLE[i];
        sections = append(sections, {
                "position" : item.position,
                "u0" : item.u0,
                "u1" : item.u1,
                "v0" : item.v0,
                "v1" : item.v1,
                "corner" : item.corner
        });
    }
    sections = append(sections, {
            "position" : MIDDLE_PROXIMAL_SKIN_INNER_END_Z,
            "u0" : outerLast.u0 + wallMM,
            "u1" : outerLast.u1 - wallMM,
            "v0" : outerLast.v0 + wallMM,
            "v1" : outerLast.v1 - wallMM,
            "corner" : 1
    });
    return sections;
}

function MIDDLE_distalSkinOuterSections() returns array
{
    var sections = [];
    for (var i = 0; i < size(MIDDLE_DISTAL_SKIN_OUTER); i += 1)
    {
        const item = MIDDLE_DISTAL_SKIN_OUTER[i];
        sections = append(sections, {
                "origin" : vector(0, 0, item[0]) * millimeter,
                "points" : MIDDLE_chamferedRect(item[1][0] * millimeter,
                        item[1][1] * millimeter, item[1][2] * millimeter,
                        item[1][3] * millimeter, item[1][4] * millimeter)
        });
    }
    return sections;
}

function MIDDLE_distalSkinInnerSections(wallMM is number) returns array
{
    var sections = [];
    for (var i = 0; i < size(MIDDLE_DISTAL_SKIN_INNER_FIXED); i += 1)
    {
        const item = MIDDLE_DISTAL_SKIN_INNER_FIXED[i];
        sections = append(sections, {
                "origin" : vector(0, 0, item[0]) * millimeter,
                "points" : MIDDLE_chamferedRect(item[1][0] * millimeter,
                        item[1][1] * millimeter, item[1][2] * millimeter,
                        item[1][3] * millimeter, item[1][4] * millimeter)
        });
    }
    const capPosition = MIDDLE_DISTAL_SKIN_TIP_Z - wallMM;
    if (capPosition <= MIDDLE_DISTAL_SKIN_PRIOR_INNER_Z && wallMM > 0)
    {
        throw regenError("Distal-skin cap would reverse the inner loft.", ["wallThickness"]);
    }
    sections = append(sections, {
            "origin" : vector(0, 0, capPosition) * millimeter,
            "points" : MIDDLE_chamferedRect(MIDDLE_DISTAL_SKIN_CAP[0] * millimeter,
                    MIDDLE_DISTAL_SKIN_CAP[1] * millimeter, MIDDLE_DISTAL_SKIN_CAP[2] * millimeter,
                    MIDDLE_DISTAL_SKIN_CAP[3] * millimeter, MIDDLE_DISTAL_SKIN_CAP[4] * millimeter)
    });
    return sections;
}

annotation { "Feature Type Name" : "ORCA Middle Proximal Body",
             "Feature Type Description" : "Measured R-M-PP v22 structural web, reinforcement, side cheeks, articulation bores, walls and distal clevis. Organic blends are polygonal simplifications." }
export const orcaMiddleProximalBody = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Distal joint bore" }
        isLength(definition.jointBoreDiameter, MIDDLE_PROXIMAL_JOINT_BORE_BOUNDS);
        annotation { "Name" : "Central web thickness" }
        isLength(definition.webThickness, MIDDLE_PROXIMAL_WEB_BOUNDS);
        annotation { "Name" : "Offset X" }
        isLength(definition.offsetX, MIDDLE_OFFSET_X_BOUNDS);
        annotation { "Name" : "Offset Y" }
        isLength(definition.offsetY, MIDDLE_OFFSET_Y_BOUNDS);
        annotation { "Name" : "Offset Z" }
        isLength(definition.offsetZ, MIDDLE_OFFSET_Z_BOUNDS);
    }
    {
        if (definition.webThickness <= 0 * millimeter || definition.jointBoreDiameter <= 0 * millimeter)
        {
            throw regenError("Web thickness and joint bore must be positive.", ["webThickness", "jointBoreDiameter"]);
        }
        const offset = vector(definition.offsetX, definition.offsetY, definition.offsetZ);
        const webId = id + "web";
        const reinforcementId = id + "reinforcement";
        const baseId = id + "base";
        const backWallId = id + "backWall";
        const cheekPositiveId = id + "cheekPositive";
        const cheekNegativeId = id + "cheekNegative";
        const tabId = id + "distalTab";
        MIDDLE_extrudeXZ(context, webId, offset, 0.75 * millimeter,
                0.75 * millimeter + definition.webThickness, MIDDLE_PROXIMAL_WEB);
        MIDDLE_extrudeXZ(context, reinforcementId, offset, -2.5 * millimeter,
                -1.5 * millimeter, MIDDLE_PROXIMAL_REINFORCEMENT);
        MIDDLE_extrudeXZ(context, baseId, offset, -8 * millimeter,
                8 * millimeter, MIDDLE_PROXIMAL_BASE);
        fCuboid(context, backWallId, {
                "corner1" : offset + vector(7, -8, -5.5) * millimeter,
                "corner2" : offset + vector(8.5, 8, 46) * millimeter
        });
        MIDDLE_extrudeXZ(context, cheekPositiveId, offset, 4.15 * millimeter,
                6.5 * millimeter, MIDDLE_PROXIMAL_CHEEK);
        MIDDLE_extrudeXZ(context, cheekNegativeId, offset, -6.5 * millimeter,
                -4.15 * millimeter, MIDDLE_PROXIMAL_CHEEK);
        MIDDLE_extrudeXZ(context, tabId, offset, -9.5 * millimeter,
                9.5 * millimeter, MIDDLE_PROXIMAL_TAB);
        MIDDLE_unionBodies(context, id + "initialUnion",
                [webId, reinforcementId, baseId, backWallId, cheekPositiveId, cheekNegativeId, tabId]);

        const basePocketPositiveId = id + "basePocketPositiveTool";
        MIDDLE_extrudeXZ(context, basePocketPositiveId, offset,
                MIDDLE_PROXIMAL_BASE_POCKET_Y * millimeter,
                MIDDLE_PROXIMAL_BASE_POCKET_OUTER_Y * millimeter,
                MIDDLE_stadium(0 * millimeter, 0 * millimeter,
                        2.9 * millimeter, 2.634 * millimeter));
        const basePocketNegativeId = id + "basePocketNegativeTool";
        MIDDLE_extrudeXZ(context, basePocketNegativeId, offset,
                -MIDDLE_PROXIMAL_BASE_POCKET_OUTER_Y * millimeter,
                -MIDDLE_PROXIMAL_BASE_POCKET_Y * millimeter,
                MIDDLE_stadium(0 * millimeter, 0 * millimeter,
                        2.9 * millimeter, 2.634 * millimeter));
        const jointBoreId = id + "jointBoreTool";
        fCylinder(context, jointBoreId, {
                "bottomCenter" : offset + vector(0.5, -9.6, 46) * millimeter,
                "topCenter" : offset + vector(0.5, 9.6, 46) * millimeter,
                "radius" : definition.jointBoreDiameter / 2
        });
        MIDDLE_subtractBodies(context, id + "articulationCuts", webId,
                [basePocketPositiveId, basePocketNegativeId, jointBoreId]);

        const bossPositiveId = id + "bossPositive";
        const bossNegativeId = id + "bossNegative";
        fCylinder(context, bossPositiveId, {
                "bottomCenter" : offset + vector(0, 4.35, 0) * millimeter,
                "topCenter" : offset + vector(0, MIDDLE_PROXIMAL_BOSS_OUTER_Y, 0) * millimeter,
                "radius" : 1.9 * millimeter
        });
        fCylinder(context, bossNegativeId, {
                "bottomCenter" : offset + vector(0, -MIDDLE_PROXIMAL_BOSS_OUTER_Y, 0) * millimeter,
                "topCenter" : offset + vector(0, -4.35, 0) * millimeter,
                "radius" : 1.9 * millimeter
        });
        const upperBossPositiveId = id + "upperBossPositive";
        const upperBossNegativeId = id + "upperBossNegative";
        fCylinder(context, upperBossPositiveId, {
                "bottomCenter" : offset + vector(0, 4.35, 23) * millimeter,
                "topCenter" : offset + vector(0, MIDDLE_PROXIMAL_BOSS_OUTER_Y, 23) * millimeter,
                "radius" : 1.9 * millimeter
        });
        fCylinder(context, upperBossNegativeId, {
                "bottomCenter" : offset + vector(0, -MIDDLE_PROXIMAL_BOSS_OUTER_Y, 23) * millimeter,
                "topCenter" : offset + vector(0, -4.35, 23) * millimeter,
                "radius" : 1.9 * millimeter
        });
        const postPositiveId = id + "postPositive";
        const postNegativeId = id + "postNegative";
        fCylinder(context, postPositiveId, {
                "bottomCenter" : offset + vector(MIDDLE_PROXIMAL_POST_X, -MIDDLE_PROXIMAL_POST_Y, MIDDLE_PROXIMAL_POST_Z) * millimeter,
                "topCenter" : offset + vector(MIDDLE_PROXIMAL_POST_X, MIDDLE_PROXIMAL_POST_Y, MIDDLE_PROXIMAL_POST_Z) * millimeter,
                "radius" : MIDDLE_PROXIMAL_POST_RADIUS * millimeter
        });
        fCylinder(context, postNegativeId, {
                "bottomCenter" : offset + vector(-MIDDLE_PROXIMAL_POST_X, -MIDDLE_PROXIMAL_POST_Y, MIDDLE_PROXIMAL_POST_Z) * millimeter,
                "topCenter" : offset + vector(-MIDDLE_PROXIMAL_POST_X, MIDDLE_PROXIMAL_POST_Y, MIDDLE_PROXIMAL_POST_Z) * millimeter,
                "radius" : MIDDLE_PROXIMAL_POST_RADIUS * millimeter
        });
        MIDDLE_unionBodies(context, id + "bossUnion",
                [webId, bossPositiveId, bossNegativeId, upperBossPositiveId, upperBossNegativeId,
                 postPositiveId, postNegativeId]);
    });

annotation { "Feature Type Name" : "ORCA Middle Proximal Skin",
             "Feature Type Description" : "Open-ended M-PP-Skin v39 shell lofted through measured Z sections, with measured lower cavity and simplified upper wall." }
export const orcaMiddleProximalSkin = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "End wall thickness" }
        isLength(definition.wallThickness, MIDDLE_PROXIMAL_SKIN_WALL_BOUNDS);
        annotation { "Name" : "Offset X" }
        isLength(definition.offsetX, MIDDLE_OFFSET_X_BOUNDS);
        annotation { "Name" : "Offset Y" }
        isLength(definition.offsetY, MIDDLE_OFFSET_Y_BOUNDS);
        annotation { "Name" : "Offset Z" }
        isLength(definition.offsetZ, MIDDLE_OFFSET_Z_BOUNDS);
    }
    {
        if (definition.wallThickness <= 0 * millimeter ||
                definition.wallThickness > MIDDLE_PROXIMAL_SKIN_MAX_WALL * millimeter)
        {
            throw regenError("Wall thickness must be greater than zero and at most 6 mm to preserve ordered loft sections.", ["wallThickness"]);
        }
        const offset = vector(definition.offsetX, definition.offsetY, definition.offsetZ);
        const outerId = MIDDLE_loftSpecs(context, id + "outer", offset, MIDDLE_PROXIMAL_SKIN_OUTER);
        const innerId = MIDDLE_loftSpecs(context, id + "inner", offset,
                MIDDLE_proximalSkinInnerSpecs(definition.wallThickness / millimeter));
        MIDDLE_subtractBodies(context, id + "hollow", outerId, [innerId]);
    });

annotation { "Feature Type Name" : "ORCA Middle Intermediate Body",
             "Feature Type Description" : "R-AP-NoSensor v13 right-angle link with measured 8.2 mm pivot, 7 mm pin opening and flattened distal bearing opening." }
export const orcaMiddleIntermediateBody = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Proximal pivot bore" }
        isLength(definition.jointBoreDiameter, MIDDLE_INTERMEDIATE_JOINT_BORE_BOUNDS);
        annotation { "Name" : "Outer pin bore" }
        isLength(definition.pinBoreDiameter, MIDDLE_INTERMEDIATE_PIN_BORE_BOUNDS);
        annotation { "Name" : "Distal bearing diameter" }
        isLength(definition.endBoreDiameter, MIDDLE_INTERMEDIATE_END_BORE_BOUNDS);
        annotation { "Name" : "Offset X" }
        isLength(definition.offsetX, MIDDLE_OFFSET_X_BOUNDS);
        annotation { "Name" : "Offset Y" }
        isLength(definition.offsetY, MIDDLE_OFFSET_Y_BOUNDS);
        annotation { "Name" : "Offset Z" }
        isLength(definition.offsetZ, MIDDLE_OFFSET_Z_BOUNDS);
    }
    {
        if (definition.jointBoreDiameter <= definition.pinBoreDiameter || definition.endBoreDiameter <= 0 * millimeter)
        {
            throw regenError("Pivot bore must exceed pin bore; distal bearing must be positive.",
                    ["jointBoreDiameter", "pinBoreDiameter", "endBoreDiameter"]);
        }
        const offset = vector(definition.offsetX, definition.offsetY, definition.offsetZ);
        const baseId = id + "base";
        const endId = id + "end";
        const bridgeId = id + "bridge";
        MIDDLE_extrudeXZ(context, baseId, offset, -8 * millimeter, 8 * millimeter, MIDDLE_INTERMEDIATE_BASE);
        MIDDLE_extrudeXY(context, endId, offset, -4.35 * millimeter, 4.35 * millimeter, MIDDLE_INTERMEDIATE_END);
        fCuboid(context, bridgeId, {
                "corner1" : offset + vector(7.8, -4.65, -1.45) * millimeter,
                "corner2" : offset + vector(13, 4.65, 1.05) * millimeter
        });
        MIDDLE_unionBodies(context, id + "initialUnion", [baseId, endId, bridgeId]);

        const pivotToolId = id + "pivotTool";
        fCylinder(context, pivotToolId, {
                "bottomCenter" : offset + vector(0, -9.6, 0) * millimeter,
                "topCenter" : offset + vector(0, 9.6, 0) * millimeter,
                "radius" : definition.jointBoreDiameter / 2
        });
        const bridgeSlotId = id + "bridgeSlotTool";
        fCuboid(context, bridgeSlotId, {
                "corner1" : offset + vector(MIDDLE_INTERMEDIATE_BRIDGE_SLOT_X0, -3.15, -1.45) * millimeter,
                "corner2" : offset + vector(MIDDLE_INTERMEDIATE_BRIDGE_SLOT_X1, 3.15, 1.05) * millimeter
        });
        const endBoreId = id + "endBoreTool";
        const endRadius = definition.endBoreDiameter / 2;
        MIDDLE_extrudeXY(context, endBoreId, offset, -3.7 * millimeter, 3.7 * millimeter,
                MIDDLE_stadium(20 * millimeter, 0 * millimeter, endRadius, endRadius * (2.634 / 2.9)));
        const recessPositiveId = id + "recessPositiveTool";
        const recessNegativeId = id + "recessNegativeTool";
        fCylinder(context, recessPositiveId, {
                "bottomCenter" : offset + vector(18.72723, 5.35071, -1.65) * millimeter,
                "topCenter" : offset + vector(18.72723, 5.35071, 1.25) * millimeter,
                "radius" : 2 * millimeter
        });
        fCylinder(context, recessNegativeId, {
                "bottomCenter" : offset + vector(18.72723, -5.35071, -1.65) * millimeter,
                "topCenter" : offset + vector(18.72723, -5.35071, 1.25) * millimeter,
                "radius" : 2 * millimeter
        });
        MIDDLE_subtractBodies(context, id + "interfaceCuts", baseId,
                [pivotToolId, bridgeSlotId, endBoreId, recessPositiveId, recessNegativeId]);

        const washerPositiveId = id + "washerPositive";
        const washerNegativeId = id + "washerNegative";
        fCylinder(context, washerPositiveId, {
                "bottomCenter" : offset + vector(0, 7.7, 0) * millimeter,
                "topCenter" : offset + vector(0, 9.5, 0) * millimeter,
                "radius" : definition.jointBoreDiameter / 2
        });
        fCylinder(context, washerNegativeId, {
                "bottomCenter" : offset + vector(0, -9.5, 0) * millimeter,
                "topCenter" : offset + vector(0, -7.7, 0) * millimeter,
                "radius" : definition.jointBoreDiameter / 2
        });
        MIDDLE_unionBodies(context, id + "washerUnion", [baseId, washerPositiveId, washerNegativeId]);

        const pinToolId = id + "pinTool";
        fCylinder(context, pinToolId, {
                "bottomCenter" : offset + vector(0, -9.6, 0) * millimeter,
                "topCenter" : offset + vector(0, 9.6, 0) * millimeter,
                "radius" : definition.pinBoreDiameter / 2
        });
        const trimPositiveId = id + "trimPositiveTool";
        const trimNegativeId = id + "trimNegativeTool";
        fCuboid(context, trimPositiveId, {
                "corner1" : offset + vector(-4.2, 7.7, -4.2) * millimeter,
                "corner2" : offset + vector(-2.2992577, 9.6, 4.2) * millimeter
        });
        fCuboid(context, trimNegativeId, {
                "corner1" : offset + vector(-4.2, -9.6, -4.2) * millimeter,
                "corner2" : offset + vector(-2.2992577, -7.7, 4.2) * millimeter
        });
        MIDDLE_subtractBodies(context, id + "pinAndTrim", baseId,
                [pinToolId, trimPositiveId, trimNegativeId]);
    });

annotation { "Feature Type Name" : "ORCA Middle Distal Body",
             "Feature Type Description" : "R-IP v50 distal structural body with measured bearing opening, central web, side walls and 1.5 mm tip-pin bore." }
export const orcaMiddleDistalBody = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Tip pin bore" }
        isLength(definition.tipPinDiameter, MIDDLE_DISTAL_PIN_BORE_BOUNDS);
        annotation { "Name" : "Central web thickness" }
        isLength(definition.webThickness, MIDDLE_DISTAL_WEB_BOUNDS);
        annotation { "Name" : "Offset X" }
        isLength(definition.offsetX, MIDDLE_OFFSET_X_BOUNDS);
        annotation { "Name" : "Offset Y" }
        isLength(definition.offsetY, MIDDLE_OFFSET_Y_BOUNDS);
        annotation { "Name" : "Offset Z" }
        isLength(definition.offsetZ, MIDDLE_OFFSET_Z_BOUNDS);
    }
    {
        if (definition.tipPinDiameter <= 0 * millimeter || definition.webThickness <= 0 * millimeter)
        {
            throw regenError("Tip pin bore and web thickness must be positive.", ["tipPinDiameter", "webThickness"]);
        }
        const offset = vector(definition.offsetX, definition.offsetY, definition.offsetZ);
        const baseId = id + "base";
        const webId = id + "web";
        const backWallId = id + "backWall";
        const sidePositiveId = id + "sidePositive";
        const sideNegativeId = id + "sideNegative";
        const capId = id + "cap";
        MIDDLE_extrudeXZ(context, baseId, offset, -4.35 * millimeter, 4.35 * millimeter, MIDDLE_DISTAL_BASE);
        MIDDLE_extrudeXZ(context, webId, offset, -definition.webThickness / 2,
                definition.webThickness / 2, MIDDLE_DISTAL_WEB);
        fCuboid(context, backWallId, {
                "corner1" : offset + vector(6.5, -5, -6) * millimeter,
                "corner2" : offset + vector(8, 5, 22.1662031) * millimeter
        });
        MIDDLE_extrudeXZ(context, sidePositiveId, offset, 4.15 * millimeter, 6.5 * millimeter, MIDDLE_DISTAL_SIDE);
        MIDDLE_extrudeXZ(context, sideNegativeId, offset, -6.5 * millimeter, -4.15 * millimeter, MIDDLE_DISTAL_SIDE);
        fCuboid(context, capId, {
                "corner1" : offset + vector(-1.2909, -4.15, 20) * millimeter,
                "corner2" : offset + vector(8, 4.15, 22.1662031) * millimeter
        });
        MIDDLE_unionBodies(context, id + "initialUnion",
                [baseId, webId, backWallId, sidePositiveId, sideNegativeId, capId]);

        const bearingPocketPositiveId = id + "bearingPocketPositiveTool";
        MIDDLE_extrudeXZ(context, bearingPocketPositiveId, offset,
                MIDDLE_DISTAL_BEARING_POCKET_Y * millimeter, 7.6 * millimeter,
                MIDDLE_stadium(0 * millimeter, 0 * millimeter, 2.9 * millimeter, 2.634 * millimeter));
        const bearingPocketNegativeId = id + "bearingPocketNegativeTool";
        MIDDLE_extrudeXZ(context, bearingPocketNegativeId, offset, -7.6 * millimeter,
                -MIDDLE_DISTAL_BEARING_POCKET_Y * millimeter,
                MIDDLE_stadium(0 * millimeter, 0 * millimeter, 2.9 * millimeter, 2.634 * millimeter));
        const pinToolId = id + "pinTool";
        fCylinder(context, pinToolId, {
                "bottomCenter" : offset + vector(-1.5, 0, 16) * millimeter,
                "topCenter" : offset + vector(8.2, 0, 16) * millimeter,
                "radius" : definition.tipPinDiameter / 2
        });
        const counterboreToolId = id + "counterboreTool";
        fCylinder(context, counterboreToolId, {
                "bottomCenter" : offset + vector(6.4, 0, 16) * millimeter,
                "topCenter" : offset + vector(8.2, 0, 16) * millimeter,
                "radius" : 1.75 * millimeter
        });
        MIDDLE_subtractBodies(context, id + "interfaceCuts", baseId,
                [bearingPocketPositiveId, bearingPocketNegativeId, pinToolId, counterboreToolId]);

        const bossPositiveId = id + "bossPositive";
        const bossNegativeId = id + "bossNegative";
        fCylinder(context, bossPositiveId, {
                "bottomCenter" : offset + vector(0, MIDDLE_DISTAL_BEARING_POCKET_Y, 0) * millimeter,
                "topCenter" : offset + vector(0, 7.5, 0) * millimeter,
                "radius" : 1.9 * millimeter
        });
        fCylinder(context, bossNegativeId, {
                "bottomCenter" : offset + vector(0, -7.5, 0) * millimeter,
                "topCenter" : offset + vector(0, -MIDDLE_DISTAL_BEARING_POCKET_Y, 0) * millimeter,
                "radius" : 1.9 * millimeter
        });
        MIDDLE_unionBodies(context, id + "bossUnion", [baseId, bossPositiveId, bossNegativeId]);
    });

annotation { "Feature Type Name" : "ORCA Middle Distal Skin",
             "Feature Type Description" : "One DP-Skin-Round v47 skin: open proximal end, measured-section hollow loft and closed 2 mm tip. The source XCAF definition contains two coincident copies; this feature intentionally creates one." }
export const orcaMiddleDistalSkin = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Tip closure thickness" }
        isLength(definition.wallThickness, MIDDLE_DISTAL_SKIN_WALL_BOUNDS);
        annotation { "Name" : "Offset X" }
        isLength(definition.offsetX, MIDDLE_OFFSET_X_BOUNDS);
        annotation { "Name" : "Offset Y" }
        isLength(definition.offsetY, MIDDLE_OFFSET_Y_BOUNDS);
        annotation { "Name" : "Offset Z" }
        isLength(definition.offsetZ, MIDDLE_OFFSET_Z_BOUNDS);
    }
    {
        if (definition.wallThickness <= 0 * millimeter ||
                definition.wallThickness > MIDDLE_DISTAL_SKIN_MAX_WALL * millimeter)
        {
            throw regenError("Tip closure thickness must be greater than zero and at most 4.5 mm to preserve ordered loft sections.", ["wallThickness"]);
        }
        const offset = vector(definition.offsetX, definition.offsetY, definition.offsetZ);
        const outerSections = MIDDLE_distalSkinOuterSections();
        const innerSections = MIDDLE_distalSkinInnerSections(definition.wallThickness / millimeter);
        const outerId = MIDDLE_loft(context, id + "outer", offset, outerSections, Z_DIRECTION, X_DIRECTION);
        const innerId = MIDDLE_loft(context, id + "inner", offset, innerSections, Z_DIRECTION, X_DIRECTION);
        MIDDLE_subtractBodies(context, id + "hollow", outerId, [innerId]);
    });
/*
 * ORCA pinky finger proximal module, reconstructed from the exact XCAF
 * definitions in examples/orca/measurements/pinky/measurements.json.
 * Organic B-spline boundaries are deliberately simplified to measured polygons
 * and pairwise ruled section lofts; this module does not claim exact spline
 * equivalence.
 *
 * This module owns only R-P-PP v22 and P-PP-Skin v2.  The pinky intermediate
 * body, shared tip carrier, distal body and distal skin are reused from the
 * middle/index modules through reuse-map.json; they are never redefined here.
 */

const PINKY_OFFSET_X_BOUNDS =
{
    (meter) : [-0.2, 0, 0.2], (millimeter) : 0, (inch) : 0
} as LengthBoundSpec;
const PINKY_OFFSET_Y_BOUNDS =
{
    (meter) : [-0.2, 0, 0.2], (millimeter) : 0, (inch) : 0
} as LengthBoundSpec;
const PINKY_OFFSET_Z_BOUNDS =
{
    (meter) : [-0.2, 0, 0.2], (millimeter) : 0, (inch) : 0
} as LengthBoundSpec;

/* Measured stepped distal bore: R3.5 through the clevis ears with an internal
 * R4.1 relief over |Y| < 7.7 mm (z = 33 mm section, XZ bore centre (0.5, 33)). */
const PINKY_PROXIMAL_JOINT_BORE_BOUNDS =
{
    (meter) : [0.002, 0.007, 0.008], (millimeter) : 7, (inch) : 0.2756
} as LengthBoundSpec;
const PINKY_PROXIMAL_COUNTERBORE_RADIUS_MM = 4.1;
const PINKY_PROXIMAL_COUNTERBORE_HALF_LENGTH_MM = 7.7;
const PINKY_PROXIMAL_WEB_BOUNDS =
{
    (meter) : [0.0005, 0.00205, 0.008], (millimeter) : 2.05, (inch) : 0.0807
} as LengthBoundSpec;
const PINKY_PROXIMAL_SKIN_WALL_BOUNDS =
{
    (meter) : [0.0005, 0.002, 0.005], (millimeter) : 2, (inch) : 0.0787
} as LengthBoundSpec;

/* Dominant measured XZ wires.  Curve samples become straight chords; the two
 * lower-left arcs contribute their measured extreme point so the reconstructed
 * envelope reaches the source X extent. */
const PINKY_PROXIMAL_WEB = [
    vector(-4.644803, 25.517566) * millimeter,
    vector(-3.789946, 25.886204) * millimeter,
    vector(-2.341410, 24.997270) * millimeter,
    vector(-1.404588, 24.795702) * millimeter,
    vector(0.830186, 20.457042) * millimeter,
    vector(2.699765, 20.718834) * millimeter,
    vector(3.252920, 23.484597) * millimeter,
    vector(6.028362, 22.474419) * millimeter,
    vector(0.715997, 1.932458) * millimeter,
    vector(1.680934, 0.077509) * millimeter,
    vector(6.812508, -8.197651) * millimeter,
    vector(5.500000, -8.500000) * millimeter,
    vector(0.000000, -8.500000) * millimeter,
    vector(-8.499300, 0.112100) * millimeter,
    vector(-7.285343, 4.378788) * millimeter,
    vector(-6.243227, 6.254733) * millimeter,
    vector(-2.268010, 1.419052) * millimeter,
    vector(-2.335004, 1.050000) * millimeter,
    vector(-0.715997, 1.932458) * millimeter,
    vector(-0.051545, 15.451266) * millimeter,
    vector(-0.480805, 17.433449) * millimeter
];
const PINKY_PROXIMAL_REINFORCEMENT = [
    vector(1.806177, 8.561555) * millimeter,
    vector(1.490716, 7.605279) * millimeter,
    vector(4.867768, 6.030534) * millimeter,
    vector(5.397544, 6.886873) * millimeter,
    vector(6.702889, 5.624392) * millimeter,
    vector(8.500000, 4.786385) * millimeter,
    vector(8.500000, -2.076656) * millimeter,
    vector(7.628205, -4.286372) * millimeter,
    vector(8.487262, -5.776162) * millimeter,
    vector(5.500000, -8.500000) * millimeter,
    vector(0.000000, -8.500000) * millimeter,
    vector(-8.499300, 0.112100) * millimeter,
    vector(-7.285343, 4.378788) * millimeter,
    vector(-4.639798, 10.081458) * millimeter,
    vector(0.000000, 8.750000) * millimeter
];
const PINKY_PROXIMAL_BASE = [
    vector(-5.999694, 3.606061) * millimeter,
    vector(-3.608047, 8.500000) * millimeter,
    vector(7.000000, 8.500000) * millimeter,
    vector(7.000000, -5.500000) * millimeter,
    vector(5.500000, -7.000000) * millimeter,
    vector(0.000000, -7.000000) * millimeter
];
const PINKY_PROXIMAL_TAB = [
    vector(-5.900793, 29.703054) * millimeter,
    vector(-4.875791, 27.528160) * millimeter,
    vector(-1.488207, 26.348021) * millimeter,
    vector(0.076889, 26.011273) * millimeter,
    vector(1.276566, 25.800198) * millimeter,
    vector(8.500000, 23.171083) * millimeter,
    vector(8.500000, 33.000000) * millimeter,
    vector(6.023913, 38.786742) * millimeter,
    vector(3.331006, 35.965705) * millimeter,
    vector(-3.374785, 34.340166) * millimeter,
    vector(-6.304500, 35.353462) * millimeter
];
const PINKY_PROXIMAL_CHEEK = [
    vector(8.500000, 20.032074) * millimeter,
    vector(6.023913, 38.786742) * millimeter,
    vector(3.331006, 35.965705) * millimeter,
    vector(-3.374785, 34.340166) * millimeter,
    vector(-6.488810, 29.400176) * millimeter,
    vector(-5.484109, 27.268208) * millimeter,
    vector(-5.060864, 25.832130) * millimeter,
    vector(-3.612170, 19.851758) * millimeter,
    vector(-2.036903, 15.121022) * millimeter
];
const PINKY_PROXIMAL_EAR = [
    vector(7.000000, 33.000000) * millimeter,
    vector(4.988180, 37.701728) * millimeter,
    vector(2.916712, 35.531700) * millimeter,
    vector(4.000000, 33.000000) * millimeter
];

/* Measured skin Z sections.  The bottom section reproduces the measured bottom
 * edge (a line at x = 9.971, y = +/-8.012 mm at z = 4.125431 mm) as a thin
 * quad; the z = 8, 12.1247, 19.02, 20.75 and 23.765 mm sections are the
 * measured outer envelopes (the z = 19.02 and 23.765 mm stations supply the
 * source X and Y extremes); the top section reproduces the measured top edge
 * (a line at x = 8.5, y = +/-5.9038 mm at z = 26.055728 mm), widened to
 * x = 9.0 mm to keep the ruled loft well conditioned (the z = 25.5 mm section
 * reaches x = 9.8835 mm). */
const PINKY_PROXIMAL_SKIN_OUTER = [
    { "position" : 4.1254308257, "u0" : 9.5, "u1" : 10.5, "v0" : -8.012, "v1" : 8.012, "corner" : 0.2 },
    { "position" : 8.0, "u0" : 6.8007, "u1" : 10.5, "v0" : -9.5198, "v1" : 9.5198, "corner" : 2 },
    { "position" : 12.1247166771, "u0" : -7.971919, "u1" : 10.5, "v0" : -9.581028, "v1" : 9.581028, "corner" : 2 },
    { "position" : 19.02, "u0" : -8.9695923, "u1" : 10.5, "v0" : -9.8149, "v1" : 9.8149, "corner" : 2 },
    { "position" : 20.75, "u0" : -8.919686, "u1" : 10.5, "v0" : -9.904806, "v1" : 9.904806, "corner" : 2.5 },
    { "position" : 23.765, "u0" : -8.6466, "u1" : 10.5, "v0" : -10.0802, "v1" : 10.0802, "corner" : 2.5 },
    { "position" : 26.05572819, "u0" : 8.5, "u1" : 9.0, "v0" : -5.9038, "v1" : 5.9038, "corner" : 0.5 }
];
/* Lower inner end section (open proximal end) and the two measured middle
 * cavity sections.  The upper inner cap closes the cavity at TIP_Z - wall.
 * The cap extents follow the measured z = 24.0557 mm cavity, which is bounded
 * by the back wall near x = -4 mm and the front walls near y = +/-4.65 mm. */
const PINKY_PROXIMAL_SKIN_INNER_START = [
    { "position" : 3.9, "u0" : -6.9695925709, "u1" : 8.5, "v0" : -8.5, "v1" : 8.5, "corner" : 2.5 }
];
const PINKY_PROXIMAL_SKIN_INNER_MIDDLE = [
    { "position" : 12.1247166771, "u0" : -4.065659, "u1" : 8.5, "v0" : -4.522651, "v1" : 4.522651, "corner" : 1.5 },
    { "position" : 20.75, "u0" : -3.731332, "u1" : 8.5, "v0" : -6.925, "v1" : 6.925, "corner" : 1.5 }
];
const PINKY_PROXIMAL_SKIN_TIP_Z = 26.05572819;
const PINKY_PROXIMAL_SKIN_CAP = [-3.9, 8.5, -4.5, 4.5, 1.0];
const PINKY_PROXIMAL_SKIN_MAX_WALL = 5;

function PINKY_chamferedRect(u0 is ValueWithUnits, u1 is ValueWithUnits,
        v0 is ValueWithUnits, v1 is ValueWithUnits, corner is ValueWithUnits) returns array
{
    const c = min(corner, min((u1 - u0) / 2, (v1 - v0) / 2));
    return [
        vector(u0 + c, v0), vector(u1 - c, v0),
        vector(u1, v0 + c), vector(u1, v1 - c),
        vector(u1 - c, v1), vector(u0 + c, v1),
        vector(u0, v1 - c), vector(u0, v0 + c)
    ];
}

function PINKY_sectionPoints(spec is map) returns array
{
    return PINKY_chamferedRect(spec.u0 * millimeter, spec.u1 * millimeter,
            spec.v0 * millimeter, spec.v1 * millimeter, spec.corner * millimeter);
}

/* Flattened circular opening measured at the proximal articulation. */
function PINKY_stadium(cx is ValueWithUnits, cy is ValueWithUnits,
        radius is ValueWithUnits, flat is ValueWithUnits) returns array
{
    const theta = acos(flat / radius);
    const segments = 6;
    var points = [
        vector(cx + flat, cy - radius * sin(theta)),
        vector(cx + flat, cy + radius * sin(theta))
    ];
    for (var i = 1; i <= segments; i += 1)
    {
        const angle = theta + (PI * radian - 2 * theta) * i / segments;
        points = append(points, vector(cx + radius * cos(angle), cy + radius * sin(angle)));
    }
    points = append(points, vector(cx - flat, cy - radius * sin(theta)));
    for (var i = 1; i < segments; i += 1)
    {
        const angle = PI * radian + theta + (PI * radian - 2 * theta) * i / segments;
        points = append(points, vector(cx + radius * cos(angle), cy + radius * sin(angle)));
    }
    return points;
}

function PINKY_sketch(context is Context, profileId is Id, sketchPlane is Plane, points is array) returns Sketch
{
    const profile = newSketchOnPlane(context, profileId, { "sketchPlane" : sketchPlane });
    const count = size(points);
    for (var i = 0; i < count; i += 1)
    {
        const next = (i + 1 == count) ? 0 : i + 1;
        skLineSegment(profile, "segment" ~ i, {
                "start" : points[i], "end" : points[next]
        });
    }
    skSolve(profile);
    return profile;
}

function PINKY_extrude(context is Context, solidId is Id, offset is Vector,
        origin is Vector, sketchNormal is Vector, xDirection is Vector,
        extrudeDirection is Vector, points is array, depth is ValueWithUnits)
{
    const profileId = solidId + "profile";
    PINKY_sketch(context, profileId,
            plane(origin + offset, sketchNormal, xDirection), points);
    opExtrude(context, solidId, {
            "entities" : qSketchRegion(profileId, true),
            "direction" : extrudeDirection,
            "endBound" : BoundingType.BLIND,
            "endDepth" : depth
    });
    opDeleteBodies(context, solidId + "deleteProfile", {
            "entities" : qCreatedBy(profileId, EntityType.BODY)
    });
}

/* XZ sketches use a -Y plane normal so local sketch Y is world +Z. */
function PINKY_extrudeXZ(context is Context, solidId is Id, offset is Vector,
        y0 is ValueWithUnits, y1 is ValueWithUnits, points is array)
{
    PINKY_extrude(context, solidId, offset, vector(0 * millimeter, y0, 0 * millimeter),
            -Y_DIRECTION, X_DIRECTION, Y_DIRECTION, points, y1 - y0);
}

function PINKY_unionBodies(context is Context, unionId is Id, bodyIds is array)
{
    if (size(bodyIds) < 2)
    {
        return;
    }
    var tools = [];
    for (var i = 0; i < size(bodyIds); i += 1)
    {
        tools = append(tools, qCreatedBy(bodyIds[i], EntityType.BODY));
    }
    opBoolean(context, unionId + "boolean", {
            "tools" : qUnion(tools),
            "operationType" : BooleanOperationType.UNION
    });
}

function PINKY_subtractBodies(context is Context, cutId is Id, targetId is Id, toolIds is array)
{
    if (size(toolIds) == 0)
    {
        return;
    }
    var tools = [];
    for (var i = 0; i < size(toolIds); i += 1)
    {
        tools = append(tools, qCreatedBy(toolIds[i], EntityType.BODY));
    }
    opBoolean(context, cutId + "boolean", {
            "tools" : qUnion(tools),
            "targets" : qCreatedBy(targetId, EntityType.BODY),
            "operationType" : BooleanOperationType.SUBTRACTION
    });
}

/* Each adjacent pair is a separate two-section ruled span. */
function PINKY_loft(context is Context, loftId is Id, offset is Vector,
        sections is array, normal is Vector, xDirection is Vector) returns Id
{
    var spanIds = [];
    for (var i = 0; i < size(sections) - 1; i += 1)
    {
        const spanId = loftId + ("span" ~ i);
        const startProfileId = spanId + "startProfile";
        const endProfileId = spanId + "endProfile";
        PINKY_sketch(context, startProfileId,
                plane(sections[i].origin + offset, normal, xDirection), sections[i].points);
        PINKY_sketch(context, endProfileId,
                plane(sections[i + 1].origin + offset, normal, xDirection), sections[i + 1].points);
        const solidId = spanId + "loft";
        opLoft(context, solidId, {
                "profileSubqueries" : [
                    qSketchRegion(startProfileId, true),
                    qSketchRegion(endProfileId, true)
                ],
                "bodyType" : ToolBodyType.SOLID
        });
        opDeleteBodies(context, spanId + "deleteProfiles", {
                "entities" : qUnion([
                    qCreatedBy(startProfileId, EntityType.BODY),
                    qCreatedBy(endProfileId, EntityType.BODY)
                ])
        });
        spanIds = append(spanIds, solidId);
    }
    PINKY_unionBodies(context, loftId + "spanUnion", spanIds);
    return spanIds[0];
}

function PINKY_loftSpecs(context is Context, loftId is Id, offset is Vector,
        specs is array) returns Id
{
    var sections = [];
    for (var i = 0; i < size(specs); i += 1)
    {
        sections = append(sections, {
                "origin" : vector(0, 0, specs[i].position) * millimeter,
                "points" : PINKY_sectionPoints(specs[i])
        });
    }
    return PINKY_loft(context, loftId, offset, sections, Z_DIRECTION, X_DIRECTION);
}

function PINKY_proximalSkinInnerSpecs(wallMM is number) returns array
{
    if (wallMM <= 0 || wallMM > PINKY_PROXIMAL_SKIN_MAX_WALL)
    {
        throw regenError("Proximal-skin wall thickness must be in (0, 5] mm.", ["wallThickness"]);
    }
    var sections = [];
    for (var i = 0; i < size(PINKY_PROXIMAL_SKIN_INNER_START); i += 1)
    {
        sections = append(sections, PINKY_PROXIMAL_SKIN_INNER_START[i]);
    }
    for (var i = 0; i < size(PINKY_PROXIMAL_SKIN_INNER_MIDDLE); i += 1)
    {
        sections = append(sections, PINKY_PROXIMAL_SKIN_INNER_MIDDLE[i]);
    }
    sections = append(sections, {
            "position" : PINKY_PROXIMAL_SKIN_TIP_Z - wallMM,
            "u0" : PINKY_PROXIMAL_SKIN_CAP[0],
            "u1" : PINKY_PROXIMAL_SKIN_CAP[1],
            "v0" : PINKY_PROXIMAL_SKIN_CAP[2],
            "v1" : PINKY_PROXIMAL_SKIN_CAP[3],
            "corner" : PINKY_PROXIMAL_SKIN_CAP[4]
    });
    return sections;
}

annotation { "Feature Type Name" : "ORCA Pinky Proximal Body",
             "Feature Type Description" : "Measured R-P-PP v22 structural web, reinforcement, base, back wall, clevis lug, cheeks, stepped articulation bore, walls and bosses. Organic blends are polygonal simplifications." }
export const orcaPinkyProximalBody = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Distal joint bore" }
        isLength(definition.jointBoreDiameter, PINKY_PROXIMAL_JOINT_BORE_BOUNDS);
        annotation { "Name" : "Central web thickness" }
        isLength(definition.webThickness, PINKY_PROXIMAL_WEB_BOUNDS);
        annotation { "Name" : "Offset X" }
        isLength(definition.offsetX, PINKY_OFFSET_X_BOUNDS);
        annotation { "Name" : "Offset Y" }
        isLength(definition.offsetY, PINKY_OFFSET_Y_BOUNDS);
        annotation { "Name" : "Offset Z" }
        isLength(definition.offsetZ, PINKY_OFFSET_Z_BOUNDS);
    }
    {
        if (definition.webThickness <= 0 * millimeter || definition.jointBoreDiameter <= 0 * millimeter)
        {
            throw regenError("Web thickness and joint bore must be positive.", ["webThickness", "jointBoreDiameter"]);
        }
        const offset = vector(definition.offsetX, definition.offsetY, definition.offsetZ);
        const webId = id + "web";
        const reinforcementId = id + "reinforcement";
        const baseId = id + "base";
        const backWallId = id + "backWall";
        const tabPositiveId = id + "distalTabPositive";
        const tabNegativeId = id + "distalTabNegative";
        const cheekPositiveId = id + "cheekPositive";
        const cheekNegativeId = id + "cheekNegative";
        const earPositiveId = id + "earPositive";
        const earNegativeId = id + "earNegative";
        PINKY_extrudeXZ(context, webId, offset, 0.75 * millimeter,
                0.75 * millimeter + definition.webThickness, PINKY_PROXIMAL_WEB);
        PINKY_extrudeXZ(context, reinforcementId, offset, -2.5 * millimeter,
                -1.5 * millimeter, PINKY_PROXIMAL_REINFORCEMENT);
        PINKY_extrudeXZ(context, baseId, offset, -4.35 * millimeter,
                4.35 * millimeter, PINKY_PROXIMAL_BASE);
        fCuboid(context, backWallId, {
                "corner1" : offset + vector(7, -8, -5.5) * millimeter,
                "corner2" : offset + vector(8.5, 8, 33) * millimeter
        });
        /* The distal clevis has two outer lugs at |Y| >= 4.65 mm; the tab
         * profile is the measured y = 4.65 mm inner face of each lug.  The
         * clevis gap (|Y| < 4.65 mm) stays empty. */
        PINKY_extrudeXZ(context, tabPositiveId, offset, 4.65 * millimeter,
                9.5 * millimeter, PINKY_PROXIMAL_TAB);
        PINKY_extrudeXZ(context, tabNegativeId, offset, -9.5 * millimeter,
                -4.65 * millimeter, PINKY_PROXIMAL_TAB);
        PINKY_extrudeXZ(context, cheekPositiveId, offset, 4.65 * millimeter,
                8 * millimeter, PINKY_PROXIMAL_CHEEK);
        PINKY_extrudeXZ(context, cheekNegativeId, offset, -8 * millimeter,
                -4.65 * millimeter, PINKY_PROXIMAL_CHEEK);
        PINKY_extrudeXZ(context, earPositiveId, offset, 7.7 * millimeter,
                9.5 * millimeter, PINKY_PROXIMAL_EAR);
        PINKY_extrudeXZ(context, earNegativeId, offset, -9.5 * millimeter,
                -7.7 * millimeter, PINKY_PROXIMAL_EAR);
        PINKY_unionBodies(context, id + "initialUnion",
                [webId, reinforcementId, baseId, backWallId, tabPositiveId, tabNegativeId,
                 cheekPositiveId, cheekNegativeId, earPositiveId, earNegativeId]);

        /* The measured proximal interface is a stadium pocket in each base
         * face (R2.9 / flat 2.634) that stops at the base faces y = +/-4.35 mm,
         * leaving the central post.  The bosses are the post continuations and
         * overlap it, so the body stays one connected solid. */
        const baseBorePositiveId = id + "baseBorePositiveTool";
        PINKY_extrudeXZ(context, baseBorePositiveId, offset, 4.35 * millimeter,
                9.6 * millimeter, PINKY_stadium(0 * millimeter, 0 * millimeter,
                        2.9 * millimeter, 2.634 * millimeter));
        const baseBoreNegativeId = id + "baseBoreNegativeTool";
        PINKY_extrudeXZ(context, baseBoreNegativeId, offset, -9.6 * millimeter,
                -4.35 * millimeter, PINKY_stadium(0 * millimeter, 0 * millimeter,
                        2.9 * millimeter, 2.634 * millimeter));
        const jointBoreId = id + "jointBoreTool";
        fCylinder(context, jointBoreId, {
                "bottomCenter" : offset + vector(0.5, -9.6, 33) * millimeter,
                "topCenter" : offset + vector(0.5, 9.6, 33) * millimeter,
                "radius" : definition.jointBoreDiameter / 2
        });
        const counterboreId = id + "counterboreTool";
        fCylinder(context, counterboreId, {
                "bottomCenter" : offset + vector(0.5, -PINKY_PROXIMAL_COUNTERBORE_HALF_LENGTH_MM, 33) * millimeter,
                "topCenter" : offset + vector(0.5, PINKY_PROXIMAL_COUNTERBORE_HALF_LENGTH_MM, 33) * millimeter,
                "radius" : PINKY_PROXIMAL_COUNTERBORE_RADIUS_MM * millimeter
        });
        PINKY_subtractBodies(context, id + "articulationCuts", webId,
                [baseBorePositiveId, baseBoreNegativeId, jointBoreId, counterboreId]);

        /* The measured boss footprint is flattened to X half-extent 1.634 mm
         * (R1.9 in Z), matching the y = +/-7.5 mm boss faces. */
        const bossPositiveId = id + "bossPositive";
        const bossNegativeId = id + "bossNegative";
        PINKY_extrudeXZ(context, bossPositiveId, offset, 4.35 * millimeter,
                7.5 * millimeter, PINKY_stadium(0 * millimeter, 0 * millimeter,
                        1.9 * millimeter, 1.634 * millimeter));
        PINKY_extrudeXZ(context, bossNegativeId, offset, -7.5 * millimeter,
                -4.35 * millimeter, PINKY_stadium(0 * millimeter, 0 * millimeter,
                        1.9 * millimeter, 1.634 * millimeter));
        PINKY_unionBodies(context, id + "bossUnion",
                [webId, bossPositiveId, bossNegativeId]);
    });

annotation { "Feature Type Name" : "ORCA Pinky Proximal Skin",
             "Feature Type Description" : "Open-ended P-PP-Skin v2 shell lofted through measured Z sections, with measured interior cavity and parameterized top wall. The source is a hood-like shell; the model is a hollow ruled loft closed at the tip." }
export const orcaPinkyProximalSkin = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "End wall thickness" }
        isLength(definition.wallThickness, PINKY_PROXIMAL_SKIN_WALL_BOUNDS);
        annotation { "Name" : "Offset X" }
        isLength(definition.offsetX, PINKY_OFFSET_X_BOUNDS);
        annotation { "Name" : "Offset Y" }
        isLength(definition.offsetY, PINKY_OFFSET_Y_BOUNDS);
        annotation { "Name" : "Offset Z" }
        isLength(definition.offsetZ, PINKY_OFFSET_Z_BOUNDS);
    }
    {
        if (definition.wallThickness <= 0 * millimeter ||
                definition.wallThickness > PINKY_PROXIMAL_SKIN_MAX_WALL * millimeter)
        {
            throw regenError("Wall thickness must be greater than zero and at most 5 mm to preserve ordered loft sections.", ["wallThickness"]);
        }
        const offset = vector(definition.offsetX, definition.offsetY, definition.offsetZ);
        const outerId = PINKY_loftSpecs(context, id + "outer", offset, PINKY_PROXIMAL_SKIN_OUTER);
        const innerId = PINKY_loftSpecs(context, id + "inner", offset,
                PINKY_proximalSkinInnerSpecs(definition.wallThickness / millimeter));
        PINKY_subtractBodies(context, id + "hollow", outerId, [innerId]);
    });
/*
 * ORCA thumb module, reconstructed from the exact XCAF definitions in
 * examples/orca/measurements/thumb/measurements.json.
 *
 * Owned definitions:
 *   R-T-AP-NoSensor v12 -> orcaThumbMetacarpalBody
 *   T-TP-Exp v52        -> orcaThumbTrapezialBody
 *   R-T-DP-NoSensor v19 -> orcaThumbDistalBody
 *   T-DP-Skin v24       -> orcaThumbDistalSkin
 *
 * The thumb proximal assembly P-PP-Assembly v16 reuses orcaPinkyProximalBody and
 * orcaPinkyProximalSkin; they are never redefined here (see reuse-map.json).
 *
 * Organic B-spline boundaries are deliberately simplified to measured section
 * polygons and pairwise ruled lofts; this module does not claim exact spline
 * equivalence.  Every section table below is a measured cross-section sampled
 * from the source solid and resampled to a fixed vertex count.
 */

const THUMB_OFFSET_BOUNDS =
{
    (meter) : [-0.2, 0, 0.2], (millimeter) : 0, (inch) : 0
} as LengthBoundSpec;

const THUMB_BOSS_DIAMETER_BOUNDS =
{
    (meter) : [0.001, 0.0038, 0.008], (millimeter) : 3.8, (inch) : 0.1496
} as LengthBoundSpec;
const THUMB_WALL_THICKNESS_BOUNDS =
{
    (meter) : [0.0015, 0.002, 0.005], (millimeter) : 2, (inch) : 0.0787
} as LengthBoundSpec;
const THUMB_PIN_BORE_BOUNDS =
{
    (meter) : [0.0005, 0.003, 0.006], (millimeter) : 3, (inch) : 0.1181
} as LengthBoundSpec;
const THUMB_BEARING_BORE_BOUNDS =
{
    (meter) : [0.0042, 0.0044, 0.008], (millimeter) : 4.4, (inch) : 0.1732
} as LengthBoundSpec;

const THUMB_WALL_SCALE_REFERENCE = 2.0;
/* Runtime minima proven by the connected-solid-count boundary tests.  Below
 * 1.5 mm the centroid-scaled cavity breaks through the outer loft and splits
 * the hollow parts; below 4.2 mm the distal bearing bore tangentially touches
 * the base and leaves a sub-micrometre sliver solid. */
const THUMB_WALL_THICKNESS_MIN_MM = 1.5;
const THUMB_BEARING_BORE_MIN_MM = 4.2;
/* Minimum loft station spacing; near-coincident planes create sliver spans
 * that Onshape rejects with LOFT_INVALID. */
const THUMB_MIN_SECTION_SPACING_MM = 0.5;

const THUMB_METACARPAL_SECTIONS = [
    {
        "position" : -2.135000,
        "points" : [
            vector(-9.500000, -0.976427), vector(-9.500000, -3.821380), vector(-9.500000, -6.666333),
            vector(-7.558435, -8.227501), vector(-4.713482, -8.227501), vector(-1.868528, -8.227501),
            vector(0.976425, -8.227501), vector(3.821378, -8.227501), vector(6.666331, -8.227501),
            vector(9.259198, -7.513750), vector(9.500000, -4.713483), vector(9.500000, -1.868530),
            vector(9.500000, 0.976423), vector(9.500000, 3.821377), vector(9.500000, 6.666330),
            vector(7.558438, 8.227501), vector(4.713485, 8.227501), vector(1.868531, 8.227501),
            vector(-0.976422, 8.227501), vector(-3.821375, 8.227501), vector(-6.666328, 8.227501),
            vector(-9.259200, 7.513748), vector(-9.500000, 4.713480), vector(-9.500000, 1.868527)
        ]
    },
    {
        "position" : -2.000000,
        "points" : [
            vector(-9.500000, -1.006009), vector(-9.500000, -3.857106), vector(-9.500000, -6.708204),
            vector(-7.547284, -8.261356), vector(-4.696187, -8.261356), vector(-1.845089, -8.261356),
            vector(1.006009, -8.261356), vector(3.857106, -8.261356), vector(6.708204, -8.261356),
            vector(9.284659, -7.509066), vector(9.500000, -4.696187), vector(9.500000, -1.845089),
            vector(9.500000, 1.006009), vector(9.500000, 3.857106), vector(9.500000, 6.708204),
            vector(7.547284, 8.261356), vector(4.696187, 8.261356), vector(1.845089, 8.261356),
            vector(-1.006009, 8.261356), vector(-3.857106, 8.261356), vector(-6.708204, 8.261356),
            vector(-9.284659, 7.509066), vector(-9.500000, 4.696187), vector(-9.500000, 1.845089)
        ]
    },
    {
        "position" : 0.000000,
        "points" : [
            vector(-9.500000, -1.214917), vector(-9.500000, -4.107459), vector(-9.500000, -7.000000),
            vector(-7.462707, -8.500000), vector(-4.570166, -8.500000), vector(-1.677624, -8.500000),
            vector(1.214917, -8.500000), vector(4.107459, -8.500000), vector(7.000000, -8.500000),
            vector(9.428303, -7.455292), vector(9.500000, -4.570166), vector(9.500000, -1.677624),
            vector(9.500000, 1.214917), vector(9.500000, 4.107459), vector(9.500000, 7.000000),
            vector(7.462707, 8.500000), vector(4.570166, 8.500000), vector(1.677624, 8.500000),
            vector(-1.214917, 8.500000), vector(-4.107459, 8.500000), vector(-7.000000, 8.500000),
            vector(-9.428303, 7.455292), vector(-9.500000, 4.570166), vector(-9.500000, 1.677624)
        ]
    },
    {
        "position" : 3.000000,
        "points" : [
            vector(-9.500000, -0.729640), vector(-9.500000, -3.527097), vector(-9.500000, -6.324555),
            vector(-7.662733, -7.952987), vector(-4.865276, -7.952987), vector(-2.067818, -7.952987),
            vector(0.729640, -7.952987), vector(3.527097, -7.952987), vector(6.324555, -7.952987),
            vector(9.009313, -7.531689), vector(9.500000, -4.865276), vector(9.500000, -2.067818),
            vector(9.500000, 0.729640), vector(9.500000, 3.527097), vector(9.500000, 6.324555),
            vector(7.662733, 7.952987), vector(4.865276, 7.952987), vector(2.067818, 7.952987),
            vector(-0.729640, 7.952987), vector(-3.527097, 7.952987), vector(-6.324555, 7.952987),
            vector(-9.009313, 7.531689), vector(-9.500000, 4.865276), vector(-9.500000, 2.067818)
        ]
    },
    {
        "position" : 5.000000,
        "points" : [
            vector(-9.500000, -2.490005), vector(-9.500000, -5.100956), vector(-7.953797, -6.873864),
            vector(-5.342847, -6.873864), vector(-2.731896, -6.873864), vector(-0.120945, -6.873864),
            vector(2.490005, -6.873864), vector(5.100956, -6.873864), vector(7.711907, -6.873864),
            vector(9.484453, -5.342215), vector(9.500000, -2.731896), vector(9.500000, -0.120945),
            vector(9.500000, 2.490005), vector(9.500000, 5.100956), vector(7.953797, 6.873864),
            vector(5.342847, 6.873864), vector(2.731896, 6.873864), vector(0.120945, 6.873864),
            vector(-2.490005, 6.873864), vector(-5.100956, 6.873864), vector(-7.711907, 6.873864),
            vector(-9.484453, 5.342215), vector(-9.500000, 2.731896), vector(-9.500000, 0.120945)
        ]
    },
    {
        "position" : 6.770000,
        "points" : [
            vector(-9.500000, -1.997537), vector(-9.500000, -4.473866), vector(-7.907778, -6.012120),
            vector(-5.431449, -6.012120), vector(-2.955120, -6.012120), vector(-0.478792, -6.012120),
            vector(1.997537, -6.012120), vector(4.473866, -6.012120), vector(6.950195, -6.012120),
            vector(9.213966, -5.371892), vector(9.500000, -2.955120), vector(9.500000, -0.478792),
            vector(9.500000, 1.997537), vector(9.500000, 4.473866), vector(7.907778, 6.012120),
            vector(5.431449, 6.012120), vector(2.955120, 6.012120), vector(0.478792, 6.012120),
            vector(-1.997537, 6.012120), vector(-4.473866, 6.012120), vector(-6.950195, 6.012120),
            vector(-9.213966, 5.371892), vector(-9.500000, 2.955120), vector(-9.500000, 0.478792)
        ]
    },
    {
        "position" : 8.000000,
        "points" : [
            vector(-9.500000, -1.899191), vector(-9.500000, -4.350083), vector(-7.904375, -5.850108),
            vector(-5.453484, -5.850108), vector(-3.002592, -5.850108), vector(-0.551700, -5.850108),
            vector(1.899191, -5.850108), vector(4.350083, -5.850108), vector(6.800975, -5.850108),
            vector(9.110515, -5.355753), vector(9.500000, -3.002592), vector(9.500000, -0.551700),
            vector(9.500000, 1.899191), vector(9.500000, 4.350083), vector(7.904375, 5.850108),
            vector(5.453484, 5.850108), vector(3.002592, 5.850108), vector(0.551700, 5.850108),
            vector(-1.899191, 5.850108), vector(-4.350083, 5.850108), vector(-6.800975, 5.850108),
            vector(-9.110515, 5.355753), vector(-9.500000, 3.002592), vector(-9.500000, 0.551700)
        ]
    },
    {
        "position" : 10.000000,
        "points" : [
            vector(-9.500000, -1.899125), vector(-9.500000, -4.350000), vector(-7.904374, -5.850000),
            vector(-5.453499, -5.850000), vector(-3.002624, -5.850000), vector(-0.551749, -5.850000),
            vector(1.899125, -5.850000), vector(4.350000, -5.850000), vector(6.800875, -5.850000),
            vector(9.110440, -5.355737), vector(9.500000, -3.002624), vector(9.500000, -0.551749),
            vector(9.500000, 1.899125), vector(9.500000, 4.350000), vector(7.904374, 5.850000),
            vector(5.453499, 5.850000), vector(3.002624, 5.850000), vector(0.551749, 5.850000),
            vector(-1.899125, 5.850000), vector(-4.350000, 5.850000), vector(-6.800875, 5.850000),
            vector(-9.110440, 5.355737), vector(-9.500000, 3.002624), vector(-9.500000, 0.551749)
        ]
    },
    {
        "position" : 12.000000,
        "points" : [
            vector(-9.500000, -1.899125), vector(-9.500000, -4.350000), vector(-7.904374, -5.850000),
            vector(-5.453499, -5.850000), vector(-3.002624, -5.850000), vector(-0.551749, -5.850000),
            vector(1.899125, -5.850000), vector(4.350000, -5.850000), vector(6.800875, -5.850000),
            vector(9.110440, -5.355737), vector(9.500000, -3.002624), vector(9.500000, -0.551749),
            vector(9.500000, 1.899125), vector(9.500000, 4.350000), vector(7.904374, 5.850000),
            vector(5.453499, 5.850000), vector(3.002624, 5.850000), vector(0.551749, 5.850000),
            vector(-1.899125, 5.850000), vector(-4.350000, 5.850000), vector(-6.800875, 5.850000),
            vector(-9.110440, 5.355737), vector(-9.500000, 3.002624), vector(-9.500000, 0.551749)
        ]
    },
    {
        "position" : 15.680000,
        "points" : [
            vector(-9.368346, -1.482138), vector(-9.582081, -3.865371), vector(-8.159208, -5.517832),
            vector(-5.773791, -5.707320), vector(-3.387868, -5.890403), vector(-1.001390, -6.066104),
            vector(1.385613, -6.234518), vector(3.773148, -6.395215), vector(6.161305, -6.523846),
            vector(8.292781, -5.518134), vector(8.926501, -3.282894), vector(9.147611, -0.900193),
            vector(9.368722, 1.482508), vector(9.582509, 3.865713), vector(8.159269, 5.519009),
            vector(5.773759, 5.707323), vector(3.387836, 5.890405), vector(1.001358, 6.066106),
            vector(-1.385645, 6.234520), vector(-3.773180, 6.395217), vector(-6.161372, 6.523782),
            vector(-8.293165, 5.518493), vector(-8.926655, 3.283312), vector(-9.147501, 0.900587)
        ]
    },
    {
        "position" : 18.000000,
        "points" : [
            vector(-9.266387, -0.757957), vector(-9.986862, -3.144573), vector(-8.423194, -4.820765),
            vector(-6.051196, -5.607584), vector(-3.679198, -6.394404), vector(-1.307200, -7.181224),
            vector(1.064797, -7.968044), vector(3.436795, -8.754864), vector(5.732844, -8.549966),
            vector(6.857819, -6.341421), vector(7.667111, -3.976996), vector(8.470124, -1.610432),
            vector(9.266523, 0.758365), vector(9.987528, 3.144817), vector(8.423402, 4.820663),
            vector(6.051455, 5.607634), vector(3.679508, 6.394606), vector(1.307561, 7.181578),
            vector(-1.064387, 7.968550), vector(-3.436334, 8.755522), vector(-5.732563, 8.550288),
            vector(-6.857675, 6.341826), vector(-7.666972, 3.977404), vector(-8.469985, 1.610840)
        ]
    },
    {
        "position" : 20.000000,
        "points" : [
            vector(-9.322841, -0.761956), vector(-10.077239, -3.168490), vector(-8.370227, -4.775194),
            vector(-5.988850, -5.641944), vector(-3.607474, -6.508694), vector(-1.226097, -7.375444),
            vector(1.155279, -8.242195), vector(3.536656, -9.108945), vector(5.810209, -8.742257),
            vector(6.722590, -6.382173), vector(7.589341, -4.000797), vector(8.456091, -1.619420),
            vector(9.322841, 0.761956), vector(10.077239, 3.168490), vector(8.370227, 4.775193),
            vector(5.988850, 5.641944), vector(3.607474, 6.508694), vector(1.226097, 7.375444),
            vector(-1.155279, 8.242195), vector(-3.536656, 9.108945), vector(-5.810209, 8.742257),
            vector(-6.722590, 6.382173), vector(-7.589341, 4.000797), vector(-8.456091, 1.619420)
        ]
    },
    {
        "position" : 22.000000,
        "points" : [
            vector(-9.322841, -0.761956), vector(-10.077239, -3.168490), vector(-8.370227, -4.775194),
            vector(-5.988850, -5.641944), vector(-3.607474, -6.508694), vector(-1.226097, -7.375444),
            vector(1.155279, -8.242195), vector(3.536656, -9.108945), vector(5.810209, -8.742257),
            vector(6.722590, -6.382173), vector(7.589341, -4.000797), vector(8.456091, -1.619420),
            vector(9.322841, 0.761956), vector(10.077239, 3.168490), vector(8.370227, 4.775193),
            vector(5.988850, 5.641944), vector(3.607474, 6.508694), vector(1.226097, 7.375444),
            vector(-1.155280, 8.242195), vector(-3.536656, 9.108945), vector(-5.810209, 8.742257),
            vector(-6.722590, 6.382173), vector(-7.589341, 4.000797), vector(-8.456091, 1.619420)
        ]
    },
    {
        "position" : 24.590000,
        "points" : [
            vector(-9.322841, -0.761956), vector(-10.077239, -3.168490), vector(-8.370227, -4.775193),
            vector(-5.988850, -5.641944), vector(-3.607474, -6.508694), vector(-1.226097, -7.375444),
            vector(1.155279, -8.242195), vector(3.536656, -9.108945), vector(5.810209, -8.742257),
            vector(6.722590, -6.382173), vector(7.589341, -4.000797), vector(8.456091, -1.619420),
            vector(9.322841, 0.761956), vector(10.077239, 3.168490), vector(8.370227, 4.775193),
            vector(5.988850, 5.641944), vector(3.607474, 6.508694), vector(1.226097, 7.375444),
            vector(-1.155279, 8.242195), vector(-3.536656, 9.108945), vector(-5.810209, 8.742257),
            vector(-6.722590, 6.382173), vector(-7.589341, 4.000797), vector(-8.456091, 1.619420)
        ]
    },
    {
        "position" : 26.000000,
        "points" : [
            vector(-9.322841, -0.761956), vector(-10.077239, -3.168490), vector(-8.370227, -4.775193),
            vector(-5.988850, -5.641944), vector(-3.607474, -6.508694), vector(-1.226097, -7.375444),
            vector(1.155279, -8.242195), vector(3.536656, -9.108945), vector(5.810209, -8.742257),
            vector(6.722590, -6.382173), vector(7.589341, -4.000797), vector(8.456091, -1.619420),
            vector(9.322841, 0.761956), vector(10.077239, 3.168490), vector(8.370227, 4.775193),
            vector(5.988850, 5.641944), vector(3.607474, 6.508694), vector(1.226097, 7.375444),
            vector(-1.155279, 8.242195), vector(-3.536656, 9.108945), vector(-5.810209, 8.742257),
            vector(-6.722590, 6.382173), vector(-7.589341, 4.000797), vector(-8.456091, 1.619420)
        ]
    },
    {
        "position" : 28.000000,
        "points" : [
            vector(-9.322594, -0.761279), vector(-10.077239, -3.168490), vector(-8.380107, -4.802810),
            vector(-6.032877, -5.760088), vector(-3.685648, -6.717366), vector(-1.301221, -7.576980),
            vector(1.112187, -8.352434), vector(3.525595, -9.127887), vector(5.808190, -8.745244),
            vector(6.721604, -6.384884), vector(7.588601, -4.002830), vector(8.455597, -1.620776),
            vector(9.322594, 0.761279), vector(10.077239, 3.168490), vector(8.380107, 4.802810),
            vector(6.032877, 5.760088), vector(3.685648, 6.717366), vector(1.301221, 7.576980),
            vector(-1.112187, 8.352434), vector(-3.525595, 9.127887), vector(-5.808190, 8.745244),
            vector(-6.721604, 6.384884), vector(-7.588601, 4.002830), vector(-8.455597, 1.620776)
        ]
    },
    {
        "position" : 30.000000,
        "points" : [
            vector(-9.229258, -0.504916), vector(-10.077241, -3.037696), vector(-8.717287, -5.262141),
            vector(-6.989825, -7.307173), vector(-5.210234, -9.277496), vector(-2.694686, -10.193082),
            vector(-0.100063, -10.221617), vector(2.537771, -9.765423), vector(5.165428, -9.269605),
            vector(6.482416, -7.041698), vector(7.398030, -4.526160), vector(8.313644, -2.010622),
            vector(9.229258, 0.504916), vector(10.077241, 3.037696), vector(8.717287, 5.262141),
            vector(6.989825, 7.307173), vector(5.210234, 9.277496), vector(2.694686, 10.193082),
            vector(0.100063, 10.221617), vector(-2.537771, 9.765423), vector(-5.165428, 9.269605),
            vector(-6.482416, 7.041698), vector(-7.398030, 4.526160), vector(-8.313644, 2.010622)
        ]
    },
    {
        "position" : 31.500000,
        "points" : [
            vector(-3.391779, -0.071569), vector(-4.089861, -1.989365), vector(-4.787943, -3.907161),
            vector(-5.485417, -5.825178), vector(-5.048502, -7.818759), vector(-4.355734, -9.588509),
            vector(-2.446952, -10.228309), vector(-0.830807, -8.981981), vector(0.599650, -7.599688),
            vector(1.297808, -5.681920), vector(1.995743, -3.764070), vector(2.693678, -1.846220),
            vector(3.391613, 0.071629), vector(4.089547, 1.989479), vector(4.787482, 3.907328),
            vector(5.485417, 5.825178), vector(5.048502, 7.818759), vector(4.355734, 9.588509),
            vector(2.446952, 10.228309), vector(0.830807, 8.981981), vector(-0.599378, 7.599589),
            vector(-1.297533, 5.681819), vector(-1.995615, 3.764023), vector(-2.693697, 1.846227)
        ]
    },
    {
        "position" : 32.500000,
        "points" : [
            vector(-3.139799, -1.464697), vector(-3.698405, -2.999453), vector(-4.257010, -4.534209),
            vector(-4.815615, -6.068966), vector(-3.283974, -6.636036), vector(-1.749217, -7.194641),
            vector(-0.211835, -7.743841), vector(0.346771, -6.209085), vector(0.905377, -4.674329),
            vector(1.463982, -3.139573), vector(2.022588, -1.604816), vector(2.581193, -0.070060),
            vector(3.139799, 1.464697), vector(3.698405, 2.999453), vector(4.257010, 4.534209),
            vector(4.815615, 6.068966), vector(3.283974, 6.636036), vector(1.749217, 7.194642),
            vector(0.211835, 7.743841), vector(-0.346771, 6.209085), vector(-0.905377, 4.674329),
            vector(-1.463982, 3.139573), vector(-2.022588, 1.604816), vector(-2.581193, 0.070060)
        ]
    },
    {
        "position" : 33.400000,
        "points" : [
            vector(-0.962790, -0.216547), vector(-1.429115, -1.497765), vector(-1.895440, -2.778983),
            vector(-2.361765, -4.060201), vector(-2.828090, -5.341419), vector(-3.294415, -6.622637),
            vector(-2.013197, -7.088963), vector(-1.368836, -6.189543), vector(-0.902511, -4.908325),
            vector(-0.436186, -3.627107), vector(0.030139, -2.345889), vector(0.496464, -1.064671),
            vector(0.962790, 0.216547), vector(1.429115, 1.497765), vector(1.895440, 2.778983),
            vector(2.361765, 4.060201), vector(2.828090, 5.341419), vector(3.294415, 6.622637),
            vector(2.013197, 7.088963), vector(1.368836, 6.189543), vector(0.902511, 4.908325),
            vector(0.436186, 3.627107), vector(-0.030139, 2.345889), vector(-0.496464, 1.064671)
        ]
    },
    {
        "position" : 33.500000,
        "points" : [
            vector(-0.962790, -0.216547), vector(-1.429115, -1.497765), vector(-1.895440, -2.778983),
            vector(-2.361765, -4.060201), vector(-2.828090, -5.341419), vector(-3.294415, -6.622637),
            vector(-2.013197, -7.088963), vector(-1.368836, -6.189543), vector(-0.902511, -4.908325),
            vector(-0.436186, -3.627107), vector(0.030139, -2.345889), vector(0.496464, -1.064671),
            vector(0.962790, 0.216547), vector(1.429115, 1.497765), vector(1.895440, 2.778983),
            vector(2.361765, 4.060201), vector(2.828090, 5.341419), vector(3.294415, 6.622637),
            vector(2.013197, 7.088963), vector(1.368836, 6.189543), vector(0.902511, 4.908325),
            vector(0.436186, 3.627107), vector(-0.030139, 2.345889), vector(-0.496464, 1.064671)
        ]
    },
];

const THUMB_METACARPAL_V_CAVITY = [
    {
        "position" : -2.000000,
        "points" : [
            vector(-4.650000, -8.000000), vector(-3.650000, -9.000000), vector(3.650000, -9.000000),
            vector(4.650000, -8.000000), vector(4.650000, 8.000000), vector(3.650000, 9.000000),
            vector(-3.650000, 9.000000), vector(-4.650000, 8.000000)
        ]
    },
    {
        "position" : 0.000000,
        "points" : [
            vector(-4.650000, -8.500000), vector(-3.650000, -9.500000), vector(3.650000, -9.500000),
            vector(4.650000, -8.500000), vector(4.650000, 8.500000), vector(3.650000, 9.500000),
            vector(-3.650000, 9.500000), vector(-4.650000, 8.500000)
        ]
    },
    {
        "position" : 3.000000,
        "points" : [
            vector(-1.800000, -8.500000), vector(-0.800000, -9.500000), vector(0.800000, -9.500000),
            vector(1.800000, -8.500000), vector(1.800000, 8.500000), vector(0.800000, 9.500000),
            vector(-0.800000, 9.500000), vector(-1.800000, 8.500000)
        ]
    },
    {
        "position" : 5.000000,
        "points" : [
            vector(-4.500000, -5.900000), vector(-3.500000, -6.900000), vector(3.500000, -6.900000),
            vector(4.500000, -5.900000), vector(4.500000, 5.900000), vector(3.500000, 6.900000),
            vector(-3.500000, 6.900000), vector(-4.500000, 5.900000)
        ]
    },
    {
        "position" : 6.770000,
        "points" : [
            vector(-4.530000, -5.010000), vector(-3.530000, -6.010000), vector(3.530000, -6.010000),
            vector(4.530000, -5.010000), vector(4.530000, 5.010000), vector(3.530000, 6.010000),
            vector(-3.530000, 6.010000), vector(-4.530000, 5.010000)
        ]
    },
];

const THUMB_METACARPAL_H_CAVITY = [
    {
        "position" : -2.000000,
        "points" : [
            vector(-9.500000, -2.280000), vector(-8.500000, -3.280000), vector(8.500000, -3.280000),
            vector(9.500000, -2.280000), vector(9.500000, 2.280000), vector(8.500000, 3.280000),
            vector(-8.500000, 3.280000), vector(-9.500000, 2.280000)
        ]
    },
    {
        "position" : 0.000000,
        "points" : [
            vector(-9.500000, -3.650000), vector(-8.500000, -4.650000), vector(8.500000, -4.650000),
            vector(9.500000, -3.650000), vector(9.500000, 3.650000), vector(8.500000, 4.650000),
            vector(-8.500000, 4.650000), vector(-9.500000, 3.650000)
        ]
    },
    {
        "position" : 3.000000,
        "points" : [
            vector(-8.000000, -3.650000), vector(-7.000000, -4.650000), vector(7.000000, -4.650000),
            vector(8.000000, -3.650000), vector(8.000000, 3.650000), vector(7.000000, 4.650000),
            vector(-7.000000, 4.650000), vector(-8.000000, 3.650000)
        ]
    },
];

const THUMB_TRAPEZIAL_SECTIONS = [
    {
        "position" : -12.000000,
        "points" : [
            vector(-1.662500, -1.815500), vector(-1.662500, -5.043667), vector(-1.662500, -8.271833),
            vector(-1.662500, -11.500000), vector(1.016332, -12.457633), vector(4.164584, -11.785279),
            vector(7.036816, -10.331115), vector(8.957709, -7.866679), vector(9.000000, -4.640833),
            vector(9.000000, -1.412666), vector(9.000000, 1.815500), vector(9.000000, 5.043667),
            vector(8.862996, 8.257877), vector(6.699150, 10.550791), vector(3.782254, 11.912162),
            vector(0.614324, 12.483431), vector(-1.662500, 11.097166), vector(-1.662500, 7.868999),
            vector(-1.662500, 4.640833), vector(-1.662500, 1.412666)
        ]
    },
    {
        "position" : -10.000000,
        "points" : [
            vector(-0.773319, -2.076398), vector(-0.773319, -5.217599), vector(-0.773319, -8.358799),
            vector(-0.773319, -11.500000), vector(1.793936, -12.369663), vector(4.813597, -11.534886),
            vector(7.530789, -9.975425), vector(9.000000, -7.347204), vector(9.000000, -4.206003),
            vector(9.000000, -1.064803), vector(9.000000, 2.076398), vector(9.000000, 5.217599),
            vector(8.836883, 8.340829), vector(6.699408, 10.551186), vector(3.865140, 11.885801),
            vector(0.788000, 12.473681), vector(-0.773319, 10.488405), vector(-0.773319, 7.347204),
            vector(-0.773319, 4.206004), vector(-0.773319, 1.064803)
        ]
    },
    {
        "position" : -8.000000,
        "points" : [
            vector(-1.788132, -2.056081), vector(-1.788132, -5.204054), vector(-1.788132, -8.352027),
            vector(-1.788132, -11.500000), vector(0.837429, -12.471719), vector(3.918435, -11.868166),
            vector(6.720538, -10.477403), vector(6.960653, -7.387710), vector(6.960374, -4.239737),
            vector(6.960095, -1.091764), vector(6.959816, 2.056209), vector(6.959538, 5.204181),
            vector(6.959259, 8.352154), vector(5.921707, 11.006284), vector(2.992430, 12.135802),
            vector(-0.126162, 12.500000), vector(-1.788131, 10.535810), vector(-1.788131, 7.387837),
            vector(-1.788131, 4.239864), vector(-1.788132, 1.091891)
        ]
    },
    {
        "position" : -6.000000,
        "points" : [
            vector(-2.451516, -1.887745), vector(-2.451516, -5.091830), vector(-2.451516, -8.295915),
            vector(-2.451516, -11.500000), vector(0.182569, -12.497008), vector(3.345185, -12.042712),
            vector(6.288913, -10.800670), vector(6.658244, -7.724511), vector(6.658244, -4.520426),
            vector(6.658244, -1.316340), vector(6.658244, 1.887745), vector(6.658244, 5.091830),
            vector(6.658244, 8.295915), vector(5.788987, 11.077089), vector(2.791495, 12.183546),
            vector(-0.388811, 12.500000), vector(-2.451515, 10.928596), vector(-2.451515, 7.724511),
            vector(-2.451515, 4.520425), vector(-2.451516, 1.316340)
        ]
    },
    {
        "position" : -3.000000,
        "points" : [
            vector(-1.863238, -2.073050), vector(-1.863238, -5.215367), vector(-1.863238, -8.357683),
            vector(-1.863238, -11.500000), vector(0.738058, -12.477126), vector(3.818435, -11.900744),
            vector(6.573968, -10.483025), vector(6.658244, -7.353899), vector(6.658244, -4.211583),
            vector(6.658244, -1.069266), vector(6.658244, 2.073050), vector(6.658244, 5.215367),
            vector(6.658244, 8.357683), vector(5.788987, 11.077089), vector(2.851798, 12.170190),
            vector(-0.265274, 12.500000), vector(-1.863238, 10.496216), vector(-1.863238, 7.353899),
            vector(-1.863238, 4.211583), vector(-1.863238, 1.069266)
        ]
    },
    {
        "position" : 0.000000,
        "points" : [
            vector(-3.500000, -1.573142), vector(-3.500000, -4.882095), vector(-3.500000, -8.191047),
            vector(-3.500000, -11.500000), vector(-0.761213, -12.500000), vector(2.530009, -12.240113),
            vector(5.644347, -11.151520), vector(6.658244, -8.353715), vector(6.658244, -5.044763),
            vector(6.658244, -1.735810), vector(6.658244, 1.573142), vector(6.658244, 4.882095),
            vector(6.658244, 8.191047), vector(5.788987, 11.077089), vector(2.688999, 12.205719),
            vector(-0.598545, 12.500000), vector(-3.485716, 11.661851), vector(-3.500000, 8.353715),
            vector(-3.500000, 5.044763), vector(-3.500000, 1.735810)
        ]
    },
    {
        "position" : 3.500000,
        "points" : [
            vector(-1.750411, -2.098960), vector(-1.750411, -5.232640), vector(-1.750411, -8.366320),
            vector(-1.750411, -11.500000), vector(0.815694, -12.473307), vector(3.884206, -11.879577),
            vector(6.598715, -10.427954), vector(6.658244, -7.302079), vector(6.658244, -4.168400),
            vector(6.658244, -1.034720), vector(6.658244, 2.098960), vector(6.658244, 5.232640),
            vector(6.658244, 8.366320), vector(5.788987, 11.077089), vector(2.860175, 12.168088),
            vector(-0.248000, 12.500000), vector(-1.750411, 10.435759), vector(-1.750411, 7.302079),
            vector(-1.750411, 4.168400), vector(-1.750411, 1.034720)
        ]
    },
    {
        "position" : 6.000000,
        "points" : [
            vector(-2.900288, -1.756249), vector(-2.900288, -5.004166), vector(-2.900288, -8.252083),
            vector(-2.900288, -11.500000), vector(-0.211894, -12.500000), vector(3.005999, -12.131502),
            vector(6.022100, -10.952019), vector(6.658244, -7.987502), vector(6.658244, -4.739585),
            vector(6.658244, -1.491668), vector(6.658244, 1.756249), vector(6.658244, 5.004166),
            vector(6.658244, 8.252083), vector(5.788987, 11.077089), vector(2.748654, 12.192814),
            vector(-0.476475, 12.500000), vector(-2.900288, 11.235419), vector(-2.900288, 7.987502),
            vector(-2.900288, 4.739585), vector(-2.900288, 1.491668)
        ]
    },
    {
        "position" : 8.000000,
        "points" : [
            vector(-3.041471, -1.666433), vector(-3.041471, -4.944289), vector(-3.041471, -8.222144),
            vector(-3.041471, -11.500000), vector(-0.330918, -12.500000), vector(2.919753, -12.153760),
            vector(5.970165, -10.980247), vector(6.959275, -8.167261), vector(6.959565, -4.889406),
            vector(6.959856, -1.611550), vector(6.960146, 1.666306), vector(6.960436, 4.944161),
            vector(6.960726, 8.222017), vector(5.921707, 11.006284), vector(2.866081, 12.165819),
            vector(-0.385928, 12.500000), vector(-3.041471, 11.444990), vector(-3.041471, 8.167134),
            vector(-3.041471, 4.889278), vector(-3.041471, 1.611423)
        ]
    },
    {
        "position" : 10.000000,
        "points" : [
            vector(-2.498444, -1.935769), vector(-2.498444, -5.123846), vector(-2.498444, -8.311923),
            vector(-2.498444, -11.500000), vector(0.125195, -12.498634), vector(3.274581, -12.063070),
            vector(5.326507, -9.884326), vector(6.893998, -7.108212), vector(8.453141, -4.327646),
            vector(9.000000, -1.252308), vector(9.000000, 1.935769), vector(8.125450, 4.927242),
            vector(6.557959, 7.703356), vector(4.990468, 10.479470), vector(2.610371, 12.223702),
            vector(-0.558258, 12.500000), vector(-2.498444, 10.816539), vector(-2.498444, 7.628462),
            vector(-2.498444, 4.440385), vector(-2.498444, 1.252308)
        ]
    },
    {
        "position" : 12.000000,
        "points" : [
            vector(-2.173468, -1.264487), vector(-2.173472, -4.420556), vector(-2.173475, -7.576626),
            vector(-2.173459, -10.732696), vector(-0.354035, -12.500000), vector(2.778547, -12.186667),
            vector(5.059405, -10.357380), vector(6.611158, -7.609137), vector(8.162912, -4.860895),
            vector(9.000000, -1.891583), vector(9.000000, 1.264487), vector(8.462047, 4.309930),
            vector(6.919485, 7.063074), vector(5.367731, 9.811317), vector(3.386150, 12.031866),
            vector(0.273044, 12.497013), vector(-2.173455, 11.359792), vector(-2.173458, 8.203722),
            vector(-2.173462, 5.047653), vector(-2.173465, 1.891583)
        ]
    },
    {
        "position" : 14.000000,
        "points" : [
            vector(-2.139136, -2.041933), vector(-2.139136, -5.194622), vector(-2.139136, -8.347311),
            vector(-2.139136, -11.500000), vector(0.443587, -12.491431), vector(3.546910, -11.985745),
            vector(5.448303, -9.668620), vector(6.998394, -6.923321), vector(8.532621, -4.169561),
            vector(9.000000, -1.110756), vector(9.000000, 2.041933), vector(8.090651, 4.988873),
            vector(6.540560, 7.734171), vector(4.990468, 10.479470), vector(2.645002, 12.216420),
            vector(-0.487482, 12.500000), vector(-2.139136, 10.568823), vector(-2.139136, 7.416134),
            vector(-2.139136, 4.263445), vector(-2.139136, 1.110756)
        ]
    },
    {
        "position" : 16.000000,
        "points" : [
            vector(-3.062500, -0.000001), vector(-2.874427, -3.299595), vector(-2.681194, -6.598972),
            vector(-2.487962, -9.898349), vector(-1.258751, -12.500000), vector(2.037071, -12.332143),
            vector(5.189245, -11.371457), vector(7.979314, -9.618504), vector(9.000000, -6.610060),
            vector(9.000000, -3.305029), vector(9.000000, 0.000001), vector(9.000000, 3.305032),
            vector(9.000000, 6.610062), vector(7.979313, 9.618506), vector(5.189243, 11.371458),
            vector(2.037069, 12.332143), vector(-1.258753, 12.500000), vector(-2.487942, 9.898346),
            vector(-2.681181, 6.598970), vector(-2.874420, 3.299593)
        ]
    },
    {
        "position" : 18.000000,
        "points" : [
            vector(-4.212500, -0.000000), vector(-3.890832, -3.069810), vector(-3.545646, -6.137857),
            vector(-3.200461, -9.205903), vector(-2.639078, -12.197324), vector(0.368987, -12.494452),
            vector(2.661322, -10.962172), vector(4.272818, -8.328706), vector(5.884315, -5.695241),
            vector(7.388493, -3.005281), vector(8.000000, 0.000000), vector(7.388493, 3.005281),
            vector(5.884315, 5.695241), vector(4.272818, 8.328706), vector(2.661322, 10.962172),
            vector(0.368987, 12.494452), vector(-2.639078, 12.197324), vector(-3.200461, 9.205903),
            vector(-3.545646, 6.137857), vector(-3.890832, 3.069810)
        ]
    },
    {
        "position" : 19.000000,
        "points" : [
            vector(-4.499711, -0.000395), vector(-4.151318, -3.376229), vector(-3.777517, -6.750150),
            vector(-3.403715, -10.124071), vector(-1.796050, -12.500000), vector(1.594274, -12.397840),
            vector(4.860685, -11.513420), vector(7.771273, -9.787657), vector(9.000000, -6.788735),
            vector(9.000000, -3.394170), vector(9.000000, 0.000395), vector(9.000000, 3.394960),
            vector(9.000000, 6.789525), vector(7.770650, 9.788143), vector(4.859959, 11.513732),
            vector(1.593489, 12.397924), vector(-1.796840, 12.500000), vector(-3.403805, 10.123287),
            vector(-3.777613, 6.749366), vector(-4.151422, 3.375446)
        ]
    },
];

const THUMB_TRAPEZIAL_STALK_BOTTOM = [
    {
        "position" : -15.650000,
        "points" : [
            vector(-1.630000, -1.300000), vector(-1.030000, -1.900000), vector(1.030000, -1.900000),
            vector(1.630000, -1.300000), vector(1.630000, 1.300000), vector(1.030000, 1.900000),
            vector(-1.030000, 1.900000), vector(-1.630000, 1.300000)
        ]
    },
    {
        "position" : -12.000000,
        "points" : [
            vector(-1.630000, -1.300000), vector(-1.030000, -1.900000), vector(1.030000, -1.900000),
            vector(1.630000, -1.300000), vector(1.630000, 1.300000), vector(1.030000, 1.900000),
            vector(-1.030000, 1.900000), vector(-1.630000, 1.300000)
        ]
    },
];

const THUMB_TRAPEZIAL_STALK_TOP = [
    {
        "position" : 19.000000,
        "points" : [
            vector(-2.020000, -1.680000), vector(-1.420000, -2.280000), vector(1.420000, -2.280000),
            vector(2.020000, -1.680000), vector(2.020000, 1.680000), vector(1.420000, 2.280000),
            vector(-1.420000, 2.280000), vector(-2.020000, 1.680000)
        ]
    },
    {
        "position" : 22.650000,
        "points" : [
            vector(-1.630000, -1.300000), vector(-1.030000, -1.900000), vector(1.030000, -1.900000),
            vector(1.630000, -1.300000), vector(1.630000, 1.300000), vector(1.030000, 1.900000),
            vector(-1.030000, 1.900000), vector(-1.630000, 1.300000)
        ]
    },
];

const THUMB_TRAPEZIAL_CAVITY = [
    {
        "position" : -6.000000,
        "points" : [
            vector(-2.450000, -6.650000), vector(-1.450000, -7.650000), vector(5.660000, -7.650000),
            vector(6.660000, -6.650000), vector(6.660000, 6.650000), vector(5.660000, 7.650000),
            vector(-1.450000, 7.650000), vector(-2.450000, 6.650000)
        ]
    },
    {
        "position" : 0.000000,
        "points" : [
            vector(-3.500000, -6.650000), vector(-2.500000, -7.650000), vector(5.660000, -7.650000),
            vector(6.660000, -6.650000), vector(6.660000, 6.650000), vector(5.660000, 7.650000),
            vector(-2.500000, 7.650000), vector(-3.500000, 6.650000)
        ]
    },
    {
        "position" : 3.500000,
        "points" : [
            vector(-1.750000, -6.650000), vector(-0.750000, -7.650000), vector(5.660000, -7.650000),
            vector(6.660000, -6.650000), vector(6.660000, 6.650000), vector(5.660000, 7.650000),
            vector(-0.750000, 7.650000), vector(-1.750000, 6.650000)
        ]
    },
    {
        "position" : 8.000000,
        "points" : [
            vector(-3.040000, -6.270000), vector(-2.040000, -7.270000), vector(5.960000, -7.270000),
            vector(6.960000, -6.270000), vector(6.960000, 6.270000), vector(5.960000, 7.270000),
            vector(-2.040000, 7.270000), vector(-3.040000, 6.270000)
        ]
    },
    {
        "position" : 9.000000,
        "points" : [
            vector(7.310000, -9.140000), vector(7.940000, -10.140000), vector(8.310000, -10.140000),
            vector(8.940000, -9.140000), vector(8.940000, 9.140000), vector(8.310000, 10.140000),
            vector(7.940000, 10.140000), vector(7.310000, 9.140000)
        ]
    },
];

const THUMB_DISTAL_BODY_SECTIONS = [
    {
        "position" : -8.000000,
        "points" : [
            vector(-0.399875, -0.873460), vector(-0.399875, -1.973662), vector(-0.308818, -3.037669),
            vector(0.781527, -3.107375), vector(1.881713, -3.113153), vector(2.981897, -3.119351),
            vector(4.082079, -3.126032), vector(5.182257, -3.133257), vector(6.194356, -2.973942),
            vector(6.199750, -1.879134), vector(6.199750, -0.778933), vector(6.199750, 0.321269),
            vector(6.153279, 1.375000), vector(5.053077, 1.375000), vector(3.952875, 1.375000),
            vector(2.852674, 1.375000), vector(1.752472, 1.375000), vector(0.652270, 1.375000),
            vector(-0.399875, 1.326944), vector(-0.399875, 0.226742)
        ]
    },
    {
        "position" : -7.990000,
        "points" : [
            vector(-0.399875, -0.873460), vector(-0.399875, -1.973662), vector(-0.308818, -3.037669),
            vector(0.781527, -3.107375), vector(1.881713, -3.113153), vector(2.981897, -3.119351),
            vector(4.082079, -3.126032), vector(5.182257, -3.133257), vector(6.194356, -2.973942),
            vector(6.199750, -1.879134), vector(6.199750, -0.778933), vector(6.199750, 0.321269),
            vector(6.153279, 1.375000), vector(5.053077, 1.375000), vector(3.952875, 1.375000),
            vector(2.852674, 1.375000), vector(1.752472, 1.375000), vector(0.652270, 1.375000),
            vector(-0.399875, 1.326944), vector(-0.399875, 0.226742)
        ]
    },
    {
        "position" : -6.000000,
        "points" : [
            vector(-5.291503, -0.340506), vector(-5.292771, -2.914074), vector(-3.390271, -4.308895),
            vector(-0.817066, -4.350000), vector(1.757771, -4.350000), vector(4.332608, -4.350000),
            vector(6.905281, -4.319740), vector(8.000000, -2.278757), vector(8.000000, 0.296080),
            vector(6.504084, 1.375000), vector(8.000000, 2.734837), vector(5.785000, 2.375000),
            vector(4.069705, 1.515458), vector(6.394782, 4.350000), vector(3.819945, 4.350000),
            vector(1.245108, 4.350000), vector(-1.329729, 4.350000), vector(-3.892420, 4.196453),
            vector(-5.282075, 2.375000), vector(-4.432172, 1.375000)
        ]
    },
    {
        "position" : -3.000000,
        "points" : [
            vector(-7.416198, -0.246390), vector(-7.416198, -2.612288), vector(-6.134605, -4.321107),
            vector(-3.770437, -4.350000), vector(-1.404538, -4.350000), vector(0.961361, -4.350000),
            vector(3.327259, -4.350000), vector(5.693158, -4.350000), vector(7.817397, -3.681176),
            vector(8.000000, -1.348025), vector(8.000000, 1.017873), vector(7.905228, 3.372474),
            vector(5.954681, 4.350000), vector(3.588783, 4.350000), vector(1.222884, 4.350000),
            vector(-1.143015, 4.350000), vector(-3.508913, 4.350000), vector(-5.874706, 4.345168),
            vector(-7.412809, 2.850000), vector(-6.671689, 1.375000)
        ]
    },
    {
        "position" : -2.000000,
        "points" : [
            vector(-7.745967, -0.626340), vector(-7.720331, -3.142321), vector(-5.796363, -4.350000),
            vector(-3.279094, -4.350000), vector(-0.812214, -4.679273), vector(1.585890, -4.414584),
            vector(4.097960, -4.350000), vector(6.615228, -4.350000), vector(8.000000, -2.645116),
            vector(8.000000, -0.127847), vector(6.985579, 1.375000), vector(8.000000, 2.844049),
            vector(6.343416, 4.350000), vector(3.826148, 4.350000), vector(1.324029, 4.486803),
            vector(-1.064537, 4.578277), vector(-3.550906, 4.350000), vector(-6.068175, 4.350000),
            vector(-7.742343, 2.850000), vector(-7.230038, 1.375000)
        ]
    },
    {
        "position" : -1.000000,
        "points" : [
            vector(-7.937254, -1.712423), vector(-6.899884, -4.282522), vector(-3.868271, -4.350000),
            vector(-1.615549, -5.577569), vector(-0.499529, -7.500000), vector(1.615549, -6.576627),
            vector(2.869213, -4.350000), vector(5.907665, -4.350000), vector(8.000000, -2.836509),
            vector(8.000000, 0.201942), vector(7.226800, 2.375000), vector(7.052034, 4.243134),
            vector(4.026903, 4.350000), vector(1.615549, 5.418937), vector(0.658161, 7.500000),
            vector(-1.615549, 6.735259), vector(-2.710581, 4.350000), vector(-5.749033, 4.350000),
            vector(-7.935875, 2.850000), vector(-7.937254, 1.326029)
        ]
    },
    {
        "position" : 0.000000,
        "points" : [
            vector(-8.000000, -1.729483), vector(-6.948817, -4.290341), vector(-3.914071, -4.350000),
            vector(-1.634000, -5.540109), vector(-0.553545, -7.500000), vector(1.634000, -6.647199),
            vector(2.806982, -4.350000), vector(5.847328, -4.350000), vector(8.000000, -2.900380),
            vector(8.000000, 0.139966), vector(7.305312, 2.375000), vector(6.977541, 4.269594),
            vector(3.946137, 4.350000), vector(1.634000, 5.508044), vector(0.585610, 7.500000),
            vector(-1.634000, 6.679264), vector(-2.774916, 4.350000), vector(-5.815262, 4.350000),
            vector(-8.001208, 2.850000), vector(-8.000000, 1.310863)
        ]
    },
    {
        "position" : 1.000000,
        "points" : [
            vector(-7.937254, -1.714609), vector(-6.896214, -4.282487), vector(-3.863775, -4.350000),
            vector(-1.615549, -5.582866), vector(-0.493430, -7.500000), vector(1.615549, -6.569726),
            vector(2.876915, -4.350000), vector(5.916169, -4.350000), vector(8.000000, -2.838509),
            vector(8.000000, 0.200745), vector(7.226404, 2.375000), vector(7.055726, 4.244498),
            vector(4.029598, 4.350000), vector(1.615549, 5.417044), vector(0.659252, 7.500000),
            vector(-1.615549, 6.735548), vector(-2.711093, 4.350000), vector(-5.750346, 4.350000),
            vector(-7.938049, 2.850000), vector(-7.937254, 1.324644)
        ]
    },
    {
        "position" : 2.000000,
        "points" : [
            vector(-7.745967, -0.630564), vector(-7.719424, -3.147721), vector(-5.785269, -4.350000),
            vector(-3.266680, -4.350000), vector(-0.799513, -4.684500), vector(1.600538, -4.411100),
            vector(4.114338, -4.350000), vector(6.632927, -4.350000), vector(8.000000, -2.648772),
            vector(8.000000, -0.130183), vector(6.986593, 1.375000), vector(8.000000, 2.844356),
            vector(6.349934, 4.350000), vector(3.831345, 4.350000), vector(1.327725, 4.485636),
            vector(-1.062148, 4.579183), vector(-3.549673, 4.350000), vector(-6.068262, 4.350000),
            vector(-7.743926, 2.850000), vector(-7.232941, 1.375000)
        ]
    },
    {
        "position" : 4.000000,
        "points" : [
            vector(-6.928203, -0.422451), vector(-6.922234, -2.941483), vector(-5.132581, -4.350000),
            vector(-2.613451, -4.350000), vector(-0.094322, -4.350000), vector(2.424808, -4.350000),
            vector(4.943938, -4.350000), vector(7.425831, -4.153008), vector(8.000000, -1.832389),
            vector(8.000000, 0.686741), vector(6.169130, 1.375000), vector(7.443387, 2.375000),
            vector(7.340289, 4.112297), vector(4.866676, 4.350000), vector(2.347546, 4.350000),
            vector(-0.171583, 4.350000), vector(-2.690713, 4.350000), vector(-5.209776, 4.346608),
            vector(-6.925415, 2.850000), vector(-6.206524, 1.375000)
        ]
    },
    {
        "position" : 6.000000,
        "points" : [
            vector(-5.436622, -2.222239), vector(-4.249077, -4.257479), vector(-1.655660, -4.350000),
            vector(0.946435, -4.350000), vector(3.548531, -4.350000), vector(6.150626, -4.350000),
            vector(8.000000, -3.078493), vector(8.000000, -0.476398), vector(8.000000, 2.125697),
            vector(5.662376, 2.131547), vector(3.816827, 1.375000), vector(7.004960, 4.282081),
            vector(4.539121, 3.702268), vector(2.552487, 2.712755), vector(1.587637, 4.350000),
            vector(-1.014458, 4.350000), vector(-3.616526, 4.348650), vector(-5.436409, 2.850000),
            vector(-4.069705, 1.615035), vector(-5.436622, 0.379857)
        ]
    },
    {
        "position" : 8.000000,
        "points" : [
            vector(-4.109182, -0.822361), vector(-4.109521, -2.864841), vector(-2.871782, -4.301542),
            vector(-0.832177, -4.350000), vector(1.210642, -4.350000), vector(3.253462, -4.350000),
            vector(5.296281, -4.350000), vector(7.323252, -4.241214), vector(8.000000, -2.468539),
            vector(7.500000, -0.925720), vector(7.500000, 1.117100), vector(8.000000, 2.659919),
            vector(7.053633, 4.281313), vector(3.907554, 1.375000), vector(4.680251, 2.645122),
            vector(5.018193, 4.350000), vector(1.864735, 1.375000), vector(-0.178085, 1.375000),
            vector(-2.220904, 1.375000), vector(-4.109182, 1.220459)
        ]
    },
    {
        "position" : 10.000000,
        "points" : [
            vector(-3.303287, -0.210176), vector(-3.303287, -2.210679), vector(-2.773428, -4.055173),
            vector(-0.867251, -4.443169), vector(1.133252, -4.443169), vector(3.133756, -4.443169),
            vector(5.134259, -4.443169), vector(7.132502, -4.414787), vector(8.000000, -2.830625),
            vector(7.760117, -1.070004), vector(8.000000, 0.170382), vector(7.512631, 1.658254),
            vector(7.998884, 3.171364), vector(6.716765, 4.443169), vector(4.716262, 4.443169),
            vector(2.715759, 4.443169), vector(0.715255, 4.443169), vector(-1.285248, 4.443169),
            vector(-3.048324, 3.740350), vector(-3.303287, 1.790327)
        ]
    },
    {
        "position" : 12.000000,
        "points" : [
            vector(0.053426, -1.173440), vector(0.053426, -2.927029), vector(0.053426, -4.680618),
            vector(1.699715, -4.787856), vector(3.453304, -4.787856), vector(5.206893, -4.787856),
            vector(6.959700, -4.788638), vector(8.000000, -3.619904), vector(8.000000, -1.866315),
            vector(7.874995, -0.987721), vector(8.000000, 0.640863), vector(8.000000, 2.394452),
            vector(7.866094, 4.127347), vector(6.367222, 4.787856), vector(4.613634, 4.787856),
            vector(2.860045, 4.787856), vector(1.106456, 4.787856), vector(0.053426, 4.087327),
            vector(0.053426, 2.333738), vector(0.053426, 0.580149)
        ]
    },
    {
        "position" : 15.000000,
        "points" : [
            vector(2.190835, -0.204590), vector(2.190835, -1.947019), vector(2.190835, -3.689449),
            vector(2.190835, -5.431879), vector(3.593060, -5.772083), vector(5.335490, -5.772083),
            vector(7.076920, -5.771083), vector(8.000000, -4.542911), vector(8.000000, -2.800481),
            vector(8.000000, -1.058051), vector(7.703071, 0.387449), vector(8.000000, 1.426809),
            vector(8.000000, 3.169239), vector(7.978315, 4.910271), vector(6.668741, 5.772083),
            vector(4.926311, 5.772083), vector(3.183881, 5.772083), vector(2.190835, 5.022700),
            vector(2.190835, 3.280270), vector(2.190835, 1.537840)
        ]
    },
    {
        "position" : 18.000000,
        "points" : [
            vector(3.128335, -0.780954), vector(3.128335, -2.578491), vector(3.128335, -4.376027),
            vector(3.681345, -5.718312), vector(5.445400, -6.063634), vector(7.209535, -6.407845),
            vector(8.000000, -5.057389), vector(8.000000, -3.259852), vector(8.000000, -1.462316),
            vector(8.000000, -0.664779), vector(7.888926, 1.021683), vector(8.000000, 1.930294),
            vector(8.000000, 3.727830), vector(8.000000, 5.525367), vector(6.723408, 6.406831),
            vector(4.925871, 6.406831), vector(3.128335, 6.406831), vector(3.128335, 4.611655),
            vector(3.128335, 2.814119), vector(3.128335, 1.016582)
        ]
    },
    {
        "position" : 21.000000,
        "points" : [
            vector(4.065835, -1.203515), vector(4.065835, -2.969390), vector(4.065835, -4.735266),
            vector(4.065835, -6.501142), vector(5.830568, -6.500000), vector(7.591175, -6.456784),
            vector(8.000000, -4.862156), vector(8.000000, -3.096281), vector(8.000000, -1.330405),
            vector(8.000000, -0.564529), vector(7.873797, 0.327550), vector(8.000000, 1.967223),
            vector(8.000000, 3.733099), vector(8.000000, 5.498974), vector(6.957575, 6.500000),
            vector(5.191699, 6.500000), vector(4.065835, 5.859989), vector(4.065835, 4.094113),
            vector(4.065835, 2.328237), vector(4.065835, 0.562361)
        ]
    },
    {
        "position" : 24.000000,
        "points" : [
            vector(5.003335, -1.312350), vector(5.003335, -2.892701), vector(5.003335, -4.473053),
            vector(5.003335, -6.053405), vector(6.137091, -6.500000), vector(7.713426, -6.467951),
            vector(8.000000, -5.007164), vector(8.000000, -3.426813), vector(8.000000, -1.846461),
            vector(8.000000, -0.266109), vector(8.000000, 1.314243), vector(8.000000, 2.894594),
            vector(8.000000, 4.474946), vector(8.000000, 6.055298), vector(6.673096, 6.500000),
            vector(5.092744, 6.500000), vector(5.003335, 5.009058), vector(5.003335, 3.428706),
            vector(5.003335, 1.848354), vector(5.003335, 0.268002)
        ]
    },
    {
        "position" : 27.000000,
        "points" : [
            vector(5.908458, -0.267230), vector(5.908458, -1.766086), vector(5.908458, -3.264943),
            vector(5.908458, -4.763799), vector(5.908458, -6.262656), vector(7.169971, -6.500000),
            vector(8.000000, -5.726536), vector(8.000000, -4.227679), vector(8.000000, -2.728823),
            vector(8.000000, -1.229966), vector(8.000000, 0.268891), vector(8.000000, 1.767747),
            vector(8.000000, 3.266604), vector(8.000000, 4.765460), vector(8.000000, 6.264317),
            vector(6.635511, 6.500000), vector(5.908458, 5.728196), vector(5.908458, 4.229340),
            vector(5.908458, 2.730483), vector(5.908458, 1.231627)
        ]
    },
    {
        "position" : 30.000000,
        "points" : [
            vector(6.000000, -0.500000), vector(6.000000, -1.434495), vector(6.000000, -2.368990),
            vector(6.000000, -3.303485), vector(6.065505, -4.172476), vector(7.000000, -4.172476),
            vector(7.000000, -3.237980), vector(7.000000, -2.303485), vector(7.000000, -1.368990),
            vector(7.000000, -0.434495), vector(7.000000, 0.500000), vector(7.000000, 1.434495),
            vector(7.000000, 2.368990), vector(7.000000, 3.303485), vector(6.934495, 4.172476),
            vector(6.000000, 4.172476), vector(6.000000, 3.237980), vector(6.000000, 2.303485),
            vector(6.000000, 1.368990), vector(6.000000, 0.434495)
        ]
    },
    {
        "position" : 30.720000,
        "points" : [
            vector(6.000000, -0.197249), vector(6.000000, -0.420960), vector(6.052227, -0.592445),
            vector(6.275939, -0.592445), vector(6.499651, -0.592445), vector(6.723362, -0.592445),
            vector(6.947074, -0.592445), vector(7.103123, -0.467186), vector(7.151811, -0.249411),
            vector(7.167991, -0.026455), vector(7.159002, 0.196996), vector(7.119304, 0.416860),
            vector(7.000000, 0.592445), vector(6.776288, 0.592445), vector(6.552577, 0.592445),
            vector(6.328865, 0.592445), vector(6.105153, 0.592445), vector(6.000000, 0.473886),
            vector(6.000000, 0.250175), vector(6.000000, 0.026463)
        ]
    },
    {
        "position" : 30.734000,
        "points" : [
            vector(6.000000, -0.197249), vector(6.000000, -0.420960), vector(6.052227, -0.592445),
            vector(6.275939, -0.592445), vector(6.499651, -0.592445), vector(6.723362, -0.592445),
            vector(6.947074, -0.592445), vector(7.103123, -0.467186), vector(7.151811, -0.249411),
            vector(7.167991, -0.026455), vector(7.159002, 0.196996), vector(7.119304, 0.416860),
            vector(7.000000, 0.592445), vector(6.776288, 0.592445), vector(6.552577, 0.592445),
            vector(6.328865, 0.592445), vector(6.105153, 0.592445), vector(6.000000, 0.473886),
            vector(6.000000, 0.250175), vector(6.000000, 0.026463)
        ]
    },
];

const THUMB_DISTAL_SKIN_SECTIONS = [
    {
        "position" : 3.607100,
        "points" : [
            vector(9.731475, -0.801682), vector(9.731475, -2.509911), vector(9.731475, -4.218140),
            vector(9.731475, -5.926370), vector(9.731475, -7.634599), vector(10.310283, -7.736382),
            vector(10.316418, -6.028342), vector(10.316418, -4.320113), vector(10.316418, -2.611884),
            vector(10.316418, -0.903654), vector(10.316418, 0.804575), vector(10.316418, 2.512804),
            vector(10.316418, 4.221034), vector(10.316418, 5.929263), vector(10.316416, 7.637491),
            vector(9.731475, 7.739465), vector(9.731475, 6.031236), vector(9.731475, 4.323006),
            vector(9.731475, 2.614777), vector(9.731475, 0.906548)
        ]
    },
    {
        "position" : 3.700000,
        "points" : [
            vector(9.731475, -0.801682), vector(9.731475, -2.509911), vector(9.731475, -4.218140),
            vector(9.731475, -5.926370), vector(9.731475, -7.634599), vector(10.310283, -7.736382),
            vector(10.316418, -6.028342), vector(10.316418, -4.320113), vector(10.316418, -2.611884),
            vector(10.316418, -0.903654), vector(10.316418, 0.804575), vector(10.316418, 2.512804),
            vector(10.316418, 4.221034), vector(10.316418, 5.929263), vector(10.316416, 7.637491),
            vector(9.731475, 7.739465), vector(9.731475, 6.031236), vector(9.731475, 4.323006),
            vector(9.731475, 2.614777), vector(9.731475, 0.906548)
        ]
    },
    {
        "position" : 4.000000,
        "points" : [
            vector(9.211859, -0.779027), vector(9.211859, -2.668365), vector(9.211859, -4.557702),
            vector(9.211859, -6.447040), vector(9.211859, -8.336378), vector(10.239292, -8.612001),
            vector(10.518645, -6.775896), vector(10.518645, -4.886558), vector(10.518645, -2.997221),
            vector(10.518645, -1.107883), vector(10.518645, 0.781455), vector(10.518645, 2.670793),
            vector(10.518645, 4.560131), vector(10.518645, 6.449469), vector(10.390281, 8.322589),
            vector(9.211859, 8.667663), vector(9.211859, 6.778325), vector(9.211859, 4.888987),
            vector(9.211859, 2.999649), vector(9.211859, 1.110311)
        ]
    },
    {
        "position" : 4.600000,
        "points" : [
            vector(8.172629, -1.951181), vector(8.172629, -4.013033), vector(8.172629, -6.074886),
            vector(8.172629, -8.136739), vector(9.031555, -9.583824), vector(10.561156, -8.339820),
            vector(10.697482, -6.295083), vector(10.697482, -4.233230), vector(10.697482, -2.171378),
            vector(10.697482, -0.109525), vector(10.697482, 1.952328), vector(10.697482, 4.014180),
            vector(10.697482, 6.076033), vector(10.629695, 8.131923), vector(9.245726, 9.539306),
            vector(8.172629, 8.358083), vector(8.172629, 6.296230), vector(8.172629, 4.234377),
            vector(8.172629, 2.172525), vector(8.172629, 0.110672)
        ]
    },
    {
        "position" : 5.000000,
        "points" : [
            vector(8.261796, 1.462742), vector(8.780425, -0.235960), vector(9.299054, -1.934662),
            vector(9.817682, -3.633364), vector(10.336311, -5.332066), vector(10.787554, -6.579284),
            vector(10.787554, -4.803174), vector(10.787554, -3.027065), vector(10.787554, -1.250956),
            vector(10.787554, 0.525154), vector(10.787554, 2.301263), vector(10.787554, 4.077372),
            vector(10.787554, 5.853481), vector(10.787468, 7.629505), vector(10.038937, 9.175360),
            vector(8.366051, 9.629304), vector(7.483315, 8.450988), vector(7.483315, 6.674878),
            vector(7.483315, 4.898769), vector(7.743168, 3.161444)
        ]
    },
    {
        "position" : 6.000000,
        "points" : [
            vector(8.000000, -0.667580), vector(6.708204, -4.560095), vector(6.708204, -6.892878),
            vector(8.000000, -3.000362), vector(6.708204, -9.225660), vector(8.641151, -9.624243),
            vector(10.630363, -8.653129), vector(10.919995, -6.373308), vector(10.919995, -4.040526),
            vector(10.919995, -1.707743), vector(10.919995, 0.625039), vector(10.919995, 2.957821),
            vector(10.919995, 5.290604), vector(10.919352, 7.622744), vector(9.701689, 9.457586),
            vector(7.391694, 9.625187), vector(6.708204, 7.976187), vector(7.616127, 3.899539),
            vector(6.708204, 5.643405), vector(8.000000, 1.665203)
        ]
    },
    {
        "position" : 7.000000,
        "points" : [
            vector(8.000000, -0.026321), vector(5.656854, -5.828049), vector(6.723932, -4.350000),
            vector(5.656854, -8.373177), vector(8.000000, -2.571448), vector(6.956976, -9.617297),
            vector(9.494383, -9.535046), vector(10.944467, -7.653319), vector(10.945063, -5.108239),
            vector(10.945063, -2.563112), vector(10.945063, -0.017985), vector(10.945063, 2.527143),
            vector(10.945063, 5.072270), vector(10.946304, 7.616156), vector(9.530283, 9.525369),
            vector(6.994186, 9.617271), vector(8.000000, 2.518806), vector(5.656854, 8.410359),
            vector(6.686552, 4.346071), vector(5.656854, 5.865232)
        ]
    },
    {
        "position" : 8.000000,
        "points" : [
            vector(4.554677, -4.350000), vector(4.123106, -6.764975), vector(4.123101, -9.611522),
            vector(7.379564, -4.215036), vector(6.969647, -9.609618), vector(8.000000, -1.602675),
            vector(9.782612, -9.393861), vector(10.897215, -6.980306), vector(10.897215, -4.133759),
            vector(10.897215, -1.287212), vector(10.897215, 1.559335), vector(10.897215, 4.405882),
            vector(10.897206, 7.252429), vector(8.000000, 1.243872), vector(9.531740, 9.498386),
            vector(7.576321, 3.973151), vector(6.697576, 9.609801), vector(4.123106, 9.339436),
            vector(4.123106, 6.492890), vector(4.826763, 4.350000)
        ]
    },
    {
        "position" : 10.300000,
        "points" : [
            vector(-4.602851, -1.557267), vector(-4.288235, -4.575224), vector(-2.776175, -7.195119),
            vector(-0.318404, -8.960189), vector(2.641909, -9.593031), vector(5.691486, -9.590185),
            vector(8.740932, -9.582236), vector(10.657007, -7.589944), vector(10.654012, -4.543362),
            vector(10.654012, -1.493784), vector(10.654012, 1.555795), vector(10.654012, 4.605373),
            vector(10.653532, 7.654865), vector(8.676067, 9.585662), vector(5.626531, 9.590247),
            vector(2.577024, 9.590082), vector(-0.377452, 8.933126), vector(-2.820754, 7.147877),
            vector(-4.304890, 4.512441), vector(-4.602851, 1.492312)
        ]
    },
    {
        "position" : 12.000000,
        "points" : [
            vector(-5.159739, -1.658027), vector(-4.786573, -4.690892), vector(-3.188975, -7.287171),
            vector(-0.660580, -8.995888), vector(2.339053, -9.571072), vector(5.413761, -9.566403),
            vector(8.488365, -9.557721), vector(10.431269, -7.565871), vector(10.431589, -4.491480),
            vector(10.431589, -1.416770), vector(10.431589, 1.657941), vector(10.431589, 4.732651),
            vector(10.414287, 7.806598), vector(8.247125, 9.561743), vector(5.172419, 9.566784),
            vector(2.097860, 9.564704), vector(-0.880836, 8.897229), vector(-3.356073, 7.113032),
            vector(-4.861354, 4.461749), vector(-5.159739, 1.416684)
        ]
    },
    {
        "position" : 17.000000,
        "points" : [
            vector(-6.275967, -1.829272), vector(-5.792288, -4.846215), vector(-4.108428, -7.391296),
            vector(-1.503683, -8.982630), vector(1.527238, -9.385945), vector(4.604624, -9.366914),
            vector(7.682001, -9.346567), vector(9.669164, -7.401747), vector(9.671181, -4.324349),
            vector(9.671181, -1.246905), vector(9.671181, 1.830540), vector(9.671181, 4.907984),
            vector(9.574610, 7.975013), vector(7.100915, 9.350511), vector(4.023536, 9.370606),
            vector(0.946149, 9.389398), vector(-2.044176, 8.771045), vector(-4.507630, 6.969517),
            vector(-5.982651, 4.297529), vector(-6.275967, 1.248172)
        ]
    },
    {
        "position" : 18.800000,
        "points" : [
            vector(-6.359553, -1.818929), vector(-5.857648, -4.782667), vector(-4.188734, -7.278559),
            vector(-1.626640, -8.843540), vector(1.355339, -9.233008), vector(4.382332, -9.204286),
            vector(7.409307, -9.173766), vector(9.366638, -7.261479), vector(9.369063, -4.234351),
            vector(9.371488, -1.207223), vector(9.373914, 1.819905), vector(9.376339, 4.847034),
            vector(9.260566, 7.860445), vector(6.798611, 9.180069), vector(3.771632, 9.210224),
            vector(0.744636, 9.238596), vector(-2.194077, 8.619625), vector(-4.608811, 6.835937),
            vector(-6.060128, 4.206658), vector(-6.359553, 1.208200)
        ]
    },
    {
        "position" : 20.000000,
        "points" : [
            vector(-6.327468, -2.083644), vector(-5.706656, -4.949531), vector(-3.982343, -7.318079),
            vector(-1.437088, -8.769840), vector(1.483228, -9.086247), vector(4.436908, -9.049421),
            vector(7.390281, -9.003484), vector(9.210307, -7.026848), vector(9.211050, -4.073681),
            vector(9.211050, -1.119772), vector(9.211050, 1.834138), vector(9.211050, 4.788048),
            vector(8.311831, 7.465479), vector(6.177271, 9.026713), vector(3.223607, 9.064804),
            vector(0.270212, 9.078088), vector(-2.558349, 8.309987), vector(-4.813811, 6.437641),
            vector(-6.101332, 3.804591), vector(-6.327914, 0.870255)
        ]
    },
    {
        "position" : 23.700000,
        "points" : [
            vector(-5.857476, -0.531266), vector(-5.605122, -3.256144), vector(-4.406646, -5.706665),
            vector(-2.337324, -7.481725), vector(0.270068, -8.279419), vector(3.015273, -8.257091),
            vector(5.761216, -8.178581), vector(8.346892, -7.551750), vector(8.955116, -4.963259),
            vector(8.955116, -2.216194), vector(8.955116, 0.530872), vector(8.955116, 3.277937),
            vector(8.955116, 6.025002), vector(7.439613, 8.078294), vector(4.699143, 8.209441),
            vector(1.953155, 8.286362), vector(-0.775413, 8.097594), vector(-3.223366, 6.897780),
            vector(-4.985786, 4.817465), vector(-5.803553, 2.213528)
        ]
    },
    {
        "position" : 26.000000,
        "points" : [
            vector(-5.121825, -1.899455), vector(-4.299840, -4.238665), vector(-2.669222, -6.105314),
            vector(-0.439179, -7.185775), vector(2.038823, -7.342059), vector(4.530237, -7.223158),
            vector(7.021317, -7.097458), vector(8.784673, -5.565789), vector(8.905884, -3.083202),
            vector(8.905884, -0.588952), vector(8.905884, 1.905298), vector(8.905884, 4.399549),
            vector(8.090611, 6.661978), vector(5.703845, 7.164820), vector(3.212583, 7.286855),
            vector(0.720544, 7.365835), vector(-1.672708, 6.725217), vector(-3.623643, 5.197834),
            vector(-4.842475, 3.038519), vector(-5.230315, 0.587234)
        ]
    },
    {
        "position" : 28.000000,
        "points" : [
            vector(-4.020079, 0.000000), vector(-3.809546, -1.913686), vector(-3.069231, -3.681485),
            vector(-1.727605, -5.054006), vector(0.024306, -5.836113), vector(1.941845, -5.935399),
            vector(3.865081, -5.771431), vector(5.787393, -5.596957), vector(6.000000, -3.860304),
            vector(6.000000, -1.930089), vector(6.000000, 0.000127), vector(6.000000, 1.930343),
            vector(6.000000, 3.860559), vector(5.787139, 5.596981), vector(3.864828, 5.771453),
            vector(1.941591, 5.935420), vector(0.024056, 5.836319), vector(-1.727940, 5.054290),
            vector(-3.069485, 3.681588), vector(-3.809662, 1.913707)
        ]
    },
    {
        "position" : 29.500000,
        "points" : [
            vector(-2.089652, -0.873902), vector(-1.685360, -2.189540), vector(-0.830942, -3.264917),
            vector(0.388929, -3.896596), vector(1.761545, -3.961327), vector(3.123043, -3.717811),
            vector(4.480836, -3.447068), vector(5.831684, -3.143657), vector(6.000000, -1.891712),
            vector(6.000000, -0.507162), vector(6.000000, 0.877388), vector(6.000000, 2.261938),
            vector(5.471358, 3.228685), vector(4.118352, 3.522370), vector(2.759078, 3.785601),
            vector(1.392409, 4.001253), vector(0.037344, 3.779208), vector(-1.103715, 3.014757),
            vector(-1.843192, 1.854675), vector(-2.122352, 0.505162)
        ]
    },
    {
        "position" : 30.300000,
        "points" : [
            vector(0.164843, -0.207762), vector(0.250875, -0.600147), vector(0.435570, -0.957016),
            vector(0.727296, -1.233545), vector(1.102030, -1.376405), vector(1.502072, -1.350804),
            vector(1.857182, -1.163121), vector(2.155284, -0.890659), vector(2.398577, -0.569006),
            vector(2.541083, -0.193094), vector(2.537702, 0.207579), vector(2.390997, 0.581804),
            vector(2.145112, 0.901511), vector(1.845634, 1.172497), vector(1.488024, 1.354377),
            vector(1.087750, 1.374857), vector(0.715808, 1.224940), vector(0.426568, 0.945752),
            vector(0.245872, 0.586606), vector(0.162765, 0.193570)
        ]
    },
    {
        "position" : 30.388300,
        "points" : [
            vector(0.164843, -0.207762), vector(0.250875, -0.600147), vector(0.435570, -0.957016),
            vector(0.727296, -1.233545), vector(1.102030, -1.376405), vector(1.502072, -1.350804),
            vector(1.857182, -1.163121), vector(2.155284, -0.890659), vector(2.398577, -0.569006),
            vector(2.541083, -0.193094), vector(2.537702, 0.207579), vector(2.390997, 0.581804),
            vector(2.145112, 0.901511), vector(1.845634, 1.172497), vector(1.488024, 1.354377),
            vector(1.087750, 1.374857), vector(0.715808, 1.224940), vector(0.426568, 0.945752),
            vector(0.245872, 0.586606), vector(0.162765, 0.193570)
        ]
    },
];

const THUMB_DISTAL_SKIN_CAVITY = [
    {
        "position" : 9.000000,
        "points" : [
            vector(-3.300000, -3.500000), vector(-2.300000, -4.500000), vector(7.000000, -4.500000),
            vector(8.000000, -3.500000), vector(8.000000, 3.500000), vector(7.000000, 4.500000),
            vector(-2.300000, 4.500000), vector(-3.300000, 3.500000)
        ]
    },
    {
        "position" : 12.000000,
        "points" : [
            vector(0.050000, -3.800000), vector(1.050000, -4.800000), vector(7.000000, -4.800000),
            vector(8.000000, -3.800000), vector(8.000000, 3.800000), vector(7.000000, 4.800000),
            vector(1.050000, 4.800000), vector(0.050000, 3.800000)
        ]
    },
    {
        "position" : 17.000000,
        "points" : [
            vector(2.800000, -5.300000), vector(3.800000, -6.300000), vector(7.000000, -6.300000),
            vector(8.000000, -5.300000), vector(8.000000, 5.300000), vector(7.000000, 6.300000),
            vector(3.800000, 6.300000), vector(2.800000, 5.300000)
        ]
    },
    {
        "position" : 20.000000,
        "points" : [
            vector(3.750000, -5.500000), vector(4.750000, -6.500000), vector(7.000000, -6.500000),
            vector(8.000000, -5.500000), vector(8.000000, 5.500000), vector(7.000000, 6.500000),
            vector(4.750000, 6.500000), vector(3.750000, 5.500000)
        ]
    },
    {
        "position" : 23.700000,
        "points" : [
            vector(4.900000, -5.500000), vector(5.900000, -6.500000), vector(7.000000, -6.500000),
            vector(8.000000, -5.500000), vector(8.000000, 5.500000), vector(7.000000, 6.500000),
            vector(5.900000, 6.500000), vector(4.900000, 5.500000)
        ]
    },
    {
        "position" : 26.000000,
        "points" : [
            vector(5.600000, -5.500000), vector(6.600000, -6.500000), vector(7.000000, -6.500000),
            vector(8.000000, -5.500000), vector(8.000000, 5.500000), vector(7.000000, 6.500000),
            vector(6.600000, 6.500000), vector(5.600000, 5.500000)
        ]
    },
    {
        "position" : 27.500000,
        "points" : [
            vector(6.300000, -5.500000), vector(7.000000, -6.500000), vector(7.300000, -6.500000),
            vector(8.000000, -5.500000), vector(8.000000, 5.500000), vector(7.300000, 6.500000),
            vector(7.000000, 6.500000), vector(6.300000, 5.500000)
        ]
    },
];


/*
 * Section contract.  A section is a map with a bare millimetre "position"
 * along the loft axis and 2D "points" in the section plane.  Point coordinates
 * are bare millimetres and are converted to lengths by THUMB_sketchSection.
 * The loft axis is described by a unit normal and an in-plane x direction:
 * local y = normal x xDirection.
 */
function THUMB_checkedSections(sections is array) returns array
{
    for (var i = 0; i < size(sections) - 1; i += 1)
    {
        if (sections[i].position >= sections[i + 1].position)
        {
            throw regenError("Loft sections must be strictly increasing along the loft axis.");
        }
    }
    return sections;
}

/* Greedy minimum-spacing filter: keep the first section, then each next section
 * only when it is at least THUMB_MIN_SECTION_SPACING_MM beyond the last kept
 * one.  The final section is always preserved; if fewer than two survive, fall
 * back to first + last. */
function THUMB_spacingFilter(sections is array) returns array
{
    if (size(sections) < 2)
    {
        return sections;
    }
    var kept = [sections[0]];
    for (var i = 1; i < size(sections); i += 1)
    {
        if (sections[i].position - kept[size(kept) - 1].position >= THUMB_MIN_SECTION_SPACING_MM)
        {
            kept = append(kept, sections[i]);
        }
    }
    if (kept[size(kept) - 1].position != sections[size(sections) - 1].position)
    {
        kept = append(kept, sections[size(sections) - 1]);
    }
    if (size(kept) < 2)
    {
        return [sections[0], sections[size(sections) - 1]];
    }
    return kept;
}

function THUMB_scaleSection(section is map, scale is number) returns map
{
    const points = section.points;
    const count = size(points);
    var centerU = 0;
    var centerV = 0;
    for (var i = 0; i < count; i += 1)
    {
        centerU += points[i][0];
        centerV += points[i][1];
    }
    centerU /= count;
    centerV /= count;
    var scaled = [];
    for (var i = 0; i < count; i += 1)
    {
        scaled = append(scaled, vector(centerU + (points[i][0] - centerU) * scale,
                centerV + (points[i][1] - centerV) * scale));
    }
    return { "position" : section.position, "points" : scaled };
}

function THUMB_sketchSection(context is Context, profileId is Id, offset is Vector,
        section is map, normal is Vector, xDirection is Vector) returns Sketch
{
    const origin = offset + normal * (section.position * millimeter);
    const profile = newSketchOnPlane(context, profileId, { "sketchPlane" : plane(origin, normal, xDirection) });
    const points = section.points;
    const count = size(points);
    for (var i = 0; i < count; i += 1)
    {
        const next = (i + 1 == count) ? 0 : i + 1;
        skLineSegment(profile, "segment" ~ i, {
                "start" : points[i] * millimeter, "end" : points[next] * millimeter
        });
    }
    skSolve(profile);
    return profile;
}

/* One opLoft over every normalized section; the profile sketches are deleted
 * afterwards.  A single multi-section loft avoids the coincident-face unions of
 * pairwise spans that Onshape rejects. */
function THUMB_loft(context is Context, loftId is Id, offset is Vector,
        sections is array, normal is Vector, xDirection is Vector) returns Id
{
    const checked = THUMB_spacingFilter(THUMB_checkedSections(sections));
    if (size(checked) < 2)
    {
        throw regenError("Loft requires at least two sections.");
    }
    var subqueries = [];
    var deleteQueries = [];
    for (var i = 0; i < size(checked); i += 1)
    {
        const profileId = loftId + ("section" ~ i);
        THUMB_sketchSection(context, profileId, offset, checked[i], normal, xDirection);
        subqueries = append(subqueries, qSketchRegion(profileId, true));
        deleteQueries = append(deleteQueries, qCreatedBy(profileId, EntityType.BODY));
    }
    const solidId = loftId + "loft";
    opLoft(context, solidId, {
            "profileSubqueries" : subqueries,
            "bodyType" : ToolBodyType.SOLID
    });
    opDeleteBodies(context, loftId + "deleteProfiles", {
            "entities" : qUnion(deleteQueries)
    });
    return solidId;
}

/* UNION is always tools-only; targets are valid only for SUBTRACTION. */
function THUMB_unionBodies(context is Context, unionId is Id, bodyIds is array)
{
    if (size(bodyIds) < 2)
    {
        return;
    }
    var tools = [];
    for (var i = 0; i < size(bodyIds); i += 1)
    {
        tools = append(tools, qCreatedBy(bodyIds[i], EntityType.BODY));
    }
    opBoolean(context, unionId + "boolean", {
            "tools" : qUnion(tools),
            "operationType" : BooleanOperationType.UNION
    });
}

function THUMB_subtractBodies(context is Context, cutId is Id, targetId is Id, toolIds is array)
{
    if (size(toolIds) == 0)
    {
        return;
    }
    var tools = [];
    for (var i = 0; i < size(toolIds); i += 1)
    {
        tools = append(tools, qCreatedBy(toolIds[i], EntityType.BODY));
    }
    opBoolean(context, cutId + "boolean", {
            "tools" : qUnion(tools),
            "targets" : qCreatedBy(targetId, EntityType.BODY),
            "operationType" : BooleanOperationType.SUBTRACTION
    });
}

annotation { "Feature Type Name" : "ORCA Thumb Metacarpal Body",
             "Feature Type Description" : "Measured R-T-AP-NoSensor v12 two-housing linkage: proximal clevis, connecting arm and tilted distal boss with articulation bores. Organic blends are measured-section loft simplifications." }
export const orcaThumbMetacarpalBody = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Distal boss diameter" }
        isLength(definition.bossDiameter, THUMB_BOSS_DIAMETER_BOUNDS);
        annotation { "Name" : "Offset X" }
        isLength(definition.offsetX, THUMB_OFFSET_BOUNDS);
        annotation { "Name" : "Offset Y" }
        isLength(definition.offsetY, THUMB_OFFSET_BOUNDS);
        annotation { "Name" : "Offset Z" }
        isLength(definition.offsetZ, THUMB_OFFSET_BOUNDS);
    }
    {
        if (definition.bossDiameter <= 0 * millimeter)
        {
            throw regenError("Distal boss diameter must be positive.", ["bossDiameter"]);
        }
        const offset = vector(definition.offsetX, definition.offsetY, definition.offsetZ);
        const bodyId = THUMB_loft(context, id + "body", offset,
                THUMB_METACARPAL_SECTIONS, X_DIRECTION, Y_DIRECTION);
        const verticalCavityId = THUMB_loft(context, id + "verticalCavity", offset,
                THUMB_METACARPAL_V_CAVITY, X_DIRECTION, Y_DIRECTION);
        const horizontalCavityId = THUMB_loft(context, id + "horizontalCavity", offset,
                THUMB_METACARPAL_H_CAVITY, X_DIRECTION, Y_DIRECTION);
        THUMB_subtractBodies(context, id + "housingCuts", bodyId,
                [verticalCavityId, horizontalCavityId]);

        const bossId = id + "distalBoss";
        const bossAxis = vector(0, 0.342, 0.9397);
        const bossCenter = offset + vector(30, 0, 0) * millimeter;
        const bossHalfLength = 10.5 * millimeter;
        fCylinder(context, bossId, {
                "bottomCenter" : bossCenter - bossAxis * bossHalfLength,
                "topCenter" : bossCenter + bossAxis * bossHalfLength,
                "radius" : definition.bossDiameter / 2
        });
        THUMB_unionBodies(context, id + "bossUnion", [bodyId, bossId]);
    });

annotation { "Feature Type Name" : "ORCA Thumb Trapezial Body",
             "Feature Type Description" : "Measured T-TP-Exp v52 hollow trapezial shell with tapered ends and a parameterized wall-controlled cavity. Organic blends are measured-section loft simplifications." }
export const orcaThumbTrapezialBody = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Wall thickness" }
        isLength(definition.wallThickness, THUMB_WALL_THICKNESS_BOUNDS);
        annotation { "Name" : "Offset X" }
        isLength(definition.offsetX, THUMB_OFFSET_BOUNDS);
        annotation { "Name" : "Offset Y" }
        isLength(definition.offsetY, THUMB_OFFSET_BOUNDS);
        annotation { "Name" : "Offset Z" }
        isLength(definition.offsetZ, THUMB_OFFSET_BOUNDS);
    }
    {
        if (definition.wallThickness < THUMB_WALL_THICKNESS_MIN_MM * millimeter)
        {
            throw regenError("Wall thickness must be at least 1.5 mm to keep the scaled cavity inside the outer loft.", ["wallThickness"]);
        }
        const offset = vector(definition.offsetX, definition.offsetY, definition.offsetZ);
        const bodyId = THUMB_loft(context, id + "body", offset,
                THUMB_TRAPEZIAL_SECTIONS, Z_DIRECTION, X_DIRECTION);
        const bottomStalkId = THUMB_loft(context, id + "bottomStalk", offset,
                THUMB_TRAPEZIAL_STALK_BOTTOM, Z_DIRECTION, X_DIRECTION);
        const topStalkId = THUMB_loft(context, id + "topStalk", offset,
                THUMB_TRAPEZIAL_STALK_TOP, Z_DIRECTION, X_DIRECTION);
        THUMB_unionBodies(context, id + "shellUnion", [bodyId, bottomStalkId, topStalkId]);

        const wallMM = definition.wallThickness / millimeter;
        const scale = THUMB_WALL_SCALE_REFERENCE / wallMM;
        var cavitySections = [];
        for (var i = 0; i < size(THUMB_TRAPEZIAL_CAVITY); i += 1)
        {
            cavitySections = append(cavitySections, THUMB_scaleSection(THUMB_TRAPEZIAL_CAVITY[i], scale));
        }
        const cavityId = THUMB_loft(context, id + "cavity", offset, cavitySections, Z_DIRECTION, X_DIRECTION);
        THUMB_subtractBodies(context, id + "hollow", bodyId, [cavityId]);
    });

annotation { "Feature Type Name" : "ORCA Thumb Distal Body",
             "Feature Type Description" : "Measured R-T-DP-NoSensor v19 curved distal link with base bearing,Parameterized pin and bearing bores, and measured R1.9 bosses. Organic blends are measured-section loft simplifications." }
export const orcaThumbDistalBody = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Tip pin bore" }
        isLength(definition.pinDiameter, THUMB_PIN_BORE_BOUNDS);
        annotation { "Name" : "Base bearing bore" }
        isLength(definition.bearingDiameter, THUMB_BEARING_BORE_BOUNDS);
        annotation { "Name" : "Offset X" }
        isLength(definition.offsetX, THUMB_OFFSET_BOUNDS);
        annotation { "Name" : "Offset Y" }
        isLength(definition.offsetY, THUMB_OFFSET_BOUNDS);
        annotation { "Name" : "Offset Z" }
        isLength(definition.offsetZ, THUMB_OFFSET_BOUNDS);
    }
    {
        if (definition.pinDiameter <= 0 * millimeter ||
                definition.bearingDiameter < THUMB_BEARING_BORE_MIN_MM * millimeter)
        {
            throw regenError("Pin bore must be positive and the bearing bore at least 4.2 mm to break through the base cleanly.", ["pinDiameter", "bearingDiameter"]);
        }
        const offset = vector(definition.offsetX, definition.offsetY, definition.offsetZ);
        const bodyId = THUMB_loft(context, id + "body", offset,
                THUMB_DISTAL_BODY_SECTIONS, Z_DIRECTION, X_DIRECTION);
        const bossPositiveId = id + "bossPositive";
        const bossNegativeId = id + "bossNegative";
        fCylinder(context, bossPositiveId, {
                "bottomCenter" : offset + vector(0, 4.35, 0) * millimeter,
                "topCenter" : offset + vector(0, 7.5, 0) * millimeter,
                "radius" : 1.9 * millimeter
        });
        fCylinder(context, bossNegativeId, {
                "bottomCenter" : offset + vector(0, -7.5, 0) * millimeter,
                "topCenter" : offset + vector(0, -4.35, 0) * millimeter,
                "radius" : 1.9 * millimeter
        });
        THUMB_unionBodies(context, id + "bossUnion", [bodyId, bossPositiveId, bossNegativeId]);

        const pinToolId = id + "pinTool";
        fCylinder(context, pinToolId, {
                "bottomCenter" : offset + vector(3.3809, -9, 7.2505) * millimeter,
                "topCenter" : offset + vector(3.3809, 9, 7.2505) * millimeter,
                "radius" : definition.pinDiameter / 2
        });
        const bearingToolId = id + "bearingTool";
        fCylinder(context, bearingToolId, {
                "bottomCenter" : offset + vector(6, -9, -6) * millimeter,
                "topCenter" : offset + vector(6, 9, -6) * millimeter,
                "radius" : definition.bearingDiameter / 2
        });
        THUMB_subtractBodies(context, id + "interfaceCuts", bodyId, [pinToolId, bearingToolId]);
    });

annotation { "Feature Type Name" : "ORCA Thumb Distal Skin",
             "Feature Type Description" : "Measured T-DP-Skin v24 hollow shell lofted through measured Z sections, with a wall-parameterized interior cavity and closed tip. The source is a thin organic hood; the model is a hollow ruled loft." }
export const orcaThumbDistalSkin = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Wall thickness" }
        isLength(definition.wallThickness, THUMB_WALL_THICKNESS_BOUNDS);
        annotation { "Name" : "Offset X" }
        isLength(definition.offsetX, THUMB_OFFSET_BOUNDS);
        annotation { "Name" : "Offset Y" }
        isLength(definition.offsetY, THUMB_OFFSET_BOUNDS);
        annotation { "Name" : "Offset Z" }
        isLength(definition.offsetZ, THUMB_OFFSET_BOUNDS);
    }
    {
        if (definition.wallThickness < THUMB_WALL_THICKNESS_MIN_MM * millimeter)
        {
            throw regenError("Wall thickness must be at least 1.5 mm to keep the scaled cavity inside the outer loft.", ["wallThickness"]);
        }
        const offset = vector(definition.offsetX, definition.offsetY, definition.offsetZ);
        const outerId = THUMB_loft(context, id + "outer", offset,
                THUMB_DISTAL_SKIN_SECTIONS, Z_DIRECTION, X_DIRECTION);
        const wallMM = definition.wallThickness / millimeter;
        const scale = THUMB_WALL_SCALE_REFERENCE / wallMM;
        var cavitySections = [];
        for (var i = 0; i < size(THUMB_DISTAL_SKIN_CAVITY); i += 1)
        {
            cavitySections = append(cavitySections, THUMB_scaleSection(THUMB_DISTAL_SKIN_CAVITY[i], scale));
        }
        const innerId = THUMB_loft(context, id + "inner", offset, cavitySections, Z_DIRECTION, X_DIRECTION);
        THUMB_subtractBodies(context, id + "hollow", outerId, [innerId]);
    });

/* TEMPORARY trapezial probes. */
function ORCA_probeOffsets2(definition is map) returns Vector
{
    return vector(definition.offsetX, definition.offsetY, definition.offsetZ);
}
annotation { "Feature Type Name" : "ORCA Trap Probe Body" }
export const orcaTrapProbeBody = defineFeature(function(context is Context, id is Id, definition is map)
    precondition { annotation { "Name" : "Offset X" } isLength(definition.offsetX, THUMB_OFFSET_BOUNDS); annotation { "Name" : "Offset Y" } isLength(definition.offsetY, THUMB_OFFSET_BOUNDS); annotation { "Name" : "Offset Z" } isLength(definition.offsetZ, THUMB_OFFSET_BOUNDS); }
    { THUMB_loft(context, id + "body", ORCA_probeOffsets2(definition), THUMB_TRAPEZIAL_SECTIONS, Z_DIRECTION, X_DIRECTION); });
annotation { "Feature Type Name" : "ORCA Trap Probe Bottom Stalk" }
export const orcaTrapProbeBottom = defineFeature(function(context is Context, id is Id, definition is map)
    precondition { annotation { "Name" : "Offset X" } isLength(definition.offsetX, THUMB_OFFSET_BOUNDS); annotation { "Name" : "Offset Y" } isLength(definition.offsetY, THUMB_OFFSET_BOUNDS); annotation { "Name" : "Offset Z" } isLength(definition.offsetZ, THUMB_OFFSET_BOUNDS); }
    { THUMB_loft(context, id + "bottom", ORCA_probeOffsets2(definition), THUMB_TRAPEZIAL_STALK_BOTTOM, Z_DIRECTION, X_DIRECTION); });
annotation { "Feature Type Name" : "ORCA Trap Probe Top Stalk" }
export const orcaTrapProbeTop = defineFeature(function(context is Context, id is Id, definition is map)
    precondition { annotation { "Name" : "Offset X" } isLength(definition.offsetX, THUMB_OFFSET_BOUNDS); annotation { "Name" : "Offset Y" } isLength(definition.offsetY, THUMB_OFFSET_BOUNDS); annotation { "Name" : "Offset Z" } isLength(definition.offsetZ, THUMB_OFFSET_BOUNDS); }
    { THUMB_loft(context, id + "top", ORCA_probeOffsets2(definition), THUMB_TRAPEZIAL_STALK_TOP, Z_DIRECTION, X_DIRECTION); });
annotation { "Feature Type Name" : "ORCA Trap Probe Cavity" }
export const orcaTrapProbeCavity = defineFeature(function(context is Context, id is Id, definition is map)
    precondition { annotation { "Name" : "Offset X" } isLength(definition.offsetX, THUMB_OFFSET_BOUNDS); annotation { "Name" : "Offset Y" } isLength(definition.offsetY, THUMB_OFFSET_BOUNDS); annotation { "Name" : "Offset Z" } isLength(definition.offsetZ, THUMB_OFFSET_BOUNDS); }
    { THUMB_loft(context, id + "cavity", ORCA_probeOffsets2(definition), THUMB_TRAPEZIAL_CAVITY, Z_DIRECTION, X_DIRECTION); });
