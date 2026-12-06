// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/exceptions.html (throw of a value or map, rethrow, `try silent`) ; syntax.html (Function call expressions: "x->f(y, z) is equivalent to f(x, y, z)"; "the same conditional cond ? expr1 : expr2 operator"; index assignment `e[0] = 0`). Written for this repo.
// expect: none
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");

function pick(values is array, i is number, fallback) returns map
{
    // Ternary chains, nested in an index and in a map value.
    const n = size(values);
    const j = i < 0 ? 0 : i >= n ? n - 1 : i;
    const m = { "value" : n == 0 ? fallback : values[j], "rest" : j + 1 < n ? values[j + 1] : undefined };
    return m;
}

function nested(table is map, key is string) returns number
{
    // Index on index, on a call result and on a map literal.
    const inner = table[key]["inner"];
    const first = pick([1, 2, 3], 1, 0)["value"];
    const literal = { "a" : [10, 20] }["a"][1];
    return inner[0] + first + literal;
}

function piped(values is array) returns number
{
    // Chained `->` with extra arguments and inside a ternary branch.
    const clamped = values->size()->min(10)->max(0);
    return clamped > 5 ? values->size()->round() : clamped->abs();
}

function guarded(context is Context, x) returns number
{
    try
    {
        if (x == undefined)
        {
            throw regenError("x is undefined");
        }
        if (!(x is number))
        {
            throw { "message" : "x is not a number", "value" : x };
        }
        return x > 0 ? x : -x;
    }
    catch (error)
    {
        try silent
        {
            throw error is map ? error["message"] : error;
        }
        catch (inner)
        {
            return inner is string ? 0 : -1;
        }
    }
}

export function use(context is Context) returns number
{
    var t = { "k" : { "inner" : [1] } };
    t["k"]["inner"][0] = 4;
    t.k.inner = append(t.k.inner, 5);
    return nested(t, "k") + piped([1, 2]) + guarded(context, -2);
}
