// fixture: Onshape-confirmed (FS 3132), onshape-checks 46c, 46e
// source: https://cad.onshape.com/FsDoc/imports.html (Importing other Feature Studios; namespaced imports)
// A namespaced import of another tab of the document that resolves: the tab's exported
// names are known, so a member it does not export is an unknown name (check 46c) and its
// enum is never in this module's export closure (check 46e).
FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");
Tab::import(path : "1a2b3c4d5e6f708192a3b4c5", version : "1");

export const USES_EXPORTED = Tab::plain;
export const USES_HIDDEN = Tab::hidden;
export const USES_MISSING = Tab::noSuchMember;
export const USES_ARITY = Tab::addOne(1, 2);
export const USES_MEMBER = Tab::ScratchEnum.BETA;
export const USES_BAD_MEMBER = Tab::ScratchEnum.GAMMA;

annotation { "Feature Type Name" : "ZZ namespaced enum parameter" }
export const namespacedEnumParameter = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        definition.choice is Tab::ScratchEnum;
    }
    {
    });

// expect: unknown-identifier @ 11
// expect: unknown-identifier @ 12
// expect: call-arity @ 13
// expect: unknown-enum-member @ 15
// expect: enum-parameter-not-exported @ 21
// expect: precondition-analysis-failed @ 18
