FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// ========================================================================
// Batch 3 example 11 — example-11-t-section.fs
// ========================================================================
// Parametric T-section beam with independent stroke depths.
//
// The T cross-section is drawn in the world XY plane and each stroke is extruded
// along +Z by its own depth from the base plane z = 0. The horizontal crossbar is
// wide in X and thin in Y; the vertical web is thin in X and long in Y, centered on
// the crossbar's X mid-plane so the two boxes overlap. The two boxes are merged
// with one tools-only UNION. An optional end chamfer is applied to the free-end
// edges of each stroke before the union, and is skipped when it is tolerantly zero.

// Dialog bounds. The first unit entry sets the minimum, default and maximum; the
// later entries only override the default shown for that unit.
const CROSSBAR_WIDTH_BOUNDS =
{
    (millimeter) : [20, 80, 300],
    (inch) : 3.15
} as LengthBoundSpec;

const CROSSBAR_THICKNESS_BOUNDS =
{
    (millimeter) : [2, 10, 60],
    (inch) : 0.394
} as LengthBoundSpec;

const CROSSBAR_DEPTH_BOUNDS =
{
    (millimeter) : [10, 40, 200],
    (inch) : 1.57
} as LengthBoundSpec;

const WEB_LENGTH_BOUNDS =
{
    (millimeter) : [20, 60, 300],
    (inch) : 2.36
} as LengthBoundSpec;

const WEB_THICKNESS_BOUNDS =
{
    (millimeter) : [2, 8, 40],
    (inch) : 0.315
} as LengthBoundSpec;

const WEB_DEPTH_BOUNDS =
{
    (millimeter) : [10, 30, 200],
    (inch) : 1.18
} as LengthBoundSpec;

const END_CHAMFER_BOUNDS =
{
    (millimeter) : [0, 1, 5],
    (inch) : 0.0394
} as LengthBoundSpec;

annotation { "Feature Type Name" : "T-Section Beam",
        "Feature Type Description" : "T cross-section extruded along +Z with independent crossbar and web depths, plus an optional end chamfer." }
export const tSectionBeam = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Crossbar width" }
        isLength(definition.crossbarWidth, CROSSBAR_WIDTH_BOUNDS);

        annotation { "Name" : "Crossbar thickness" }
        isLength(definition.crossbarThickness, CROSSBAR_THICKNESS_BOUNDS);

        annotation { "Name" : "Crossbar depth" }
        isLength(definition.crossbarDepth, CROSSBAR_DEPTH_BOUNDS);

        annotation { "Name" : "Web length" }
        isLength(definition.webLength, WEB_LENGTH_BOUNDS);

        annotation { "Name" : "Web thickness" }
        isLength(definition.webThickness, WEB_THICKNESS_BOUNDS);

        annotation { "Name" : "Web depth" }
        isLength(definition.webDepth, WEB_DEPTH_BOUNDS);

        annotation { "Name" : "End chamfer" }
        isLength(definition.endChamfer, END_CHAMFER_BOUNDS);
    }
    {
        const crossbarWidth = definition.crossbarWidth;
        const crossbarThickness = definition.crossbarThickness;
        const crossbarDepth = definition.crossbarDepth;
        const webLength = definition.webLength;
        const webThickness = definition.webThickness;
        const webDepth = definition.webDepth;
        const endChamfer = definition.endChamfer;

        if (crossbarWidth <= 0 * millimeter || crossbarThickness <= 0 * millimeter || crossbarDepth <= 0 * millimeter)
        {
            throw regenError("Crossbar width, thickness and depth must be greater than zero.",
                    ["crossbarWidth", "crossbarThickness", "crossbarDepth"]);
        }
        if (webLength <= 0 * millimeter || webThickness <= 0 * millimeter || webDepth <= 0 * millimeter)
        {
            throw regenError("Web length, thickness and depth must be greater than zero.",
                    ["webLength", "webThickness", "webDepth"]);
        }
        if (webThickness > crossbarWidth)
        {
            throw regenError("Web thickness must not exceed the crossbar width.",
                    ["webThickness", "crossbarWidth"]);
        }
        if (endChamfer < 0 * millimeter)
        {
            throw regenError("End chamfer must not be negative.", ["endChamfer"]);
        }
        if (!tolerantEqualsZero(endChamfer))
        {
            if (endChamfer >= crossbarThickness / 2 || endChamfer >= crossbarDepth / 2)
            {
                throw regenError("End chamfer must be less than half the crossbar thickness and half the crossbar depth.",
                        ["endChamfer", "crossbarThickness", "crossbarDepth"]);
            }
            if (endChamfer >= webThickness / 2 || endChamfer >= webDepth / 2)
            {
                throw regenError("End chamfer must be less than half the web thickness and half the web depth.",
                        ["endChamfer", "webThickness", "webDepth"]);
            }
        }

        const halfCrossbarWidth = crossbarWidth / 2;
        const halfWebThickness = webThickness / 2;

        // Crossbar stroke: wide in X, thin in Y, sitting on the base plane z = 0.
        fCuboid(context, id + "crossbar", {
                "corner1" : vector(-halfCrossbarWidth, 0 * meter, 0 * meter),
                "corner2" : vector(halfCrossbarWidth, crossbarThickness, crossbarDepth)
        });

        // Web stroke: thin in X, long in Y, centered on the crossbar's X
        // mid-plane. Its top face lies on the crossbar's Y mid-plane, so the two
        // boxes overlap over the lower half of the crossbar.
        fCuboid(context, id + "web", {
                "corner1" : vector(-halfWebThickness, -webLength, 0 * meter),
                "corner2" : vector(halfWebThickness, crossbarThickness / 2, webDepth)
        });

        // Chamfer the free-end edges of each stroke while they are still
        // separate bodies, before the union.
        if (!tolerantEqualsZero(endChamfer))
        {
            const crossbarEndEdges = qUnion([
                    qCoincidesWithPlane(qCreatedBy(id + "crossbar", EntityType.EDGE),
                            plane(vector(halfCrossbarWidth, 0 * meter, 0 * meter), X_DIRECTION)),
                    qCoincidesWithPlane(qCreatedBy(id + "crossbar", EntityType.EDGE),
                            plane(vector(-halfCrossbarWidth, 0 * meter, 0 * meter), X_DIRECTION))
            ]);
            opChamfer(context, id + "crossbarChamfer", {
                    "entities" : crossbarEndEdges,
                    "chamferType" : ChamferType.EQUAL_OFFSETS,
                    "width" : endChamfer
            });

            const webEndEdges = qCoincidesWithPlane(qCreatedBy(id + "web", EntityType.EDGE),
                    plane(vector(0 * meter, -webLength, 0 * meter), Y_DIRECTION));
            opChamfer(context, id + "webChamfer", {
                    "entities" : webEndEdges,
                    "chamferType" : ChamferType.EQUAL_OFFSETS,
                    "width" : endChamfer
            });
        }

        // One tools-only union merges the two overlapping strokes into a new body.
        // No target is selected, so no pre-existing material is consumed. Do not
        // query qCreatedBy on the union id: a tools-only UNION keeps the identity
        // of the first tool in its query.
        opBoolean(context, id + "union", {
                "tools" : qUnion([
                        qCreatedBy(id + "crossbar", EntityType.BODY),
                        qCreatedBy(id + "web", EntityType.BODY)
                ]),
                "operationType" : BooleanOperationType.UNION
        });
    });

