FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");
import(path : "onshape/std/sheetMetalUtils.fs", version : "3132.0");
import(path : "onshape/std/sheetMetalStart.fs", version : "3132.0");
import(path : "onshape/std/partstudioitemtype.gen.fs", version : "3132.0");

// CHECK 20h: the operands a "Filter" may combine at 3132, and what Onshape says of the others.
// WHY: the linter accepted any enum it could see and worded the rejection with a list of its
//      own ("may only combine values of ..."), which Onshape does not print. The std at 3132
//      filters with SMApplicationType (hole.fs, pcbEnd.fs, sheetMetalFormed.fs) and, in
//      frame.fs, with PartStudioItemType.
// OBSERVE: per line: colour, text. The documented operands and those the std filters with
//      ([A] [B] [F] [H] [I]); a module's own enum ([J]); literals and a variable ([D] [K] [L]
//      [N]); a bad operand nested in a compound filter ([E] [M] [O]); a name that is declared
//      nowhere ([E]); a member that does not exist, of each allowed enum ([G1]-[G7]).
// LINTER: the same -- errors where Onshape hides the feature (yellow there), warnings else. `Unhandled enum type X`
//         at a value of another enum; `Invalid filter expression <kind>` at a literal (string, number, array literal,
//         true) or at a variable (variable reference); `Failed operand conversion.` too when the operand is part of a
//         compound filter; `Invalid filter` at the filter. A member that does not exist is `Invalid enum access`, and
//         for EntityType, BodyType and QueryFilterCompound it fails the filter too ([G1] [G2] [G5]). With the std
//         snapshot of 3132 as the std copy the linter gives 53 diagnostics for 53 notices. With the std mirror
//         (v2960), the default, which has no SMApplicationType, [A] [B] [F] [G6] get an info "Variable
//         SMApplicationType not found." that says the std exports the name at 3132 and the copy is older ([G6]: in
//         place of Onshape's "Invalid enum access").
// DECISION: `query-filter-form` takes Onshape's messages; the enums a filter may combine are the documented ones,
//           QueryFilterCompound, SMApplicationType and InContextObject. PartStudioItemType is rejected at 1420 and at
//           3132 alike (the version search in runs/onshape/captures/search-partstudioitemtype-filter.json): no
//           version cutoff.

annotation { "Feature Type Name" : "ZZ chk20ha" }
export const chk20ha = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "A", "Filter" : EntityType.FACE && SMApplicationType.FLEXIBLE_PCB }                // [A]
        definition.a is Query;
    }
    {
    });

annotation { "Feature Type Name" : "ZZ chk20hb" }
export const chk20hb = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "B", "Filter" : EntityType.BODY && ActiveSheetMetal.YES && SMApplicationType.SHEET_METAL && ModifiableEntityOnly.YES } // [B]
        definition.b is Query;
    }
    {
    });

annotation { "Feature Type Name" : "ZZ chk20hc" }
export const chk20hc = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "C", "Filter" : SMProcessType.EXTRUDE }                                            // [C]
        definition.c is Query;
    }
    {
    });

annotation { "Feature Type Name" : "ZZ chk20hd" }
export const chk20hd = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "D", "Filter" : true }                                                             // [D]
        definition.d is Query;
    }
    {
    });

annotation { "Feature Type Name" : "ZZ chk20he" }
export const chk20he = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "E", "Filter" : EntityType.FACE && NoSuchEnum20h.X }                               // [E]
        definition.e is Query;
    }
    {
    });

annotation { "Feature Type Name" : "ZZ chk20hf" }
export const chk20hf = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "F", "Filter" : !SMApplicationType.FLEXIBLE_PCB || EntityType.EDGE }               // [F]
        definition.f is Query;
    }
    {
    });

annotation { "Feature Type Name" : "ZZ chk20hg1" }
export const chk20hg1 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "G1", "Filter" : EntityType.FACE && EntityType.NO_SUCH_MEMBER }                    // [G1]
        definition.g1 is Query;
    }
    {
    });

annotation { "Feature Type Name" : "ZZ chk20hg2" }
export const chk20hg2 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "G2", "Filter" : EntityType.FACE && BodyType.NO_SUCH_MEMBER }                      // [G2]
        definition.g2 is Query;
    }
    {
    });

annotation { "Feature Type Name" : "ZZ chk20hg3" }
export const chk20hg3 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "G3", "Filter" : EntityType.FACE && ActiveSheetMetal.NO_SUCH_MEMBER }              // [G3]
        definition.g3 is Query;
    }
    {
    });

annotation { "Feature Type Name" : "ZZ chk20hg4" }
export const chk20hg4 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "G4", "Filter" : EntityType.FACE && SketchObject.NO_SUCH_MEMBER }                  // [G4]
        definition.g4 is Query;
    }
    {
    });

annotation { "Feature Type Name" : "ZZ chk20hg5" }
export const chk20hg5 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "G5", "Filter" : EntityType.FACE && QueryFilterCompound.NO_SUCH_MEMBER }           // [G5]
        definition.g5 is Query;
    }
    {
    });

annotation { "Feature Type Name" : "ZZ chk20hg6" }
export const chk20hg6 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "G6", "Filter" : EntityType.FACE && SMApplicationType.NO_SUCH_MEMBER }             // [G6]
        definition.g6 is Query;
    }
    {
    });

annotation { "Feature Type Name" : "ZZ chk20hg7" }
export const chk20hg7 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "G7", "Filter" : EntityType.FACE && InContextObject.NO_SUCH_MEMBER }               // [G7]
        definition.g7 is Query;
    }
    {
    });

annotation { "Feature Type Name" : "ZZ chk20hh" }
export const chk20hh = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "H", "Filter" : EntityType.EDGE && InContextObject.NO }                            // [H]
        definition.h is Query;
    }
    {
    });

annotation { "Feature Type Name" : "ZZ chk20hi" }
export const chk20hi = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "I", "Filter" : PartStudioItemType.SKETCH }                                        // [I]
        definition.i is Query;
    }
    {
    });

enum Chk20hEnum20h { A }

annotation { "Feature Type Name" : "ZZ chk20hj" }
export const chk20hj = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "J", "Filter" : Chk20hEnum20h.A }                                                  // [J]
        definition.j is Query;
    }
    {
    });

annotation { "Feature Type Name" : "ZZ chk20hk" }
export const chk20hk = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "K", "Filter" : 1 }                                                                // [K]
        definition.k is Query;
    }
    {
    });

annotation { "Feature Type Name" : "ZZ chk20hl" }
export const chk20hl = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "L", "Filter" : [EntityType.FACE] }                                                // [L]
        definition.l is Query;
    }
    {
    });

annotation { "Feature Type Name" : "ZZ chk20hm" }
export const chk20hm = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "M", "Filter" : EntityType.FACE && SMProcessType.EXTRUDE }                         // [M]
        definition.m is Query;
    }
    {
    });

const CHK20H_F = EntityType.FACE;

annotation { "Feature Type Name" : "ZZ chk20hn" }
export const chk20hn = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "N", "Filter" : CHK20H_F }                                                         // [N]
        definition.n is Query;
    }
    {
    });

annotation { "Feature Type Name" : "ZZ chk20ho" }
export const chk20ho = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "O", "Filter" : EntityType.FACE && true }                                          // [O]
        definition.o is Query;
    }
    {
    });

