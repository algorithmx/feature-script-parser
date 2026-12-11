FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// Parametric gusseted bracket with a lofted reinforcing rib.
//
// The bracket is an L-shaped body: a horizontal base plate and a vertical wall
// along the back edge, both `gussetThickness` thick. A tapered triangular rib is
// lofted between two right-triangle sketches: a large triangle on the wall's
// inner face and a smaller triangle `gussetDepth` further out over the base.
// The rib is fused into the L, and two through-holes are drilled into the base
// near the front edge.

const BASE_LENGTH_BOUNDS = {
    (millimeter) : [40, 80, 300],
    (inch) : 3
} as LengthBoundSpec;

const BASE_WIDTH_BOUNDS = {
    (millimeter) : [25, 50, 200],
    (inch) : 2
} as LengthBoundSpec;

const WALL_HEIGHT_BOUNDS = {
    (millimeter) : [25, 60, 300],
    (inch) : 2.5
} as LengthBoundSpec;

const GUSSET_THICKNESS_BOUNDS = {
    (millimeter) : [2, 6, 30],
    (inch) : 0.25
} as LengthBoundSpec;

const GUSSET_DEPTH_BOUNDS = {
    (millimeter) : [10, 30, 150],
    (inch) : 1
} as LengthBoundSpec;

const GUSSET_HEIGHT_BOUNDS = {
    (millimeter) : [10, 30, 150],
    (inch) : 1
} as LengthBoundSpec;

const HOLE_DIAMETER_BOUNDS = {
    (millimeter) : [2, 6, 25],
    (inch) : 0.25
} as LengthBoundSpec;

const HOLE_INSET_BOUNDS = {
    (millimeter) : [2, 4, 20],
    (inch) : 0.15
} as LengthBoundSpec;

// Height of the small loft profile as a fraction of the large one.
const GUSSET_TAPER = 0.5;

// Add a closed right triangle to a sketch plane. The right angle is at the
// plane origin, with legs along the plane's local x and y axes.
function addRightTriangleSketch(context is Context, sketchId is Id, sketchPlane is Plane, run is ValueWithUnits, rise is ValueWithUnits)
{
    const sketch = newSketchOnPlane(context, sketchId, {
            "sketchPlane" : sketchPlane
    });
    skPolyline(sketch, "triangle", {
            "points" : [
                vector(0 * meter, 0 * meter),
                vector(run, 0 * meter),
                vector(0 * meter, rise),
                vector(0 * meter, 0 * meter)
            ]
    });
    skSolve(sketch);
}

