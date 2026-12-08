FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");

// CHECK 23: which types a feature parameter may be declared with — `definition.<p> is T;` in a precondition, one
// feature per candidate type.
// WHY: found while writing check 19: `definition.count is number;` is "definition.count: Unrecognized type" in Onshape and
//      the feature is hidden; the linter accepts any `is T` parameter silently. uispec.html documents boolean, string,
//      enum, Query, array, the quantity predicates and LookupTablePath; the corpus also uses ValueWithUnits,
//      FeatureList, Expression, Path, PartStudioData, Plane, CoordSystem, Vector, box and Transform after `is`.
// OBSERVE: per feature: "definition.<p>: Unrecognized type" (and the summary) or nothing.
// LINTER: the same, as errors (yellow in Onshape, but the feature is hidden), at the type name and with the prefix
//         `definition.<p>: `: `parameter-unrecognized-type` "Unrecognized type"; `parameter-non-enum-type` "Cannot
//         create parameter for non-enum user type T"; `array-parameter-annotation` "Array parameter requires
//         annotation field "Item name""; `array-parameter-without-loop` "Array parameter must be followed by a for
//         loop over its items"; `lookup-table-missing-annotation` "Lookup table has no 'Lookup Table' annotation";
//         `query-parameter-missing-filter` "Missing filter and no ALWAYS_HIDDEN UI hint"; and `unknown-type` "No
//         declaration found for type T." (Onshape's red) where the type is declared nowhere.
// DECISION: a parameter declared with a type Onshape does not recognize is an error that hides the feature, with
//           Onshape's wording, at the type name; the recognized set is what this check shows.

export enum Mode23 { A, B }
annotation { "Feature Type Name" : "ZZ chk23 Number" }
export const chk23Number = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "P" }
        definition.pNumber is number;
    }
    {
        println(definition.pNumber);
    });

annotation { "Feature Type Name" : "ZZ chk23 Map" }
export const chk23Map = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "P" }
        definition.pMap is map;
    }
    {
        println(definition.pMap);
    });

annotation { "Feature Type Name" : "ZZ chk23 Array" }
export const chk23Array = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "P" }
        definition.pArray is array;
    }
    {
        println(definition.pArray);
    });

annotation { "Feature Type Name" : "ZZ chk23 Vector" }
export const chk23Vector = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "P" }
        definition.pVector is Vector;
    }
    {
        println(definition.pVector);
    });

annotation { "Feature Type Name" : "ZZ chk23 Plane" }
export const chk23Plane = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "P" }
        definition.pPlane is Plane;
    }
    {
        println(definition.pPlane);
    });

annotation { "Feature Type Name" : "ZZ chk23 Query" }
export const chk23Query = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "P" }
        definition.pQuery is Query;
    }
    {
        println(definition.pQuery);
    });

annotation { "Feature Type Name" : "ZZ chk23 String" }
export const chk23String = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "P" }
        definition.pString is string;
    }
    {
        println(definition.pString);
    });

annotation { "Feature Type Name" : "ZZ chk23 Boolean" }
export const chk23Boolean = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "P" }
        definition.pBoolean is boolean;
    }
    {
        println(definition.pBoolean);
    });

annotation { "Feature Type Name" : "ZZ chk23 CoordSystem" }
export const chk23CoordSystem = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "P" }
        definition.pCoordSystem is CoordSystem;
    }
    {
        println(definition.pCoordSystem);
    });

annotation { "Feature Type Name" : "ZZ chk23 Box" }
export const chk23Box = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "P" }
        definition.pBox is box;
    }
    {
        println(definition.pBox);
    });

annotation { "Feature Type Name" : "ZZ chk23 Anything" }
export const chk23Anything = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "P" }
        definition.pAnything is anything;
    }
    {
        println(definition.pAnything);
    });

annotation { "Feature Type Name" : "ZZ chk23 ValueWithUnits" }
export const chk23ValueWithUnits = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "P" }
        definition.pValueWithUnits is ValueWithUnits;
    }
    {
        println(definition.pValueWithUnits);
    });

annotation { "Feature Type Name" : "ZZ chk23 LookupTablePath" }
export const chk23LookupTablePath = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "P" }
        definition.pLookupTablePath is LookupTablePath;
    }
    {
        println(definition.pLookupTablePath);
    });

annotation { "Feature Type Name" : "ZZ chk23 FeatureList" }
export const chk23FeatureList = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "P" }
        definition.pFeatureList is FeatureList;
    }
    {
        println(definition.pFeatureList);
    });

annotation { "Feature Type Name" : "ZZ chk23 Expression" }
export const chk23Expression = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "P" }
        definition.pExpression is Expression;
    }
    {
        println(definition.pExpression);
    });

annotation { "Feature Type Name" : "ZZ chk23 Path" }
export const chk23Path = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "P" }
        definition.pPath is Path;
    }
    {
        println(definition.pPath);
    });

annotation { "Feature Type Name" : "ZZ chk23 PartStudioData" }
export const chk23PartStudioData = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "P" }
        definition.pPartStudioData is PartStudioData;
    }
    {
        println(definition.pPartStudioData);
    });

annotation { "Feature Type Name" : "ZZ chk23 Transform" }
export const chk23Transform = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "P" }
        definition.pTransform is Transform;
    }
    {
        println(definition.pTransform);
    });

annotation { "Feature Type Name" : "ZZ chk23 Matrix" }
export const chk23Matrix = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "P" }
        definition.pMatrix is Matrix;
    }
    {
        println(definition.pMatrix);
    });

annotation { "Feature Type Name" : "ZZ chk23 Face" }
export const chk23Face = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "P" }
        definition.pFace is Face;
    }
    {
        println(definition.pFace);
    });

annotation { "Feature Type Name" : "ZZ chk23 Id" }
export const chk23Id = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "P" }
        definition.pId is Id;
    }
    {
        println(definition.pId);
    });

annotation { "Feature Type Name" : "ZZ chk23 Context" }
export const chk23Context = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "P" }
        definition.pContext is Context;
    }
    {
        println(definition.pContext);
    });

annotation { "Feature Type Name" : "ZZ chk23 NoSuchType" }
export const chk23NoSuchType = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "P" }
        definition.pNoSuchType is NoSuchType23;
    }
    {
        println(definition.pNoSuchType);
    });

annotation { "Feature Type Name" : "ZZ chk23 OwnEnum" }
export const chk23OwnEnum = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "P" }
        definition.pOwnEnum is Mode23;
    }
    {
        println(definition.pOwnEnum);
    });
