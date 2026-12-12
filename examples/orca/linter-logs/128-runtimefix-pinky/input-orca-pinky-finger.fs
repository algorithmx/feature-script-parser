FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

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
