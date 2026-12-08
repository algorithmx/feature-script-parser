// CHECK 44: the valid lookup-table form of the documentation (tests/fixtures/pass/soda_lookup_table.fs as it is: header 2960).
// WHY: "the valid lookup-table form" stood in the not-covered list; the linter reports nothing for the file.
// OBSERVE: markers (expect none).
// LINTER: nothing.
// DECISION: the documented form is clean on both sides: no marker from Onshape, no finding from the linter. CONFIRMED
//           silent.// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/uispec.html (Lookup tables) ; header and import added
// expect: none
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");

const ml is ValueWithUnits = centimeter ^ 3;
const oz is ValueWithUnits = 29.5735 * ml;

export const sizeTable = {
        "name" : "region",
        "displayName" : "Region",
        "default" : "EU",
        "entries" : {
            "EU" : {
                "name" : "size",
                "displayName" : "Size",
                "default" : "Medium",
                "entries" : {
                    "Small" : 250 * ml,
                    "Medium" : 350 * ml,
                    "Large" : 500 * ml
                }
            },
            "US" : {
                "name" : "size",
                "displayName" : "Size",
                "default" : "Large",
                "entries" : {
                    "Medium" : 16 * oz,
                    "Large" : 32 * oz,
                    "Supersize" : 64 * oz
                }
            }
        }
    };

annotation { "Feature Type Name" : "Soda" }
export const soda = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Soda size", "Lookup Table" : sizeTable }
        definition.size is LookupTablePath;
    }
    {
        var size is ValueWithUnits = getLookupTable(sizeTable, definition.size);

        fCylinder(context, id + "cylinder1", {
                "bottomCenter" : vector(0, 0, 0) * inch,
                "topCenter" : vector(0, 0, 1) * size ^ (1/3),
                "radius" : size ^ (1/3) / sqrt(PI)
        });
    });