annotation { "Feature Type Name" : "Lofted Gusseted Bracket", "Feature Type Description" : "L-bracket with a lofted tapered gusset rib and two base mounting holes." }
export const loftedGussetBracket = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Base length" }
        isLength(definition.baseLength, BASE_LENGTH_BOUNDS);

        annotation { "Name" : "Base width" }
        isLength(definition.baseWidth, BASE_WIDTH_BOUNDS);

        annotation { "Name" : "Wall height" }
        isLength(definition.wallHeight, WALL_HEIGHT_BOUNDS);

        annotation { "Name" : "Gusset thickness" }
        isLength(definition.gussetThickness, GUSSET_THICKNESS_BOUNDS);

        annotation { "Name" : "Gusset depth" }
        isLength(definition.gussetDepth, GUSSET_DEPTH_BOUNDS);

        annotation { "Name" : "Gusset height" }
        isLength(definition.gussetHeight, GUSSET_HEIGHT_BOUNDS);

        annotation { "Name" : "Hole diameter" }
        isLength(definition.holeDiameter, HOLE_DIAMETER_BOUNDS);

        annotation { "Name" : "Hole inset" }
        isLength(definition.holeInset, HOLE_INSET_BOUNDS);
    }
    {
        const baseLength = definition.baseLength;
        const baseWidth = definition.baseWidth;
        const wallHeight = definition.wallHeight;
        const gussetThickness = definition.gussetThickness;
        const gussetDepth = definition.gussetDepth;
        const gussetHeight = definition.gussetHeight;
        const holeDiameter = definition.holeDiameter;
        const holeInset = definition.holeInset;

        const holeRadius = holeDiameter / 2;
        const holeClearance = holeRadius;

        // Every parameter is a positive length by its bounds; re-check the
        // combined constraints that the dialog cannot express.
        if (baseLength <= 0 || baseWidth <= 0 || wallHeight <= 0 ||
            gussetThickness <= 0 || gussetDepth <= 0 || gussetHeight <= 0 ||
            holeDiameter <= 0 || holeInset <= 0)
        {
            throw regenError("All lengths must be greater than zero.", ["baseLength", "baseWidth", "wallHeight", "gussetThickness", "gussetDepth", "gussetHeight", "holeDiameter", "holeInset"]);
        }
        if (gussetDepth + gussetThickness > baseWidth)
        {
            throw regenError("The gusset depth must fit between the wall and the front edge of the base.", ["gussetDepth", "gussetThickness", "baseWidth"]);
        }
        if (gussetHeight + gussetThickness > wallHeight)
        {
            throw regenError("The gusset height must fit below the top of the wall.", ["gussetHeight", "gussetThickness", "wallHeight"]);
        }
        if (gussetThickness > baseLength)
        {
            throw regenError("The gusset thickness must fit within the base length.", ["gussetThickness", "baseLength"]);
        }
        if (holeInset + holeDiameter > baseLength)
        {
            throw regenError("The two holes must fit across the base length with the given inset.", ["holeInset", "holeDiameter", "baseLength"]);
        }
        if (holeInset + holeDiameter + gussetThickness > baseWidth)
        {
            throw regenError("The holes must fit between the front edge of the base and the wall.", ["holeInset", "holeDiameter", "gussetThickness", "baseWidth"]);
        }

        // Base plate and back wall, both `gussetThickness` thick.
        fCuboid(context, id + "base", {
                "corner1" : vector(0, 0, 0) * meter,
                "corner2" : vector(baseLength, baseWidth, gussetThickness)
        });
        fCuboid(context, id + "wall", {
                "corner1" : vector(0, 0, 0) * meter,
                "corner2" : vector(baseLength, gussetThickness, wallHeight)
        });

        // The gusset rib is centered along the base length. Its large profile
        // sits on the wall's inner face; the small profile is `gussetDepth`
        // further out over the base.
        const gussetCenterX = baseLength / 2;
        const gussetHalfThickness = gussetThickness / 2;
        const profile1Plane = plane(vector(gussetCenterX - gussetHalfThickness, gussetThickness, gussetThickness), -Y_DIRECTION, X_DIRECTION);
        const profile2Plane = plane(vector(gussetCenterX - gussetHalfThickness, gussetThickness + gussetDepth, gussetThickness), -Y_DIRECTION, X_DIRECTION);

        const profile1Id = id + "gussetProfile1";
        const profile2Id = id + "gussetProfile2";
        addRightTriangleSketch(context, profile1Id, profile1Plane, gussetThickness, gussetHeight);
        addRightTriangleSketch(context, profile2Id, profile2Plane, gussetThickness, gussetHeight * GUSSET_TAPER);

        opLoft(context, id + "gussetLoft", {
                "profileSubqueries" : [qSketchRegion(profile1Id, true), qSketchRegion(profile2Id, true)],
                "bodyType" : ToolBodyType.SOLID
        });

        opDeleteBodies(context, id + "deleteGussetProfiles", {
                "entities" : qUnion([
                        qCreatedBy(profile1Id, EntityType.BODY),
                        qCreatedBy(profile2Id, EntityType.BODY)
                ])
        });

        opBoolean(context, id + "fuse", {
                "tools" : qUnion([
                        qCreatedBy(id + "base", EntityType.BODY),
                        qCreatedBy(id + "wall", EntityType.BODY),
                        qCreatedBy(id + "gussetLoft", EntityType.BODY)
                ]),
                "operationType" : BooleanOperationType.UNION
        });

        // Two through-holes near the front edge, symmetric about the base
        // centerline and clear of the wall and the gusset.
        const holeXNear = holeInset + holeRadius;
        const holeXFar = baseLength - holeInset - holeRadius;
        const holeY = baseWidth - holeInset - holeRadius;

        fCylinder(context, id + "holeNear", {
                "bottomCenter" : vector(holeXNear, holeY, -holeClearance),
                "topCenter" : vector(holeXNear, holeY, gussetThickness + holeClearance),
                "radius" : holeRadius
        });
        fCylinder(context, id + "holeFar", {
                "bottomCenter" : vector(holeXFar, holeY, -holeClearance),
                "topCenter" : vector(holeXFar, holeY, gussetThickness + holeClearance),
                "radius" : holeRadius
        });

        // Target the union result by its surviving identity: a tools-only UNION keeps
        // the identity of the first tool in the query (`base`), not the union operation
        // id. qCreatedBy(id + "fuse") resolved to nothing and Onshape threw
        // "@opBoolean: CANNOT_RESOLVE_ENTITIES" at run time (observed 2026-12-10).
        opBoolean(context, id + "holes", {
                "tools" : qUnion([
                        qCreatedBy(id + "holeNear", EntityType.BODY),
                        qCreatedBy(id + "holeFar", EntityType.BODY)
                ]),
                "targets" : qCreatedBy(id + "base", EntityType.BODY),
                "operationType" : BooleanOperationType.SUBTRACTION
        });
    });
