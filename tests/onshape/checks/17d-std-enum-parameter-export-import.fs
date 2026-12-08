FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");
export import(path : "onshape/std/geometry.fs", version : "3132.0");

// CHECK 17d: a Standard Library enum as a parameter type, with the std module that declares it in this
//            module's export closure.
// WHY: check 11 saw `definition.endBound is BoundingType;` refused ("Enum used as parameter type must
//      be exported") under a PLAIN import of geometry.fs, and checks 17 / 17c / 22 showed that a
//      transitive `export import` chain satisfies Onshape for an enum of a user module. The linter's
//      rule treats a std enum through the same export closure (`export import` of the std module
//      counts); that case was not observed.
// OBSERVE: whether "ZZ chk17d" has a marker.
// DECISION CRITERIA: the export closure as implemented stands, or the std case is special.
// LINTER: clean: a Standard Library enum is a valid parameter type once its module is imported with `export import`.
// DECISION: none: the export closure as implemented stands.

annotation { "Feature Type Name" : "ZZ chk17d" }
export const chk17d = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "End bound", "Default" : "BLIND" }
        definition.endBound is BoundingType;
    }
    {
        println(definition.endBound);
    });