// ========================================================================
// Batch 3 example 12 — example-12-pi-section.fs
// ========================================================================
// Parametric Pi-section beam with independent stroke depths.
//
// The Pi cross-section is drawn in the world XY plane and each stroke is extruded
// along +Z by its own depth from the base plane z = 0. The horizontal crossbar is
// wide in X and thin in Y at the top of the letter; the two vertical legs are thin
// in X and long in Y, inset from the crossbar ends so the crossbar end faces stay
// free, and they overlap the crossbar over its full thickness. The three boxes are
// merged with one tools-only UNION, and an optional end chamfer is applied to the
// free ends of every stroke before the union.

// Dialog bounds. The first unit entry sets the minimum, default and maximum; the
// later entries only override the default shown for that unit.
const CROSSBAR_WIDTH_BOUNDS_EX12 = {
        (millimeter) : [20, 80, 300], (inch) : 3.15
} as LengthBoundSpec;
const CROSSBAR_THICKNESS_BOUNDS_EX12 = {
        (millimeter) : [2, 10, 60], (inch) : 0.394
} as LengthBoundSpec;
const CROSSBAR_DEPTH_BOUNDS_EX12 = {
        (millimeter) : [10, 40, 200], (inch) : 1.57
} as LengthBoundSpec;
const LEG_THICKNESS_BOUNDS = {
        (millimeter) : [2, 8, 40], (inch) : 0.315
} as LengthBoundSpec;
const LEG_LENGTH_BOUNDS = {
        (millimeter) : [20, 60, 300], (inch) : 2.36
} as LengthBoundSpec;
const INNER_GAP_BOUNDS = {
        (millimeter) : [5, 56, 300], (inch) : 2.2
} as LengthBoundSpec;
const LEFT_LEG_DEPTH_BOUNDS = {
        (millimeter) : [10, 30, 200], (inch) : 1.18
} as LengthBoundSpec;
const RIGHT_LEG_DEPTH_BOUNDS = {
        (millimeter) : [10, 20, 200], (inch) : 0.787
} as LengthBoundSpec;
const END_CHAMFER_BOUNDS_EX12 = {
        (millimeter) : [0, 1, 5], (inch) : 0.0394
} as LengthBoundSpec;

annotation { "Feature Type Name" : "Pi-Section Beam",
        "Feature Type Description" : "Pi cross-section extruded along +Z with independent crossbar and leg depths, plus an optional end chamfer." }
