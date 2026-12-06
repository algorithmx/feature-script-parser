// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/variables.html ; uispec.html (UIHints: the string form is undocumented but accepted when it names a UIHint member)
// expect: none
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");

export function midLine(p1 is Vector, p2 is Vector) returns Line
{
    // The initializer refers to the std function `line`, not the constant being declared.
    const line = line(p1, normalize(p2 - p1));
    return line;
}

annotation { "Feature Type Name" : "Hints" }
export const hints = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flip", "UIHint" : ["OPPOSITE_DIRECTION", UIHint.REMEMBER_PREVIOUS_VALUE] }
        definition.flip is boolean;
    }
    {
        println(definition.flip);
    });
