FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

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