export const piSectionBeam = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Crossbar width" }
        isLength(definition.crossbarWidth, CROSSBAR_WIDTH_BOUNDS_EX12);

        annotation { "Name" : "Crossbar thickness" }
        isLength(definition.crossbarThickness, CROSSBAR_THICKNESS_BOUNDS_EX12);

        annotation { "Name" : "Crossbar depth" }
        isLength(definition.crossbarDepth, CROSSBAR_DEPTH_BOUNDS_EX12);

        annotation { "Name" : "Leg thickness" }
        isLength(definition.legThickness, LEG_THICKNESS_BOUNDS);

        annotation { "Name" : "Leg length" }
        isLength(definition.legLength, LEG_LENGTH_BOUNDS);

        annotation { "Name" : "Inner gap" }
        isLength(definition.innerGap, INNER_GAP_BOUNDS);

        annotation { "Name" : "Left leg depth" }
        isLength(definition.leftLegDepth, LEFT_LEG_DEPTH_BOUNDS);

        annotation { "Name" : "Right leg depth" }
        isLength(definition.rightLegDepth, RIGHT_LEG_DEPTH_BOUNDS);

        annotation { "Name" : "End chamfer" }
        isLength(definition.endChamfer, END_CHAMFER_BOUNDS_EX12);
    }
    {
        const crossbarWidth = definition.crossbarWidth;
        const crossbarThickness = definition.crossbarThickness;
        const crossbarDepth = definition.crossbarDepth;
        const legThickness = definition.legThickness;
        const legLength = definition.legLength;
        const innerGap = definition.innerGap;
        const leftLegDepth = definition.leftLegDepth;
        const rightLegDepth = definition.rightLegDepth;
        const endChamfer = definition.endChamfer;

        if (crossbarWidth <= 0 * millimeter || crossbarThickness <= 0 * millimeter || crossbarDepth <= 0 * millimeter)
        {
            throw regenError("Crossbar width, thickness and depth must be greater than zero.",
                    ["crossbarWidth", "crossbarThickness", "crossbarDepth"]);
        }
        if (legThickness <= 0 * millimeter || legLength <= 0 * millimeter || innerGap <= 0 * millimeter)
        {
            throw regenError("Leg thickness, leg length and inner gap must be greater than zero.",
                    ["legThickness", "legLength", "innerGap"]);
        }
        if (leftLegDepth <= 0 * millimeter || rightLegDepth <= 0 * millimeter)
        {
            throw regenError("Left and right leg depths must be greater than zero.",
                    ["leftLegDepth", "rightLegDepth"]);
        }
        if (endChamfer < 0 * millimeter)
        {
            throw regenError("End chamfer must not be negative.", ["endChamfer"]);
        }

        const halfWidth = crossbarWidth / 2;
        const halfGap = innerGap / 2;
        const endOverhang = halfWidth - halfGap - legThickness;

        // The legs are inset from the crossbar ends by `endOverhang` on each side,
        // which keeps the crossbar end faces free for the chamfer and leaves the
        // clear inner gap between the legs.
        if (endOverhang <= 0 * millimeter)
        {
            throw regenError("The legs must fit inside the crossbar width with a positive end margin.",
                    ["crossbarWidth", "innerGap", "legThickness"]);
        }
        if (legLength <= crossbarThickness)
        {
            throw regenError("Leg length must exceed the crossbar thickness so the legs protrude below the crossbar.",
                    ["legLength", "crossbarThickness"]);
        }
        if (!tolerantEqualsZero(endChamfer))
        {
            if (endChamfer >= endOverhang)
            {
                throw regenError("End chamfer must be smaller than the crossbar end overhang.",
                        ["endChamfer", "crossbarWidth", "innerGap", "legThickness"]);
            }
            if (endChamfer >= crossbarThickness / 2 || endChamfer >= crossbarDepth / 2)
            {
                throw regenError("End chamfer must be less than half the crossbar thickness and half the crossbar depth.",
                        ["endChamfer", "crossbarThickness", "crossbarDepth"]);
            }
            if (endChamfer >= legThickness / 2 || endChamfer >= leftLegDepth / 2 || endChamfer >= rightLegDepth / 2)
            {
                throw regenError("End chamfer must be less than half the leg thickness and half each leg depth.",
                        ["endChamfer", "legThickness", "leftLegDepth", "rightLegDepth"]);
            }
            if (endChamfer >= legLength)
            {
                throw regenError("End chamfer must be smaller than the leg length.",
                        ["endChamfer", "legLength"]);
            }
        }

        // Crossbar stroke: wide in X, thin in Y, sitting on the base plane z = 0.
        fCuboid(context, id + "crossbar", {
                "corner1" : vector(-halfWidth, 0 * meter, 0 * meter),
                "corner2" : vector(halfWidth, crossbarThickness, crossbarDepth)
        });

        // Leg strokes: thin in X, long in Y, tops flush with the crossbar top face
        // so they overlap the crossbar over its full thickness. Each leg carries
        // its own depth, which is the point of the example.
        fCuboid(context, id + "leftLeg", {
                "corner1" : vector(-halfGap - legThickness, crossbarThickness - legLength, 0 * meter),
                "corner2" : vector(-halfGap, crossbarThickness, leftLegDepth)
        });
        fCuboid(context, id + "rightLeg", {
                "corner1" : vector(halfGap, crossbarThickness - legLength, 0 * meter),
                "corner2" : vector(halfGap + legThickness, crossbarThickness, rightLegDepth)
        });

        // Chamfer the free-end edges of each stroke while they are still separate
        // bodies, before the union. The crossbar end faces at X = +/- halfWidth and
        // the leg bottom faces at Y = crossbarThickness - legLength are the free
        // ends; the leg tops are buried in the crossbar.
        if (!tolerantEqualsZero(endChamfer))
        {
            const crossbarEndEdges = qUnion([
                    qCoincidesWithPlane(qCreatedBy(id + "crossbar", EntityType.EDGE),
                            plane(vector(halfWidth, 0 * meter, 0 * meter), X_DIRECTION)),
                    qCoincidesWithPlane(qCreatedBy(id + "crossbar", EntityType.EDGE),
                            plane(vector(-halfWidth, 0 * meter, 0 * meter), X_DIRECTION))
            ]);
            opChamfer(context, id + "crossbarChamfer", {
                    "entities" : crossbarEndEdges,
                    "chamferType" : ChamferType.EQUAL_OFFSETS,
                    "width" : endChamfer
            });

            const legBottomPlane = plane(vector(0 * meter, crossbarThickness - legLength, 0 * meter), Y_DIRECTION);
            opChamfer(context, id + "leftLegChamfer", {
                    "entities" : qCoincidesWithPlane(qCreatedBy(id + "leftLeg", EntityType.EDGE), legBottomPlane),
                    "chamferType" : ChamferType.EQUAL_OFFSETS,
                    "width" : endChamfer
            });
            opChamfer(context, id + "rightLegChamfer", {
                    "entities" : qCoincidesWithPlane(qCreatedBy(id + "rightLeg", EntityType.EDGE), legBottomPlane),
                    "chamferType" : ChamferType.EQUAL_OFFSETS,
                    "width" : endChamfer
            });
        }

        // One tools-only union merges the three overlapping strokes into a new body.
        // No target is selected, so no pre-existing material is consumed. Do not
        // query qCreatedBy on the union id: a tools-only UNION keeps the identity
        // of the first tool in its query.
        opBoolean(context, id + "union", {
                "tools" : qUnion([
                        qCreatedBy(id + "crossbar", EntityType.BODY),
                        qCreatedBy(id + "leftLeg", EntityType.BODY),
                        qCreatedBy(id + "rightLeg", EntityType.BODY)
                ]),
                "operationType" : BooleanOperationType.UNION
        });
    });

// ========================================================================
// Batch 3 example 13 — example-13-pi3-comb-section.fs
// ========================================================================
/*
 * Parametric Pi comb section (one crossbar plus three webs). The cross-section
 * lives in the world XY plane: a horizontal crossbar, wide in X and thin in Y,
 * and three vertical webs, thin in X and long in Y, overlapping it like a
 * capital Pi with a third leg. Every stroke is extruded along +Z from the base
 * plane z = 0 by its own depth, so the four depths are independent. The free
 * ends of the strokes are chamfered before a single tools-only boolean UNION
 * merges the four boxes into one comb-shaped body.
 */

