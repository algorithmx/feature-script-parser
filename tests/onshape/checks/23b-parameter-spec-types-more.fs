FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");

// CHECK 23b: parameter types and forms check 23 left open.
// WHY: check 23 settled `number`, `box`, unknown names and non-enum user types. Open: the other
//      standard types that are not parameter kinds (`map`, `function`); an array parameter WITH
//      "Item name" but without the loop (check 23 saw "Array parameter must be followed by a for
//      loop over its items"), and with a loop that is not adjacent; a `Query` parameter with a
//      filter or with an ALWAYS_HIDDEN hint; a lookup-table parameter whose table is well formed and
//      whose table nodes miss a key or carry an unknown one (`lookup-table-form` is "not verified").
// OBSERVE: per line: colour, text; "Nonconforming" per feature.
// DECISION CRITERIA: the recognized parameter types, the array-loop rule and `lookup-table-form` follow this.
// LINTER: the same, as errors (yellow in Onshape, but the feature is hidden): `parameter-unrecognized-type`,
//         `array-parameter-without-loop`, `array-parameter-loop` ("Array parameter not defined before loop"),
//         `lookup-table-form` ("Lookup table missing metadata", "Lookup table missing entries entry"), and the
//         summary.
// DECISION: the parameter rules report these forms in Onshape's words, with the prefix `definition.<p>: ` where
//           Onshape has it.

const TABLE_OK_23B = {
    "name" : "size",
    "displayName" : "Size",
    "entries" : {
        "small" : { "diameter" : "2 * millimeter" },
        "large" : { "diameter" : "4 * millimeter" }
    }
};
const TABLE_NO_DISPLAY_23B = {
    "name" : "size",
    "entries" : {
        "small" : { "diameter" : "2 * millimeter" }
    }
};
const TABLE_NO_ENTRIES_23B = {
    "name" : "size",
    "displayName" : "Size"
};
const TABLE_EXTRA_KEY_23B = {
    "name" : "size",
    "displayName" : "Size",
    "entries" : {
        "small" : { "diameter" : "2 * millimeter" }
    },
    "colour" : "red"
};
const TABLE_NESTED_BAD_CHILD_23B = {
    "name" : "kind",
    "displayName" : "Kind",
    "entries" : {
        "a" : TABLE_OK_23B,
        "b" : TABLE_NO_ENTRIES_23B
    }
};

annotation { "Feature Type Name" : "ZZ chk23bMap" }
export const chk23bMap = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "M" }
        definition.pMap is map;                                  // [A]
    }
    {
        println(definition.pMap);
    });

annotation { "Feature Type Name" : "ZZ chk23bFunction" }
export const chk23bFunction = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "F" }
        definition.pFunction is function;                        // [B]
    }
    {
        println(definition.pFunction);
    });

annotation { "Feature Type Name" : "ZZ chk23bAnything" }
export const chk23bAnything = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Anything" }
        isAnything(definition.pAnything);                        // [C]
    }
    {
        println(definition.pAnything);
    });

annotation { "Feature Type Name" : "ZZ chk23bQuery" }
export const chk23bQuery = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Edges", "Filter" : EntityType.EDGE }
        definition.pEdges is Query;                              // [D1]
        annotation { "Name" : "Hidden", "UIHint" : UIHint.ALWAYS_HIDDEN }
        definition.pHidden is Query;                             // [D2]
        annotation { "Name" : "Faces", "Filter" : EntityType.FACE, "UIHint" : UIHint.ALWAYS_HIDDEN }
        definition.pFaces is Query;                              // [D3]
        annotation { "Name" : "Sketch", "Filter" : SketchObject.YES }
        definition.pSketch is Query;                             // [D4]
    }
    {
        println(definition.pEdges ~ definition.pHidden ~ definition.pFaces ~ definition.pSketch);
    });

annotation { "Feature Type Name" : "ZZ chk23bArrayLoop" }
export const chk23bArrayLoop = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Parts", "Item name" : "Part" }
        definition.parts is array;
        for (var part in definition.parts)
        {
            annotation { "Name" : "Body", "Filter" : EntityType.BODY }
            part.body is Query;
        }                                                       // [E1]
    }
    {
        println(definition.parts);
    });

annotation { "Feature Type Name" : "ZZ chk23bArrayNoLoop" }
export const chk23bArrayNoLoop = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Tag" }
        definition.tag is boolean;
        annotation { "Name" : "Parts", "Item name" : "Part" }
        definition.parts is array;                               // [E2]
    }
    {
        println(definition.parts ~ definition.tag);
    });

annotation { "Feature Type Name" : "ZZ chk23bArrayLoopLate" }
export const chk23bArrayLoopLate = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Parts", "Item name" : "Part" }
        definition.parts is array;                               // [E3]
        annotation { "Name" : "Tag" }
        definition.tag is boolean;
        for (var part in definition.parts)
        {
            annotation { "Name" : "Body", "Filter" : EntityType.BODY }
            part.body is Query;
        }
    }
    {
        println(definition.parts ~ definition.tag);
    });

annotation { "Feature Type Name" : "ZZ chk23bLookupOk" }
export const chk23bLookupOk = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Size", "Lookup Table" : TABLE_OK_23B }
        definition.pSize is LookupTablePath;                     // [F1]
    }
    {
        println(definition.pSize);
    });

annotation { "Feature Type Name" : "ZZ chk23bLookupNoDisplay" }
export const chk23bLookupNoDisplay = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Size", "Lookup Table" : TABLE_NO_DISPLAY_23B }
        definition.pSize is LookupTablePath;                     // [F2]
    }
    {
        println(definition.pSize);
    });

annotation { "Feature Type Name" : "ZZ chk23bLookupNoEntries" }
export const chk23bLookupNoEntries = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Size", "Lookup Table" : TABLE_NO_ENTRIES_23B }
        definition.pSize is LookupTablePath;                     // [F3]
    }
    {
        println(definition.pSize);
    });

annotation { "Feature Type Name" : "ZZ chk23bLookupExtraKey" }
export const chk23bLookupExtraKey = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Size", "Lookup Table" : TABLE_EXTRA_KEY_23B }
        definition.pSize is LookupTablePath;                     // [F4]
    }
    {
        println(definition.pSize);
    });

annotation { "Feature Type Name" : "ZZ chk23bLookupNested" }
export const chk23bLookupNested = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Kind", "Lookup Table" : TABLE_NESTED_BAD_CHILD_23B }
        definition.pKind is LookupTablePath;                     // [F5]
    }
    {
        println(definition.pKind);
    });
