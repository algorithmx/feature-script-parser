// fixture: Onshape-confirmed (FS 3132), corpus onshape-checks 01, 03, 07
// source: https://cad.onshape.com/FsDoc/library.html#setAttribute-Context-map ; #getAttributes-Context-map ; top-level.html (Functions: preconditions) ; uispec.html (Defining a feature dialog). Written for this repo.
// Onshape 3132 shows no marker and the code works: setAttribute / getAttributes without
// `name` (01), `const` and a C-style `for` in a function precondition (03), a private
// defineFeature helper without annotation called from another feature (07).
// expect: none
FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");

export function tag(context is Context, id is Id) returns array
{
    setAttribute(context, { "entities" : qCreatedBy(id, EntityType.BODY), "attribute" : "plain" });
    return getAttributes(context, { "entities" : qCreatedBy(id, EntityType.BODY), "attributePattern" : "" });
}

export function countAllowed(options is map) returns number
precondition
{
    const allowed = ["a", "b"];
    for (var i = 0; i < 2; i += 1)
    {
        allowed[i] is string;
    }
}
{
    return size(options);
}

const helperFeature = defineFeature(function(context is Context, id is Id, definition is map)
    {
        println("helper ran");
    });

annotation { "Feature Type Name" : "Calls helper" }
export const callsHelper = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        helperFeature(context, id + "helper", {});
    });