const CROSSBAR_WIDTH_BOUNDS_EX13 =
    { (millimeter) : [40, 120, 400], (inch) : 4.72 } as LengthBoundSpec;
const CROSSBAR_THICKNESS_BOUNDS_EX13 =
    { (millimeter) : [4, 12, 60], (inch) : 0.47 } as LengthBoundSpec;
const CROSSBAR_DEPTH_BOUNDS_EX13 =
    { (millimeter) : [4, 20, 200], (inch) : 0.79 } as LengthBoundSpec;
const WEB_THICKNESS_BOUNDS_EX13 =
    { (millimeter) : [2, 8, 40], (inch) : 0.31 } as LengthBoundSpec;
const WEB_LENGTH_BOUNDS_EX13 =
    { (millimeter) : [10, 60, 300], (inch) : 2.36 } as LengthBoundSpec;
const WEB_GAP_BOUNDS =
    { (millimeter) : [2, 24, 150], (inch) : 0.94 } as LengthBoundSpec;
const WEB1_DEPTH_BOUNDS =
    { (millimeter) : [2, 30, 200], (inch) : 1.18 } as LengthBoundSpec;
const WEB2_DEPTH_BOUNDS =
    { (millimeter) : [2, 45, 200], (inch) : 1.77 } as LengthBoundSpec;
const WEB3_DEPTH_BOUNDS =
    { (millimeter) : [2, 25, 200], (inch) : 0.98 } as LengthBoundSpec;
const END_CHAMFER_BOUNDS_EX13 =
    { (millimeter) : [0, 1, 10], (inch) : 0.04 } as LengthBoundSpec;

/* Chamfers at or below this are treated as zero and no chamfer is applied. */
const END_CHAMFER_SKIP = 1e-5 * meter;

/*
 * Corner map for a stroke that runs along +Y, is centred on `xCenter` in X,
 * starts at `yStart`, ends at `yEnd`, and is extruded from z = 0 by `depth`.
 */
function strokeCorners(xCenter is ValueWithUnits, xWidth is ValueWithUnits, yStart is ValueWithUnits,
                       yEnd is ValueWithUnits, depth is ValueWithUnits) returns map
{
    return {
        "corner1" : vector(xCenter - xWidth / 2, yStart, 0 * meter),
        "corner2" : vector(xCenter + xWidth / 2, yEnd, depth)
    };
}

annotation { "Feature Type Name" : "Pi Comb Section",
             "Feature Type Description" : "A horizontal crossbar and three vertical webs, each extruded to its own depth and fused into one comb-shaped body." }
