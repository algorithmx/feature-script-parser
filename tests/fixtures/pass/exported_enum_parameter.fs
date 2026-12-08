// fixture: Onshape-confirmed (FS 3132) in part: corpus onshape-checks 11 flags the plain-import counterpart; the exported side is not Onshape-observed
// source: https://cad.onshape.com/FsDoc/uispec.html (Enums) ; imports.html (re-exporting with `export import`). Written for this repo.
// The `export import` of geometry.fs re-exports BoundingType (geometry.fs -> extrude.fs ->
// extrudeCommon.fs -> boundingtype.gen.fs, every step an `export import`), so the enum parameter
// type is exported by this module and must not be flagged. Under a plain `import` the same
// parameter is flagged: "definition.endBound: Enum used as parameter type must be exported"
// (corpus onshape-checks 11, 28:32). The transitive chain itself is not Onshape-observed.
// expect: none
FeatureScript 2960;
export import(path : "onshape/std/geometry.fs", version : "2960.0");

annotation { "Feature Type Name" : "Re-exported enum" }
export const reExportedEnum = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Bound" }
        definition.endBound is BoundingType;
    }
    {
        println(definition.endBound);
    }, { endBound : BoundingType.BLIND });
