FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 15: (a) a lowercase function name used as a type constraint `var x is vector = ...` (o-rings, v369);
//           (b) `plane(plane(cSys))`, i.e. plane() applied to a Plane (extrude-vertex, v1174); library.html lists plane(CoordSystem), plane(origin, normal), plane(origin, normal, x).
// WHY: baseline linter: error unknown-type `vector` [A] and error call-argument-type [B]; unsure if Onshape treats them as static errors, runtime errors, or accepts them.
// OBSERVE: markers on [A]/[B] and PROBE 15.* (exact exception texts).
function probe(label is string, f)
{
    try
    {
        const v = f();
        var text = try silent ("" ~ v);
        println("PROBE " ~ label ~ " => " ~ (text == undefined ? "<undefined or not printable>" : text));
    }
    catch (e)
    {
        println("PROBE " ~ label ~ " => THROWS");
        println(e);
    }
}
function localPlane(cs is CoordSystem) returns Plane
{
    return plane(plane(cs));                                    // [B]
}

annotation { "Feature Type Name" : "ZZ chk15" }
export const chk15 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        probe("15.var is vector", function() { var v is vector = vector(0, 1) * inch; return v; });         // [A]
        probe("15.plane(plane(cs))", function() { return localPlane(WORLD_COORD_SYSTEM); });                // [B]
        probe("15.plane(cs) control", function() { return plane(WORLD_COORD_SYSTEM); });
    });

// LINTER: the same, as warnings: `expected-type-declaration` "Expected type declaration vector." and
//         `call-argument-type` "Call plane(Plane (map)) does not match plane(CoordSystem)" (the linter's wording:
//         "Call plane(Plane) does not match plane(CoordSystem)"); [A] is yellow in Onshape and runs, [B] throws at
//         run time.
// DECISION: `call-argument-type` is a warning, not an error, for a form Onshape accepts statically.
