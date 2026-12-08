FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 13: `@`-prefixed runtime functions called from user (non-std) code.
// WHY: tokens.html: "Identifiers prefixed with @ are reserved for functions provided by the runtime"; the linter warns builtin-identifier on every use
//      (567 hits in std copies, 97 in 18 third-party models: @size x184 over both, @resize, @floor, @subArray, @indexOf ...). Those models ran at v1420.
// LINTER (baseline): warning builtin-identifier on [A] [B] [C].
// OBSERVE: editor markers (expect none) and PROBE 13.* values (3, a resized array, 2).
// LINTER: clean: nothing for `@`-builtins in user code.
// DECISION: `builtin-identifier` is Info and allow-by-default: the calls work and Onshape shows no marker.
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
annotation { "Feature Type Name" : "ZZ chk13" }
export const chk13 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        probe("13.@size", function() { return @size([1, 2, 3]); });                    // [A]
        probe("13.@resize", function() { return @resize([1], 3, 0); });                // [B]
        probe("13.@floor", function() { return @floor(2.5); });                        // [C]
    });
