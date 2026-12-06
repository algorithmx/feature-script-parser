// fixture: Onshape-confirmed (FS 3132), corpus onshape-checks 10, 12, 13
// source: https://cad.onshape.com/FsDoc/type-tags.html (Enumerations) ; uispec.html (Conditional visibility) ; syntax.html ("x->f(y, z) is equivalent to f(x, y, z)") ; tokens.html (@ identifiers). Written for this repo.
// Onshape 3132 shows no marker and the code works: an enum with a trailing comma (check 10),
// a parameter spec in pipe form, a predicate call and a computed key as visibility conditions
// (check 12), and @size / @floor in user code (check 13).
// expect: none
FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");

export enum Choice3132
{
    annotation { "Name" : "A" }
    A,
    annotation { "Name" : "B" }
    B,
}

export predicate wantsA(definition is map)
{
    definition.choice == Choice3132.A;
}

annotation { "Feature Type Name" : "Accepted forms" }
export const acceptedForms = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Choice" }
        definition.choice is Choice3132;
        if (wantsA(definition))
        {
            annotation { "Name" : "Amount" }
            definition.amount->isReal(POSITIVE_REAL_BOUNDS);
        }
        if (definition["cho" ~ "ice"] == Choice3132.B)
        {
            annotation { "Name" : "Flag" }
            definition.flag is boolean;
        }
    }
    {
        println(@size([1, 2]) ~ " " ~ @floor(2.5));
    });
