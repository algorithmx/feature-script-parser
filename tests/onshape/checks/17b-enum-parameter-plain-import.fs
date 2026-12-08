FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");

// CHECK 17b: companion of 17 — the same parameter under a PLAIN `import` (the enum is not re-exported).
// WHY: the minimal form of check 11's 28:32 marker, without the other probes of that file.
// LINTER (v5): error enum-parameter-not-exported "definition.endBound: Enum used as parameter type must be exported"
//      at the parameter line, plus the "precondition analysis failed" summary at the feature.
// OBSERVE: markers; whether "ZZ chk17b" is offered in Part Studio 1 (check 11: not offered).
// DECISION CRITERIA: confirms the plain-import side on its own.
// LINTER: the same, as errors (yellow in Onshape, but the feature is hidden): `enum-parameter-not-exported`
//         "definition.endBound: Enum used as parameter type must be exported" and the summary.
// DECISION: under a plain `import` the enum has to be exported for the parameter to be valid; the rule stands.

annotation { "Feature Type Name" : "ZZ chk17b" }
export const chk17b = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "End bound" }
        definition.endBound is BoundingType;
    }
    {
        println(definition.endBound);
    }, { endBound : BoundingType.BLIND });
