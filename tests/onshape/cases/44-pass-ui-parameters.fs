FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 44  pass-ui-parameters  (group PASS, mode S) =====
// QUESTION: PASS: combined doc snippets for every parameter kind, groups, arrays, conditional visibility, UIHint must show NO errors.
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 44 for what to observe.

export enum MyOption
{
    annotation { "Name" : "Option One" }
    ONE,
    annotation { "Name" : "Option Two" }
    TWO
}

annotation { "Feature Type Name" : "UI demo", "Filter Selector" : ["foo", "bar"] }
export const uiDemo = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "My Boolean", "Default" : true }
        definition.myBoolean is boolean;

        annotation { "Name" : "My String", "Default" : "My default value" }
        definition.myString is string;

        annotation { "Name" : "My Enum" }
        definition.myEnum is MyOption;

        annotation { "Name" : "My Length" }
        isLength(definition.myLength, { (inch) : [ 0, 1.75, 10000 ] } as LengthBoundSpec);

        annotation { "Name" : "Round things",
                     "Filter" : (GeometryType.CIRCLE || GeometryType.ARC) && SketchObject.YES,
                     "MaxNumberOfPicks" : 2 }
        definition.roundThings is Query;

        annotation { "Name" : "Profiles",
            "Item name" : "Profile",
            "Item label template" : "Profile (#width)" }
        definition.profiles is array;
        for (var profile in definition.profiles)
        {
            annotation { "Name" : "Width" }
            isLength(profile.width, LENGTH_BOUNDS);

            annotation { "Name" : "Make square" }
            profile.isSquare is boolean;
        }

        annotation { "Name" : "Additional Options" }
        definition.additionalOptions is boolean;

        if (definition.additionalOptions)
        {
            annotation { "Group Name" : "Options", "Collapsed By Default" : false, "Driving Parameter" : "additionalOptions" }
            {
                annotation { "Name" : "Option" }
                definition.option is string;
            }
        }

        if (definition.myEnum == MyOption.TWO && !definition.myBoolean)
        {
            annotation { "Name" : "Flip", "UIHint" : UIHint.OPPOSITE_DIRECTION }
            definition.isFlipped is boolean;
        }

        annotation { "Name" : "Count" }
        isInteger(definition.count, POSITIVE_COUNT_BOUNDS);

        annotation { "Name" : "Angle" }
        isAngle(definition.angle, ANGLE_360_BOUNDS);
    }
    {
        for (var profile in definition.profiles)
        {
            println(profile.width);
        }
        if (definition.myBoolean && definition.additionalOptions)
        {
            println(definition.option ~ definition.myString ~ definition.myLength ~ definition.count ~ definition.angle);
        }
        if (definition.isFlipped == true || definition.myEnum == MyOption.ONE)
        {
            println(definition.roundThings);
        }
    });