export const pi3CombSection = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Crossbar width" }
        isLength(definition.crossbarWidth, CROSSBAR_WIDTH_BOUNDS_EX13);
        annotation { "Name" : "Crossbar thickness" }
        isLength(definition.crossbarThickness, CROSSBAR_THICKNESS_BOUNDS_EX13);
        annotation { "Name" : "Crossbar depth" }
        isLength(definition.crossbarDepth, CROSSBAR_DEPTH_BOUNDS_EX13);
        annotation { "Name" : "Web thickness" }
        isLength(definition.webThickness, WEB_THICKNESS_BOUNDS_EX13);
        annotation { "Name" : "Web length" }
        isLength(definition.webLength, WEB_LENGTH_BOUNDS_EX13);
        annotation { "Name" : "Web gap" }
        isLength(definition.webGap, WEB_GAP_BOUNDS);
        annotation { "Name" : "Web 1 depth" }
        isLength(definition.depthWeb1, WEB1_DEPTH_BOUNDS);
        annotation { "Name" : "Web 2 depth" }
        isLength(definition.depthWeb2, WEB2_DEPTH_BOUNDS);
        annotation { "Name" : "Web 3 depth" }
        isLength(definition.depthWeb3, WEB3_DEPTH_BOUNDS);
        annotation { "Name" : "End chamfer" }
        isLength(definition.endChamfer, END_CHAMFER_BOUNDS_EX13);
    }
    {
        const crossbarWidth = definition.crossbarWidth;
        const crossbarThickness = definition.crossbarThickness;
        const crossbarDepth = definition.crossbarDepth;
        const webThickness = definition.webThickness;
        const webLength = definition.webLength;
        const webGap = definition.webGap;
        const depthWeb1 = definition.depthWeb1;
        const depthWeb2 = definition.depthWeb2;
        const depthWeb3 = definition.depthWeb3;
        const endChamfer = definition.endChamfer;

        if (crossbarWidth <= 0 * meter || crossbarThickness <= 0 * meter ||
            crossbarDepth <= 0 * meter || webThickness <= 0 * meter ||
            webLength <= 0 * meter || webGap <= 0 * meter ||
            depthWeb1 <= 0 * meter || depthWeb2 <= 0 * meter || depthWeb3 <= 0 * meter)
        {
            throw regenError("All stroke dimensions and depths must be greater than zero.",
                    ["crossbarWidth", "crossbarThickness", "crossbarDepth", "webThickness",
                     "webLength", "webGap", "depthWeb1", "depthWeb2", "depthWeb3"]);
        }
        if (endChamfer < 0 * meter)
        {
            throw regenError("End chamfer cannot be negative.", ["endChamfer"]);
        }

        // The three webs must fit across the crossbar with a positive margin left
        // over on each side.
        const totalWebSpan = 3 * webThickness + 2 * webGap;
        if (crossbarWidth <= totalWebSpan)
        {
            throw regenError("Crossbar width must exceed the total web span (3 * webThickness + 2 * webGap) so the webs fit with margin.",
                    ["crossbarWidth", "webThickness", "webGap"]);
        }

        // A chamfer wraps all four edges of a free-end face, so it must leave flat
        // material on both sides of every such face.
        const chamferLimit = min([crossbarThickness, crossbarDepth, webThickness,
                                  depthWeb1, depthWeb2, depthWeb3]) / 2;
        if (endChamfer >= chamferLimit)
        {
            throw regenError("End chamfer must be less than half the smallest stroke-end dimension so it fits every free end.",
                    ["endChamfer", "crossbarThickness", "crossbarDepth", "webThickness",
                     "depthWeb1", "depthWeb2", "depthWeb3"]);
        }

        const remainingTransform = getRemainderPatternTransform(context, { "references" : qNothing() });

        // Evenly spaced webs: equal end margins, and `webGap` of clear space
        // between neighbouring webs. The middle web lands on x = 0.
        const webPitch = webThickness + webGap;
        const endMargin = (crossbarWidth - totalWebSpan) / 2;
        const web1X = -crossbarWidth / 2 + endMargin + webThickness / 2;
        const web2X = web1X + webPitch;
        const web3X = web2X + webPitch;

        // Crossbar: wide in X, thin in Y, extruded by its own depth.
        const crossbarId = id + "crossbar";
        fCuboid(context, crossbarId,
                strokeCorners(0 * meter, crossbarWidth, 0 * meter, crossbarThickness, crossbarDepth));

        // Three webs: thin in X, long in Y, each with its own depth.
        const web1Id = id + "web1";
        fCuboid(context, web1Id,
                strokeCorners(web1X, webThickness, 0 * meter, webLength, depthWeb1));
        const web2Id = id + "web2";
        fCuboid(context, web2Id,
                strokeCorners(web2X, webThickness, 0 * meter, webLength, depthWeb2));
        const web3Id = id + "web3";
        fCuboid(context, web3Id,
                strokeCorners(web3X, webThickness, 0 * meter, webLength, depthWeb3));

        // Chamfer the free ends before the union: both X ends of the crossbar and
        // the top (y = webLength) end of each web. The buried bottom ends are left
        // square because they are fused into the crossbar.
        if (endChamfer >= END_CHAMFER_SKIP)
        {
            const crossbarEndPlanes = [
                plane(vector(crossbarWidth / 2, 0 * meter, 0 * meter), X_DIRECTION),
                plane(vector(-crossbarWidth / 2, 0 * meter, 0 * meter), X_DIRECTION)
            ];
            opChamfer(context, id + "chamferCrossbar", {
                    "entities" : qUnion([
                            qCoincidesWithPlane(qCreatedBy(crossbarId, EntityType.EDGE), crossbarEndPlanes[0]),
                            qCoincidesWithPlane(qCreatedBy(crossbarId, EntityType.EDGE), crossbarEndPlanes[1])
                    ]),
                    "chamferType" : ChamferType.EQUAL_OFFSETS,
                    "width" : endChamfer
            });

            const web1TopPlane = plane(vector(web1X, webLength, 0 * meter), Y_DIRECTION);
            opChamfer(context, id + "chamferWeb1", {
                    "entities" : qCoincidesWithPlane(qCreatedBy(web1Id, EntityType.EDGE), web1TopPlane),
                    "chamferType" : ChamferType.EQUAL_OFFSETS,
                    "width" : endChamfer
            });

            const web2TopPlane = plane(vector(web2X, webLength, 0 * meter), Y_DIRECTION);
            opChamfer(context, id + "chamferWeb2", {
                    "entities" : qCoincidesWithPlane(qCreatedBy(web2Id, EntityType.EDGE), web2TopPlane),
                    "chamferType" : ChamferType.EQUAL_OFFSETS,
                    "width" : endChamfer
            });

            const web3TopPlane = plane(vector(web3X, webLength, 0 * meter), Y_DIRECTION);
            opChamfer(context, id + "chamferWeb3", {
                    "entities" : qCoincidesWithPlane(qCreatedBy(web3Id, EntityType.EDGE), web3TopPlane),
                    "chamferType" : ChamferType.EQUAL_OFFSETS,
                    "width" : endChamfer
            });
        }

        // One tools-only UNION merges the four strokes. The webs overlap the
        // crossbar in volume, so the result is a single connected body.
        opBoolean(context, id + "union", {
                "tools" : qUnion([
                        qCreatedBy(crossbarId, EntityType.BODY),
                        qCreatedBy(web1Id, EntityType.BODY),
                        qCreatedBy(web2Id, EntityType.BODY),
                        qCreatedBy(web3Id, EntityType.BODY)
                ]),
                "operationType" : BooleanOperationType.UNION
        });

        transformResultIfNecessary(context, id, remainingTransform);
    });

// ========================================================================
// Batch 3 example 14 — example-14-h-section.fs
// ========================================================================
// Parametric H-section beam with independent stroke depths.
//
// The H cross-section is drawn in the world XY plane and each stroke is extruded
// along +Z by its own depth from the base plane z = 0. Two upright strokes (long
// in Y, thin in X) stand at the left and right extremes; one crossbar stroke (long
// in X, thin in Y) is centered on `crossbarPosition` and spans the full distance
// between the uprights' outer faces. The three boxes are merged with one tools-only
// UNION. An optional end chamfer on the uprights' free ends is skipped when zero.

// Dialog bounds. The first unit entry sets the minimum, default and maximum.
const OVERALL_HEIGHT_BOUNDS =
{
    (millimeter) : [20, 100, 400],
    (inch) : 4
} as LengthBoundSpec;
const UPRIGHT_THICKNESS_BOUNDS =
{
    (millimeter) : [1, 10, 60],
    (inch) : 0.4
} as LengthBoundSpec;
const LEFT_UPRIGHT_DEPTH_BOUNDS =
{
    (millimeter) : [5, 60, 200],
    (inch) : 2.4
} as LengthBoundSpec;
const RIGHT_UPRIGHT_DEPTH_BOUNDS =
{
    (millimeter) : [5, 80, 200],
    (inch) : 3.15
} as LengthBoundSpec;
const CROSSBAR_WIDTH_BOUNDS_EX14 =
{
    (millimeter) : [30, 120, 400],
    (inch) : 5
} as LengthBoundSpec;
const CROSSBAR_THICKNESS_BOUNDS_EX14 =
{
    (millimeter) : [2, 8, 60],
    (inch) : 0.3
} as LengthBoundSpec;
const CROSSBAR_POSITION_BOUNDS =
{
    (millimeter) : [-150, 0, 150],
    (inch) : 0
} as LengthBoundSpec;
const CROSSBAR_DEPTH_BOUNDS_EX14 =
{
    (millimeter) : [5, 40, 200],
    (inch) : 1.6
} as LengthBoundSpec;
const END_CHAMFER_BOUNDS_EX14 =
{
    (millimeter) : [0, 1, 5],
    (inch) : 0.04
} as LengthBoundSpec;

