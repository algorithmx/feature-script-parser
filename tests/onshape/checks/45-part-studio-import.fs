FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");

// CHECK 45: the import of a Part Studio of the same document (imports.html: a Part Studio exports
//      a function named `build`; "element (Part Studio) imports" stood in the not-covered list).
// WHY: the linter resolves an import by element id only through a map of Feature Studio files; a
//      Part Studio has none. Whether Onshape accepts the import statically, and what `NS::build`
//      and `PartStudioData` resolve to, was never observed. The target is Part Studio 1 of this
//      document (default features only) at its committed microversion.
// OBSERVE: per line: colour, text; whether "ZZ chk45" is offered.
// LINTER: `unresolved-import` (info) for [A]: an element id the linter cannot read (a Part Studio has no Feature
//         Studio text); nothing for [B]-[D], by its policy for a file with an import it cannot read (the names may
//         come from there).
// DECISION: Onshape does not accept the import: yellow "Module not found for import" and "... not found." at [A],
//           then red "Variable PS45::build not found." at module level [B] and yellow in the feature body [D]. The
//           linter cannot tell a Part Studio from a Feature Studio it cannot read, so its one info stays and
//           Onshape's four markers are Onshape-only here; recorded with `unresolved-import`.
PS45::import(path : "5c4827037dfdd49592efe95a", version : "6315f4926fa4be3649c956a7");   // [A]

export const BUILD_45 = PS45::build;                   // [B] the build function, at module level

annotation { "Feature Type Name" : "ZZ chk45" }
export const chk45 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        definition.part is PartStudioData;            // [C] the parameter type
    }
    {
        var b = PS45::build;                          // [D] in a feature body
        println(b ~ BUILD_45);
    });
