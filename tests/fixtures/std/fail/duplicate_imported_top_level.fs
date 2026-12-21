// fixture: Onshape-confirmed (FS 3132; checks 54a-54d, account parser 3149), example-07-drafted-enclosure ("Duplicate top level symbol name 'LENGTH_BOUNDS'")
// source: https://cad.onshape.com/FsDoc/top-level.html
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

export const LENGTH_BOUNDS = 15;
enum meter { LOCAL_ONLY }                     // beside an imported const
enum BodyType { LOCAL_ONLY }                  // beside an imported enum
enum Circle { LOCAL_ONLY }                    // beside an imported type
type inch typecheck isInch;                   // beside an imported const
type Line typecheck isLine;                   // beside an imported type
predicate isInch(v) { v is map; }
predicate isLine(v) { v is map; }

annotation { "Feature Type Name" : "Second" }
export const second = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag" }
        definition.flag is boolean;
    }
    {
        return;
    });

function yard(x) { return x; }                // a function beside an imported const
function Box3d(x) { return x; }               // a function beside an imported type
predicate foot(v) { v is map; }               // a predicate beside an imported const
function canBePlane(x) { return x; }          // a function beside an imported predicate
predicate skSolve(v) { true; }                // a predicate beside an imported function
function skPoint(x) { return x; }             // an overload of an imported function: silent
predicate isInteger(v) { true; }              // an overload of imported predicates: silent

// Expected diagnostics (rule @ line), as Onshape shows them (checks 54a-54d): a declaration that
// duplicates an import is also "Unused declaration" to Onshape; the two overloads are unused alone.
// expect: duplicate-imported-top-level @ 7
// expect: duplicate-imported-top-level @ 8
// expect: duplicate-imported-top-level @ 9
// expect: duplicate-imported-top-level @ 10
// expect: duplicate-imported-top-level @ 11
// expect: duplicate-imported-top-level @ 12
// expect: duplicate-imported-top-level @ 17
// expect: duplicate-imported-top-level @ 27
// expect: duplicate-imported-top-level @ 28
// expect: duplicate-imported-top-level @ 29
// expect: duplicate-imported-top-level @ 30
// expect: duplicate-imported-top-level @ 31
// expect: unused-declaration @ 8
// expect: unused-declaration @ 9
// expect: unused-declaration @ 10
// expect: unused-declaration @ 11
// expect: unused-declaration @ 12
// expect: unused-declaration @ 27
// expect: unused-declaration @ 28
// expect: unused-declaration @ 29
// expect: unused-declaration @ 30
// expect: unused-declaration @ 31
// expect: unused-declaration @ 32
// expect: unused-declaration @ 33