annotation { "Feature Type Name" : "H-Section Beam",
        "Feature Type Description" : "H cross-section extruded along +Z with independent upright and crossbar depths, plus an optional end chamfer." }
export const hSectionBeam = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Overall height" }
        isLength(definition.overallHeight, OVERALL_HEIGHT_BOUNDS);

        annotation { "Name" : "Upright thickness" }
        isLength(definition.uprightThickness, UPRIGHT_THICKNESS_BOUNDS);

        annotation { "Name" : "Left upright depth" }
        isLength(definition.leftUprightDepth, LEFT_UPRIGHT_DEPTH_BOUNDS);

        annotation { "Name" : "Right upright depth" }
        isLength(definition.rightUprightDepth, RIGHT_UPRIGHT_DEPTH_BOUNDS);

        annotation { "Name" : "Crossbar width" }
        isLength(definition.crossbarWidth, CROSSBAR_WIDTH_BOUNDS_EX14);

        annotation { "Name" : "Crossbar thickness" }
        isLength(definition.crossbarThickness, CROSSBAR_THICKNESS_BOUNDS_EX14);

        annotation { "Name" : "Crossbar position" }
        isLength(definition.crossbarPosition, CROSSBAR_POSITION_BOUNDS);

        annotation { "Name" : "Crossbar depth" }
        isLength(definition.crossbarDepth, CROSSBAR_DEPTH_BOUNDS_EX14);

        annotation { "Name" : "End chamfer" }
        isLength(definition.endChamfer, END_CHAMFER_BOUNDS_EX14);
    }
    {
        const overallHeight = definition.overallHeight;
        const uprightThickness = definition.uprightThickness;
        const leftUprightDepth = definition.leftUprightDepth;
        const rightUprightDepth = definition.rightUprightDepth;
        const crossbarWidth = definition.crossbarWidth;
        const crossbarThickness = definition.crossbarThickness;
        const crossbarPosition = definition.crossbarPosition;
        const crossbarDepth = definition.crossbarDepth;
        const endChamfer = definition.endChamfer;

        if (overallHeight <= 0 * millimeter)
        {
            throw regenError("Overall height must be greater than zero.", ["overallHeight"]);
        }
        if (uprightThickness <= 0 * millimeter)
        {
            throw regenError("Upright thickness must be greater than zero.", ["uprightThickness"]);
        }
        if (leftUprightDepth <= 0 * millimeter)
        {
            throw regenError("Left upright depth must be greater than zero.", ["leftUprightDepth"]);
        }
        if (rightUprightDepth <= 0 * millimeter)
        {
            throw regenError("Right upright depth must be greater than zero.", ["rightUprightDepth"]);
        }
        if (crossbarWidth <= 0 * millimeter || crossbarThickness <= 0 * millimeter || crossbarDepth <= 0 * millimeter)
        {
            throw regenError("Crossbar width, thickness and depth must be greater than zero.",
                    ["crossbarWidth", "crossbarThickness", "crossbarDepth"]);
        }
        if (crossbarWidth <= 2 * uprightThickness)
        {
            throw regenError("Crossbar width must be greater than twice the upright thickness so a gap remains between the uprights.",
                    ["crossbarWidth", "uprightThickness"]);
        }
        if (crossbarPosition - crossbarThickness / 2 <= -overallHeight / 2 ||
            crossbarPosition + crossbarThickness / 2 >= overallHeight / 2)
        {
            throw regenError("Crossbar must stay inside the uprights' Y range with margin.",
                    ["crossbarPosition", "crossbarThickness", "overallHeight"]);
        }
        if (endChamfer < 0 * millimeter)
        {
            throw regenError("End chamfer must not be negative.", ["endChamfer"]);
        }
        if (!tolerantEqualsZero(endChamfer))
        {
            if (endChamfer >= uprightThickness / 2 || endChamfer >= leftUprightDepth / 2 || endChamfer >= rightUprightDepth / 2)
            {
                throw regenError("End chamfer must be less than half the upright thickness and half each upright depth.",
                        ["endChamfer", "uprightThickness", "leftUprightDepth", "rightUprightDepth"]);
            }
        }

        const halfHeight = overallHeight / 2;
        const halfWidth = crossbarWidth / 2;
        const leftOuterX = -halfWidth;
        const leftInnerX = -halfWidth + uprightThickness;
        const rightInnerX = halfWidth - uprightThickness;
        const rightOuterX = halfWidth;

        // Left upright stroke: thin in X, long in Y, extruded along +Z by its own depth.
        fCuboid(context, id + "leftUpright", {
                "corner1" : vector(leftOuterX, -halfHeight, 0 * meter),
                "corner2" : vector(leftInnerX, halfHeight, leftUprightDepth)
        });

        // Right upright stroke: independent depth, same Y extent.
        fCuboid(context, id + "rightUpright", {
                "corner1" : vector(rightInnerX, -halfHeight, 0 * meter),
                "corner2" : vector(rightOuterX, halfHeight, rightUprightDepth)
        });

        // Crossbar stroke: long in X, thin in Y, centered on crossbarPosition.
        fCuboid(context, id + "crossbar", {
                "corner1" : vector(leftOuterX, crossbarPosition - crossbarThickness / 2, 0 * meter),
                "corner2" : vector(rightOuterX, crossbarPosition + crossbarThickness / 2, crossbarDepth)
        });

        // Chamfer the free-end edges of each upright before the union. Both Y ends
        // of each upright are free; the crossbar's X ends are fused to the uprights.
        if (!tolerantEqualsZero(endChamfer))
        {
            const negativeYPlane = plane(vector(0 * meter, -halfHeight, 0 * meter), Y_DIRECTION);
            const positiveYPlane = plane(vector(0 * meter, halfHeight, 0 * meter), Y_DIRECTION);

            opChamfer(context, id + "leftUprightChamfer", {
                    "entities" : qUnion([
                            qCoincidesWithPlane(qCreatedBy(id + "leftUpright", EntityType.EDGE), negativeYPlane),
                            qCoincidesWithPlane(qCreatedBy(id + "leftUpright", EntityType.EDGE), positiveYPlane)
                    ]),
                    "chamferType" : ChamferType.EQUAL_OFFSETS,
                    "width" : endChamfer
            });

            opChamfer(context, id + "rightUprightChamfer", {
                    "entities" : qUnion([
                            qCoincidesWithPlane(qCreatedBy(id + "rightUpright", EntityType.EDGE), negativeYPlane),
                            qCoincidesWithPlane(qCreatedBy(id + "rightUpright", EntityType.EDGE), positiveYPlane)
                    ]),
                    "chamferType" : ChamferType.EQUAL_OFFSETS,
                    "width" : endChamfer
            });
        }

        // One tools-only union merges the three overlapping strokes into a new body.
        // No target is selected, so no pre-existing material is consumed. A tools-only
        // UNION keeps the first tool's identity, so never query qCreatedBy on the union id.
        opBoolean(context, id + "union", {
                "tools" : qUnion([
                        qCreatedBy(id + "leftUpright", EntityType.BODY),
                        qCreatedBy(id + "rightUpright", EntityType.BODY),
                        qCreatedBy(id + "crossbar", EntityType.BODY)
                ]),
                "operationType" : BooleanOperationType.UNION
        });
    });

