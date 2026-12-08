FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");
import(path : "onshape/std/sheetMetalUtils.fs", version : "3132.0");

// CHECK 40b: a feature function with three arguments whose constraints are not
//      (context is Context, id is Id, definition is map).
// WHY: onshape-cases 40 [B] recorded the error for the wrong argument count only. The linter's
//      warning for other constraints ("feature function should be ...") was never verified, and it
//      was reported for every feature. The Standard Library at 3132 has one feature with an untyped
//      third parameter (moveFace.fs, `offsetSheetMetalFacesLegacy = defineSheetMetalFeature(
//      function(context is Context, id is Id, definition) ..., {})`), which Onshape runs; it has no
//      annotation, so no marker of a Studio was observed for it.
// OBSERVE: per line: colour, text; whether the precondition is analysed all the same ([B], [O]);
//      whether a feature without "Feature Type Name" is checked ([M], [N], [P]).
// LINTER: the same, as `feature-signature`: a warning at the first argument whose constraint is not the expected one,
//         with Onshape's wording; an error for the wrong count (yellow in Onshape, but the feature is hidden, as
//         onshape-cases 40 [B]), at `function`; nothing without "Feature Type Name". A nonconforming signature gets
//         no feature precondition analysis: the precondition is an ordinary one (a `var` draws no "Unexpected
//         statement"; its variable is "set but not used" there and "not found" in the body). Beyond Onshape's
//         markers: `feature-missing-type-name` (info, a linter convention) for [P].
// DECISION: the signature is checked for a constant with a "Feature Type Name" only (the line of the std's
//           moveFace.fs is clean); three arguments with other constraints are a warning at the argument, the first
//           failing one only, whatever the arguments are named ([C] [D] are clean); a nonconforming signature turns
//           the feature precondition analysis off.

annotation { "Feature Type Name" : "ZZ chk40ba untyped definition" }
export const chk40ba = defineFeature(function(context is Context, id is Id, definition)       // [A]
    precondition
    {
        annotation { "Name" : "A" }
        isLength(definition.a, { (meter) : [0, 1, 2] } as LengthBoundSpec);
    }
    {
        println(definition.a);
    });

annotation { "Feature Type Name" : "ZZ chk40bb untyped definition, var in precondition" }
export const chk40bb = defineFeature(function(context is Context, id is Id, definition)       // [B]
    precondition
    {
        annotation { "Name" : "B" }
        isLength(definition.b, { (meter) : [0, 1, 2] } as LengthBoundSpec);
        var v40b = 1;                                                           // [B2]
    }
    {
        println(definition.b ~ v40b);
    });

annotation { "Feature Type Name" : "ZZ chk40bc third argument named d" }
export const chk40bc = defineFeature(function(context is Context, id is Id, d is map)          // [C]
    precondition
    {
        annotation { "Name" : "C" }
        isLength(d.c, { (meter) : [0, 1, 2] } as LengthBoundSpec);
    }
    {
        println(d.c);
    });

annotation { "Feature Type Name" : "ZZ chk40bd all arguments renamed" }
export const chk40bd = defineFeature(function(c is Context, i is Id, d is map)                 // [D]
    precondition
    {
        annotation { "Name" : "D" }
        isLength(d.d, { (meter) : [0, 1, 2] } as LengthBoundSpec);
    }
    {
        println(d.d);
    });

annotation { "Feature Type Name" : "ZZ chk40be definition is string" }
export const chk40be = defineFeature(function(context is Context, id is Id, definition is string)   // [E]
    precondition
    {
        annotation { "Name" : "E" }
        isLength(definition.e, { (meter) : [0, 1, 2] } as LengthBoundSpec);
    }
    {
        println(definition.e);
    });

annotation { "Feature Type Name" : "ZZ chk40bf context untyped" }
export const chk40bf = defineFeature(function(context, id is Id, definition is map)             // [F]
    precondition
    {
        annotation { "Name" : "F" }
        isLength(definition.f, { (meter) : [0, 1, 2] } as LengthBoundSpec);
    }
    {
        println(definition.f);
    });

annotation { "Feature Type Name" : "ZZ chk40bg id untyped" }
export const chk40bg = defineFeature(function(context is Context, id, definition is map)        // [G]
    precondition
    {
        annotation { "Name" : "G" }
        isLength(definition.g, { (meter) : [0, 1, 2] } as LengthBoundSpec);
    }
    {
        println(definition.g);
    });

annotation { "Feature Type Name" : "ZZ chk40bh definition is anything" }
export const chk40bh = defineFeature(function(context is Context, id is Id, definition is anything)  // [H]
    precondition
    {
        annotation { "Name" : "H" }
        isLength(definition.h, { (meter) : [0, 1, 2] } as LengthBoundSpec);
    }
    {
        println(definition.h);
    });

annotation { "Feature Type Name" : "ZZ chk40bi definition is array" }
export const chk40bi = defineFeature(function(context is Context, id is Id, definition is array) // [I]
    precondition
    {
        annotation { "Name" : "I" }
        isLength(definition.i, { (meter) : [0, 1, 2] } as LengthBoundSpec);
    }
    {
        println(definition.i);
    });

annotation { "Feature Type Name" : "ZZ chk40bj third argument untyped, named d" }
export const chk40bj = defineFeature(function(context is Context, id is Id, d)                  // [J]
    precondition
    {
        annotation { "Name" : "J" }
        isLength(d.j, { (meter) : [0, 1, 2] } as LengthBoundSpec);
    }
    {
        println(d.j);
    });

annotation { "Feature Type Name" : "ZZ chk40bk context is string" }
export const chk40bk = defineFeature(function(context is string, id is Id, definition is map)   // [K]
    precondition
    {
        annotation { "Name" : "K" }
        isLength(definition.k, { (meter) : [0, 1, 2] } as LengthBoundSpec);
    }
    {
        println(definition.k);
    });

annotation { "Feature Type Name" : "ZZ chk40bl context untyped, definition untyped" }
export const chk40bl = defineFeature(function(context, id is Id, definition)                    // [L]
    precondition
    {
        annotation { "Name" : "L" }
        isLength(definition.l, { (meter) : [0, 1, 2] } as LengthBoundSpec);
    }
    {
        println(definition.l);
    });

const chk40bm = defineSheetMetalFeature(function(context is Context, id is Id, definition)   // [M] the std's form (with its defaults map)
    precondition
    {
        isLength(definition.m, { (meter) : [0, 1, 2] } as LengthBoundSpec);
    }
    {
        println(definition.m);
    }, {});

const chk40bn = defineFeature(function(context is Context, id is Id, definition)             // [N] no annotation
    precondition
    {
        isLength(definition.n, { (meter) : [0, 1, 2] } as LengthBoundSpec);
    }
    {
        println(definition.n);
    });

annotation { "Feature Type Name" : "ZZ chk40bo two arguments, var in precondition" }
export const chk40bo = defineFeature(function(context is Context, definition is map)         // [O]
    precondition
    {
        annotation { "Name" : "O" }
        isLength(definition.o, { (meter) : [0, 1, 2] } as LengthBoundSpec);
        var v40o = 1;                                                           // [O2]
    }
    {
        println(definition.o ~ v40o);
    });

annotation { "Name" : "no feature type name" }
export const chk40bp = defineFeature(function(context is Context, id is Id, definition)       // [P] annotation without the key
    precondition
    {
        isLength(definition.p, { (meter) : [0, 1, 2] } as LengthBoundSpec);
    }
    {
        println(definition.p);
    });
