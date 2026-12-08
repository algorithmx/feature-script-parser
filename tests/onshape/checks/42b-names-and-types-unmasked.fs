FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");
Std42b::import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 42b: the three name/type checks of onshape-case 42, without the parse error that masked them.
// WHY: case 42 [A]-[C] (an unknown type after `is`, an undeclared namespace, an unknown symbol through a
//      std namespace) sat in a file whose line [D] was a parse error (`@internalThing;`), and a parse
//      error suppresses every semantic marker. So `unknown-type`, `unknown-namespace` and
//      `unknown-std-symbol` still carry "not verified", and their wordings ("unknown type `X`") are
//      the linter's own. Check 23 then saw "No declaration found for type X." for an unknown
//      parameter type; this check shows whether that is the general wording.
// OBSERVE: per line: colour, text.
// DECISION CRITERIA: wording and severity of the three rules follow what is seen here.
// LINTER: the same, as errors: `unknown-type` "No declaration found for type X." for a type declared nowhere and for
//         a misspelt builtin type, `unknown-namespace` "Function Missing42b::thing with 0 argument(s) not found" for
//         a missing namespace and `unknown-std-symbol` for a symbol a std namespace does not export (red at module
//         level).
// DECISION: `unknown-type` is an error at module level and in a signature, a warning in a body; the namespaced rules
//           report in Onshape's words.

function inVar()
{
    var a is NoSuchType42b = 5;                       // [A1] `var ... is T`
    return a;
}
export function exposesVar() { return inVar(); }

export function asReturn() returns NoSuchType42b       // [A2] `returns T`
{
    return 5;
}

function inParam(p is NoSuchType42b)                   // [A3] parameter constraint
{
    return p;
}
export function exposesParam() { return inParam(5); }

function inTest(x)
{
    if (x is NoSuchType42b)                            // [A4] `is` test
        return 1;
    return 0;
}
export function exposesTest() { return inTest(5); }

function inCast()
{
    const c = 5 as NoSuchType42b;                      // [A5] `as T`
    return c;
}
export function exposesCast() { return inCast(); }

export const AT_TOP_42B = 5 as NoSuchType42b;          // [A6] at module level

function inMisspelt()
{
    var n is nmuber = 5;                               // [A7] a misspelt standard type
    return n;
}
export function exposesMisspelt() { return inMisspelt(); }

function inNamespace()
{
    return Missing42b::thing();                        // [B] undeclared namespace
}
export function exposesNamespace() { return inNamespace(); }

function inStdNamespace()
{
    return Std42b::noSuchStdFunction();                // [C] unknown symbol through a std namespace
}
export function exposesStdNamespace() { return inStdNamespace(); }

function control(x)
{
    const m is map = {};
    return (x is number) ? 1 : 0;                      // [D] control
}
export function exposesControl() { return control(5); }
