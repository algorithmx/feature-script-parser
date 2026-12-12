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
    INDEX_extrude(context, solidId, offset, vector(0, y0, 0),
            -Y_DIRECTION, X_DIRECTION, Y_DIRECTION, points, y1 - y0);
}

function INDEX_extrudeXY(context is Context, solidId is Id, offset is Vector,
        z0 is ValueWithUnits, z1 is ValueWithUnits, points is array)
{
    INDEX_extrude(context, solidId, offset, vector(0, 0, z0),
            Z_DIRECTION, X_DIRECTION, Z_DIRECTION, points, z1 - z0);
}

function INDEX_extrudeYZ(context is Context, solidId is Id, offset is Vector,
        x0 is ValueWithUnits, x1 is ValueWithUnits, points is array)
{
    INDEX_extrude(context, solidId, offset, vector(x0, 0, 0),
            X_DIRECTION, Y_DIRECTION, X_DIRECTION, points, x1 - x0);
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