// ========================================================================
// Batch 3 example 15 — example-15-ladder-section.fs
// ========================================================================
/*
 * Parametric ladder section.
 *
 * The cross-section is drawn in the world XY plane and every stroke is extruded
 * along +Z from the base plane z = 0 by its own depth. Two vertical rails run
 * the full rail height along Y; `rungCount` horizontal rungs span between them
 * along X and are distributed evenly along Y. Rail depth and rung depth are
 * independent, which is the point of the example. The strokes are chamfered at
 * their end faces (optional) and fused with one tools-only union.
 */

const LADDER_RAIL_HEIGHT_BOUNDS = {
        (meter) : [0.04, 0.2, 0.6],
        (millimeter) : 200,
        (inch) : 8
} as LengthBoundSpec;

const LADDER_RAIL_THICKNESS_BOUNDS = {
        (meter) : [0.002, 0.01, 0.04],
        (millimeter) : 10,
        (inch) : 0.4
} as LengthBoundSpec;

const LADDER_RAIL_DEPTH_BOUNDS = {
        (meter) : [0.002, 0.02, 0.1],
        (millimeter) : 20,
        (inch) : 0.8
} as LengthBoundSpec;

const LADDER_RUNG_THICKNESS_BOUNDS = {
        (meter) : [0.002, 0.008, 0.03],
        (millimeter) : 8,
        (inch) : 0.3
} as LengthBoundSpec;

const LADDER_RUNG_DEPTH_BOUNDS = {
        (meter) : [0.002, 0.012, 0.08],
        (millimeter) : 12,
        (inch) : 0.5
} as LengthBoundSpec;

const LADDER_RUNG_COUNT_BOUNDS = {
        (unitless) : [1, 5, 20]
} as IntegerBoundSpec;

const LADDER_RUNG_INSET_BOUNDS = {
        (meter) : [0.005, 0.015, 0.1],
        (millimeter) : 15,
        (inch) : 0.6
} as LengthBoundSpec;

const LADDER_END_CHAMFER_BOUNDS = {
        (meter) : [0, 0.001, 0.005],
        (millimeter) : 1,
        (inch) : 0.04
} as LengthBoundSpec;

annotation { "Feature Type Name" : "Ladder Section",
             "Feature Type Description" : "Two vertical rails joined by evenly spaced horizontal rungs, each stroke extruded by its own depth and fused into one body." }
