// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/library.html#opPattern-Context-Id-map ; https://cad.onshape.com/FsDoc/library.html#opBoolean-Context-Id-map ; https://cad.onshape.com/FsDoc/library.html#qCreatedBy-Id-EntityType
// onshape: no static Onshape marker for op calls (check 43); runtime contracts verified in Part Studios (examples 05, 06, 08, 09, 10)
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

annotation { "Feature Type Name" : "Operation relations" }
export const opRelations = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        fCuboid(context, id + "base", {
            "corner1" : vector(0, 0, 0) * millimeter,
            "corner2" : vector(10, 10, 2) * millimeter
        });
        fCuboid(context, id + "rib", {
            "corner1" : vector(0, 0, 1) * millimeter,
            "corner2" : vector(10, 1, 5) * millimeter
        });
        if (definition.flag)
        {
            opPattern(context, id + "copies", {
                "entities" : qCreatedBy(id + "rib", EntityType.BODY),
                "transforms" : [identityTransform(), identityTransform()],
                "instanceNames" : ["onlyOne"]
            });
        }
        opBoolean(context, id + "fuse", {
            "targets" : qCreatedBy(id + "base", EntityType.BODY),
            "tools" : qCreatedBy(id + "rib", EntityType.BODY),
            "operationType" : BooleanOperationType.UNION
        });
        opTransform(context, id + "move", {
            "bodies" : qCreatedBy(id + "fuse", EntityType.BODY),
            "transform" : identityTransform()
        });
        fCuboid(context, id + "tool", {
            "corner1" : vector(0, 0, 0) * millimeter,
            "corner2" : vector(2, 2, 8) * millimeter
        });
        opBoolean(context, id + "cut", {
            "targets" : qCreatedBy(id + "base", EntityType.BODY),
            "tools" : qCreatedBy(id + "tool", EntityType.BODY),
            "operationType" : BooleanOperationType.SUBTRACTION
        });
        opTransform(context, id + "moveTool", {
            "bodies" : qCreatedBy(id + "tool", EntityType.BODY),
            "transform" : identityTransform()
        });
        opDeleteBodies(context, id + "removeRib", {
            "entities" : qCreatedBy(id + "rib", EntityType.BODY)
        });
        opTransform(context, id + "moveRib", {
            "bodies" : qCreatedBy(id + "rib", EntityType.BODY),
            "transform" : identityTransform()
        });
        // The same through a `var` that was given the query once, and through a helper of the module.
        fCuboid(context, id + "boss", {
            "corner1" : vector(20, 0, 0) * millimeter,
            "corner2" : vector(28, 8, 8) * millimeter
        });
        var boss = qCreatedBy(id + "boss", EntityType.BODY);
        opDeleteBodies(context, id + "removeBoss", {
            "entities" : boss
        });
        opTransform(context, id + "moveBoss", {
            "bodies" : boss,
            "transform" : identityTransform()
        });
        fCuboid(context, id + "lug", {
            "corner1" : vector(0, 20, 0) * millimeter,
            "corner2" : vector(8, 28, 8) * millimeter
        });
        removeOne(context, id + "removeLug", id + "lug");
        opTransform(context, id + "moveLug", {
            "bodies" : qCreatedBy(id + "lug", EntityType.BODY),
            "transform" : identityTransform()
        });
    });

function removeOne(context is Context, id is Id, bodyId is Id)
{
    opDeleteBodies(context, id + "delete", { "entities" : qCreatedBy(bodyId, EntityType.BODY) });
}

// Expected diagnostics (rule @ line), derived from the cited documentation:
// expect: pattern-instance-name-count @ 26
// expect: boolean-union-tools @ 32
// expect: invalid-operation-body-query @ 38
// expect: invalid-operation-body-query @ 51
// expect: invalid-operation-body-query @ 58
// expect: invalid-operation-body-query @ 70
// expect: invalid-operation-body-query @ 80
