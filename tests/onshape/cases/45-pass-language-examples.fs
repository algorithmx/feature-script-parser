FeatureScript VERSION;
import(path : "onshape/std/common.fs", version : "VERSION.0");

// ===== CASE 45  pass-language-examples  (group PASS, mode S) =====
// QUESTION: PASS: combined language examples from variables/type-tags/top-level/exceptions/syntax pages must show NO errors.
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 45 for what to observe.

export enum LumberSize
{
    TWO_BY_FOUR,
    TWO_BY_SIX,
    TWO_BY_EIGHT
}

export type Lumber typecheck isLumber;

export predicate isLumber(value)
{
    value is map;
    value.size is LumberSize;
    isLength(value.length);
}

export function lumber(size is LumberSize, length is ValueWithUnits)
{
    return { "size" : size, "length" : length } as Lumber;
}

export function fourthPower(x)
{
    const square = x * x;
    return square * square;
}

export function sqrt2(n is number) returns number
precondition n >= 0;
{
    return n ^ 0.5;
}

export predicate canBeUsed(x, y)
{
    x is number;
    if (y is array)
    {
        // Onshape 3132 flags `for (element in y)` without `var` (onshape-cases 45:
        // "Variable element not found or is not a variable."); see
        // fail/onshape_3132_contradictions.fs. `var` added here.
        for (var element in y)
        {
            element is number;
        }
    }
}

export function counter() returns function
{
    const b = new box(0);
    return function() { b[] += 1; return b[]; };
}

export function demo(myMap is map)
{
    var x = undefined;
    var z = x?[1];
    var map4 = undefined;
    var d = map4?.a;
    var b4 = undefined;
    var b5 = b4?[];
    var infinity = inf;
    var b = 2;
    var map3 = {
        one : 1,
        (b) : "two",
        3.5 : "three point five"
    };
    for (var key, value in myMap)
    {
        println("Key: " ~ key ~ ", Value: " ~ value);
    }
    for (var i = 0; i != 10; i += 1)
        println(i);
    const twice = (v is ValueWithUnits) returns ValueWithUnits => v * 2;
    var cascaded = (a => b => c => a * b + c)(4)(5)(6);
    var size = LumberSize.TWO_BY_FOUR;
    var e = try silent (myMap.submapThatMayNotExist.subMapKey);
    try
    {
        println(z ~ d ~ b5 ~ infinity ~ map3 ~ cascaded ~ size ~ e ~ twice(1 * meter));
    }
    catch (err)
    {
        throw err;
    }
    myMap->size()->println();
    return "TWO_BY_FOUR" as LumberSize == LumberSize.TWO_BY_FOUR;
}