export const ladderSection = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Rail height" }
        isLength(definition.railHeight, LADDER_RAIL_HEIGHT_BOUNDS);

        annotation { "Name" : "Rail thickness" }
        isLength(definition.railThickness, LADDER_RAIL_THICKNESS_BOUNDS);

        annotation { "Name" : "Rail depth" }
        isLength(definition.railDepth, LADDER_RAIL_DEPTH_BOUNDS);

        annotation { "Name" : "Rung thickness" }
        isLength(definition.rungThickness, LADDER_RUNG_THICKNESS_BOUNDS);

        annotation { "Name" : "Rung depth" }
        isLength(definition.rungDepth, LADDER_RUNG_DEPTH_BOUNDS);

        annotation { "Name" : "Rung count" }
        isInteger(definition.rungCount, LADDER_RUNG_COUNT_BOUNDS);

        annotation { "Name" : "Rung inset" }
        isLength(definition.rungInset, LADDER_RUNG_INSET_BOUNDS);

        annotation { "Name" : "End chamfer" }
        isLength(definition.endChamfer, LADDER_END_CHAMFER_BOUNDS);
    }
    {
        const railHeight = definition.railHeight;
        const railThickness = definition.railThickness;
        const railDepth = definition.railDepth;
        const rungThickness = definition.rungThickness;
        const rungDepth = definition.rungDepth;
        const rungCount = definition.rungCount;
        const rungInset = definition.rungInset;
        const endChamfer = definition.endChamfer;
        if (railHeight <= 0 * meter)
        {
            throw regenError("Rail height must be greater than zero.", ["railHeight"]);
        }
        if (railThickness <= 0 * meter)
        {
            throw regenError("Rail thickness must be greater than zero.", ["railThickness"]);
        }
        if (railDepth <= 0 * meter)
        {
            throw regenError("Rail depth must be greater than zero.", ["railDepth"]);
        }
        if (rungThickness <= 0 * meter)
        {
            throw regenError("Rung thickness must be greater than zero.", ["rungThickness"]);
        }
        if (rungDepth <= 0 * meter)
        {
            throw regenError("Rung depth must be greater than zero.", ["rungDepth"]);
        }
        if (rungCount < 1)
        {
            throw regenError("Rung count must be at least one.", ["rungCount"]);
        }

        // The rungs occupy the span between the two inset margins. A positive
        // span leaves room for the rungs; the inset must also clear half the rung
        // thickness so the first and last rungs stay inside the rail ends. A
        // single rung is centred instead, so it only needs to fit the rail height.
        const rungSpan = railHeight - 2 * rungInset;
        var rungPitch = 0 * meter;
        if (rungCount > 1)
        {
            if (rungSpan <= 0 * meter)
            {
                throw regenError("Rung inset must be less than half the rail height.", ["rungInset", "railHeight"]);
            }
            if (rungInset <= rungThickness / 2)
            {
                throw regenError("Rung inset must exceed half the rung thickness so the end rungs stay inside the rail ends.", ["rungInset", "rungThickness"]);
            }
            rungPitch = rungSpan / (rungCount - 1);
            if (rungPitch <= rungThickness)
            {
                throw regenError("Rung thickness must leave a positive gap between neighbouring rungs.", ["rungThickness", "rungCount", "rungInset", "railHeight"]);
            }
        }
        else if (rungThickness >= railHeight)
        {
            throw regenError("Rung thickness must be smaller than the rail height so a single rung fits between the rail ends.", ["rungThickness", "railHeight"]);
        }

        // An equal-offsets chamfer around a rectangular end face needs a width
        // below half the shorter side of that face. Check the smallest face.
        if (endChamfer > 0 * meter)
        {
            const smallestEndFace = min([railThickness, railDepth, rungThickness, rungDepth]);
            if (endChamfer >= smallestEndFace / 2)
            {
                throw regenError("End chamfer must be less than half the smallest stroke end face.", ["endChamfer", "railThickness", "railDepth", "rungThickness", "rungDepth"]);
            }
        }

        const remainingTransform = getRemainderPatternTransform(context, { "references" : qNothing() });

        // Build the stroke list: left rail, right rail, then one rung per index.
        // The rungs are exactly railHeight long, so the rails sit at the rung ends
        // and the overall cross-section width is railHeight + 2 * railThickness.
        var strokeSpecs = [];
        strokeSpecs = append(strokeSpecs, {
                "corner1" : vector(0 * meter, 0 * meter, 0 * meter),
                "corner2" : vector(railThickness, railHeight, railDepth),
                "endPlanes" : [plane(vector(0 * meter, 0 * meter, 0 * meter), Y_DIRECTION),
                               plane(vector(0 * meter, railHeight, 0 * meter), Y_DIRECTION)]
        });
        strokeSpecs = append(strokeSpecs, {
                "corner1" : vector(railThickness + railHeight, 0 * meter, 0 * meter),
                "corner2" : vector(railHeight + 2 * railThickness, railHeight, railDepth),
                "endPlanes" : [plane(vector(0 * meter, 0 * meter, 0 * meter), Y_DIRECTION),
                               plane(vector(0 * meter, railHeight, 0 * meter), Y_DIRECTION)]
        });
        for (var i = 0; i < rungCount; i += 1)
        {
            // A single rung sits at the midpoint of the inset span, i.e. at half
            // the rail height; otherwise the rungs are evenly spaced across it.
            const rungCenterY = rungInset + (rungCount > 1 ? i * rungPitch : rungSpan / 2);
            strokeSpecs = append(strokeSpecs, {
                    "corner1" : vector(railThickness, rungCenterY - rungThickness / 2, 0 * meter),
                    "corner2" : vector(railThickness + railHeight, rungCenterY + rungThickness / 2, rungDepth),
                    "endPlanes" : [plane(vector(railThickness, 0 * meter, 0 * meter), X_DIRECTION),
                                   plane(vector(railThickness + railHeight, 0 * meter, 0 * meter), X_DIRECTION)]
            });
        }

        // Create every stroke with its own hierarchical id, chamfer its end faces
        // before the union, and collect the new bodies for the single fuse.
        var strokeQueries = [];
        for (var s = 0; s < size(strokeSpecs); s += 1)
        {
            const spec = strokeSpecs[s];
            const strokeId = id + ("stroke" ~ s);
            fCuboid(context, strokeId, {
                    "corner1" : spec.corner1,
                    "corner2" : spec.corner2
            });
            strokeQueries = append(strokeQueries, qCreatedBy(strokeId, EntityType.BODY));

            if (endChamfer > 0 * meter)
            {
                const endEdges = qUnion([
                        qCoincidesWithPlane(qCreatedBy(strokeId, EntityType.EDGE), spec.endPlanes[0]),
                        qCoincidesWithPlane(qCreatedBy(strokeId, EntityType.EDGE), spec.endPlanes[1])
                ]);
                opChamfer(context, strokeId + "Ends", {
                        "entities" : endEdges,
                        "chamferType" : ChamferType.EQUAL_OFFSETS,
                        "width" : endChamfer
                });
            }
        }

        // Tools-only union: every stroke is a tool, so the bodies merge instead
        // of being consumed against a target. Do not query qCreatedBy on this
        // operation id afterwards; a tools-only union keeps the first tool's
        // identity and owns no body of its own.
        opBoolean(context, id + "union", {
                "tools" : qUnion(strokeQueries),
                "operationType" : BooleanOperationType.UNION
        });

        transformResultIfNecessary(context, id, remainingTransform);
    });
