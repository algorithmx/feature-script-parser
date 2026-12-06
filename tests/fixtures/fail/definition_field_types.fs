// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/library.html#opFillet-Context-Id-map ; #opExtrude-Context-Id-map
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
export function g(context is Context, id is Id, q is Query)
{
    opFillet(context, id + "f", { "entities" : q, "radius" : "wide" });
    opExtrude(context, id + "e", {
            "entities" : 5,
            "direction" : vector(0, 0, 1),
            "endBound" : BoundingType.BLIND,
            "endDepth" : 1 * inch
    });
}

// Expected diagnostics (rule @ line), derived from the cited documentation and calibrated against Onshape FS 3132 where noted:
// expect: definition-field-type @ 8
// expect: definition-field-type @ 10
