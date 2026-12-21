FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 54j: a local function named like an operation of the library (`opPattern`), called in a feature.
// WHY: a corpus studio defines `opPattern` with a body of its own and calls it; the rule read the
//      local function as an overload of the operation the library holds in a constant and was
//      silent. What Onshape says at the declaration and at the call was never observed.
// OBSERVE: per line: colour, text.
// LINTER: `duplicate-imported-top-level` (error) and `unused-declaration` (warning) on the
//         declaration line: the name is referenced, and still unused to Onshape because it
//         duplicates the import.
// DECISION: red "Duplicate top level symbol name 'opPattern'" and yellow "Unused declaration:
//           opPattern" on the declaration line, though the feature calls it (parser 3149,
//           2026-12-21). At the call Onshape adds a yellow "Multiple declarations for opPattern."
//           the linter does not report: it stands in `results.json`, not implemented.

function opPattern(context is Context, id is Id, definition is map) {}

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
            "instanceNames" : ["a"]
        });
        const base = qCreatedBy(id + "base", EntityType.BODY);
        const ribs = qUnion([rib, qCreatedBy(id + "copies", EntityType.BODY)]);
        opBoolean(context, id + "fuse", {
            "tools" : qUnion([base, ribs]),
            "operationType" : BooleanOperationType.UNION
        });
    });
