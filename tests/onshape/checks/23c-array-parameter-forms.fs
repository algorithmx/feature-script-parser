FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");

// CHECK 23c: array parameters — the valid form, and the prefix of their messages.
// WHY: onshape-case 11 [C] (a hand-written v4 note) has the three array messages prefixed
//      "definition.items: " for an annotation with "MaxNumberOfPicks" but no "Driven query" and no
//      "Item name"; checks 23 and 23b (harness records) have "Array parameter requires annotation
//      field "Item name"" and "Array parameter must be followed by a for loop over its items" with no
//      prefix. Open: which form carries the prefix, and the valid form (Item name; MaxNumberOfPicks
//      with a Driven query and a loop whose item has the driven query).
// OBSERVE: per line: colour, text; "Nonconforming" per feature.
// DECISION CRITERIA: the param-prefixed flag of the array rules and the valid form follow this.
// LINTER: the same, as errors (yellow in Onshape, but the feature is hidden): `array-parameter-annotation` ("Array
//         parameter requires annotation field "Item name"", "Array parameter with MaxNumberOfPicks must have a driven
//         query"), `array-parameter-without-loop`, `array-parameter-loop`, `array-parameter-nested` ("Cannot define
//         an array parameter within the loop of another array parameter", "Cannot define an array parameter loop
//         inside the loop of another array parameter."), `parameter-unrecognized-type`, and the summary.
// DECISION: the array parameter rules report these forms in Onshape's words.

annotation { "Feature Type Name" : "ZZ chk23c1 picks without driven query" }
export const chk23c1 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Items", "MaxNumberOfPicks" : 2 }
        definition.items is array;
        for (var item in definition.items)
        {
            annotation { "Name" : "Item flag" }
            item.flag is boolean;
        }                                                       // [A] the case 11 [C] form
    }
    {
        println(definition.items);
    });

annotation { "Feature Type Name" : "ZZ chk23c2 valid array" }
export const chk23c2 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Parts", "Item name" : "Part" }
        definition.parts is array;
        for (var part in definition.parts)
        {
            annotation { "Name" : "Body", "Filter" : EntityType.BODY }
            part.body is Query;
            annotation { "Name" : "Count" }
            isInteger(part.count, { (unitless) : [0, 1, 10] } as IntegerBoundSpec);
        }                                                       // [B] control: valid
    }
    {
        println(definition.parts);
    });

annotation { "Feature Type Name" : "ZZ chk23c3 picks with driven query" }
export const chk23c3 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Caps", "Item name" : "cap", "Driven query" : "entity", "MaxNumberOfPicks" : 2 }
        definition.caps is array;
        for (var cap in definition.caps)
        {
            annotation { "Name" : "Entity", "Filter" : EntityType.FACE }
            cap.entity is Query;
        }                                                       // [C] the faceBlend.fs form
    }
    {
        println(definition.caps);
    });

annotation { "Feature Type Name" : "ZZ chk23c4 after a failing parameter" }
export const chk23c4 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Bad" }
        definition.bad is number;                               // a failing spec first
        annotation { "Name" : "Parts" }
        definition.parts is array;                              // [D]
    }
    {
        println(definition.parts);
    });

annotation { "Feature Type Name" : "ZZ chk23c5 loop after a failing array spec" }
export const chk23c5 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Parts" }
        definition.parts is array;
        for (var part in definition.parts)                      // [E]
        {
            annotation { "Name" : "Body", "Filter" : EntityType.BODY }
            part.body is Query;
        }
    }
    {
        println(definition.parts);
    });

annotation { "Feature Type Name" : "ZZ chk23c6 array with an inner array" }
export const chk23c6 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Outer", "Item name" : "Group" }
        definition.outer is array;
        for (var group in definition.outer)
        {
            annotation { "Name" : "Inner", "Item name" : "Item" }
            group.inner is array;
            for (var item in group.inner)
            {
                annotation { "Name" : "Body", "Filter" : EntityType.BODY }
                item.body is Query;
            }
        }                                                       // [F] nested arrays
    }
    {
        println(definition.outer);
    });
