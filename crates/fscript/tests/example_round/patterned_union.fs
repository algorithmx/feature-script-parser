FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

annotation { "Feature Type Name" : "Fused ribs" }
export const fusedRibs = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        fCuboid(context, id + "base", {
            "corner1" : vector(0, 0, 0) * millimeter,
            "corner2" : vector(10, 10, 2) * millimeter
        });
        fCuboid(context, id + "rib", {
            "corner1" : vector(0, 0, 1) * millimeter,
            "corner2" : vector(10, 1, 5) * millimeter
        });
        const rib = qCreatedBy(id + "rib", EntityType.BODY);
        opPattern(context, id + "copies", {
            "entities" : rib,
            "transforms" : [transform(vector(0, 3, 0) * millimeter), transform(vector(0, 6, 0) * millimeter)],
            "instanceNames" : ["a", "b"]
        });
        const base = qCreatedBy(id + "base", EntityType.BODY);
        const ribs = qUnion([rib, qCreatedBy(id + "copies", EntityType.BODY)]);
        opBoolean(context, id + "fuse", {
            "tools" : qUnion([base, ribs]),
            "operationType" : BooleanOperationType.UNION
        });
    });
