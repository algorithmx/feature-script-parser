FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

/*
 * Parametric Pi comb section (one crossbar plus three webs). The cross-section
 * lives in the world XY plane: a horizontal crossbar, wide in X and thin in Y,
 * and three vertical webs, thin in X and long in Y, overlapping it like a
 * capital Pi with a third leg. Every stroke is extruded along +Z from the base
 * plane z = 0 by its own depth, so the four depths are independent. The free
 * ends of the strokes are chamfered before a single tools-only boolean UNION
 * merges the four boxes into one comb-shaped body.
 */

const CROSSBAR_WIDTH_BOUNDS =
    { (millimeter) : [40, 120, 400], (inch) : 4.72 } as LengthBoundSpec;
const CROSSBAR_THICKNESS_BOUNDS =
    { (millimeter) : [4, 12, 60], (inch) : 0.47 } as LengthBoundSpec;
const CROSSBAR_DEPTH_BOUNDS =
    { (millimeter) : [4, 20, 200], (inch) : 0.79 } as LengthBoundSpec;
const WEB_THICKNESS_BOUNDS =
    { (millimeter) : [2, 8, 40], (inch) : 0.31 } as LengthBoundSpec;
const WEB_LENGTH_BOUNDS =
    { (millimeter) : [10, 60, 300], (inch) : 2.36 } as LengthBoundSpec;
const WEB_GAP_BOUNDS =
    { (millimeter) : [2, 24, 150], (inch) : 0.94 } as LengthBoundSpec;
const WEB1_DEPTH_BOUNDS =
    { (millimeter) : [2, 30, 200], (inch) : 1.18 } as LengthBoundSpec;
const WEB2_DEPTH_BOUNDS =
    { (millimeter) : [2, 45, 200], (inch) : 1.77 } as LengthBoundSpec;
const WEB3_DEPTH_BOUNDS =
    { (millimeter) : [2, 25, 200], (inch) : 0.98 } as LengthBoundSpec;
const END_CHAMFER_BOUNDS =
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
        isLength(definition.crossbarWidth, CROSSBAR_WIDTH_BOUNDS);
        annotation { "Name" : "Crossbar thickness" }
        isLength(definition.crossbarThickness, CROSSBAR_THICKNESS_BOUNDS);
        annotation { "Name" : "Crossbar depth" }
        isLength(definition.crossbarDepth, CROSSBAR_DEPTH_BOUNDS);
        annotation { "Name" : "Web thickness" }
        isLength(definition.webThickness, WEB_THICKNESS_BOUNDS);
        annotation { "Name" : "Web length" }
        isLength(definition.webLength, WEB_LENGTH_BOUNDS);
        annotation { "Name" : "Web gap" }
        isLength(definition.webGap, WEB_GAP_BOUNDS);
        annotation { "Name" : "Web 1 depth" }
        isLength(definition.depthWeb1, WEB1_DEPTH_BOUNDS);
        annotation { "Name" : "Web 2 depth" }
        isLength(definition.depthWeb2, WEB2_DEPTH_BOUNDS);
        annotation { "Name" : "Web 3 depth" }
        isLength(definition.depthWeb3, WEB3_DEPTH_BOUNDS);
        annotation { "Name" : "End chamfer" }
        isLength(definition.endChamfer, END_CHAMFER_BOUNDS);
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
