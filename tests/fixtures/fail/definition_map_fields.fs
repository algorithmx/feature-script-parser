// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/library.html#opExtrude-Context-Id-map ; #opFillet-Context-Id-map
// onshape: calibrated against FS 3132, onshape-cases 10: no Onshape static markers; setAttribute name/attribute optionality only partly settled (runtime precondition text)
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
export function g(context is Context, id is Id, q is Query)
{
    opExtrude(context, id + "e", {
            "entities" : q,
            "direction" : vector(0, 0, 1),
            "endBound" : BoundingType.BLIND,
            "endDepht" : 1 * inch
    });
    opFillet(context, id + "f", { "entities" : q });
}

// Expected diagnostics (rule @ line), derived from the cited documentation and calibrated against Onshape FS 3132 where noted:
// expect: missing-conditional-definition-field @ 9
// expect: missing-definition-field @ 15
// expect: unknown-definition-field @ 13
