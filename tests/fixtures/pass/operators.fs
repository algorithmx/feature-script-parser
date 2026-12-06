// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/syntax.html (Operators; Statement types: compound assignment), https://cad.onshape.com/FsDoc/top-level.html (Operator Overloads), https://cad.onshape.com/FsDoc/tokens.html (?? operator)
// Operators no other fixture used (corpus coverage report): *= -= /= %= ~= <= % ??
// and overloads of - / % ^ on a custom type. Precedence per Onshape 3132
// (onshape-cases 13-15): `??` is looser than `||`; `%` takes the sign of its
// second operand.
// expect: none
FeatureScript 2960;

export type Money typecheck isMoney;

export predicate isMoney(value)
{
    value is map;
    value.cents is number;
}

export function money(cents is number) returns Money
{
    return { "cents" : cents } as Money;
}

export operator-(a is Money, b is Money) returns Money
{
    return money(a.cents - b.cents);
}

export operator-(a is Money) returns Money
{
    return money(-a.cents);
}

export operator/(a is Money, n is number) returns Money
{
    return money(a.cents / n);
}

export operator%(a is Money, n is number) returns Money
{
    return money(a.cents % n);
}

export operator^(a is Money, n is number) returns Money
{
    return money(a.cents ^ n);
}

export function compound(x is number) returns number
{
    var y = x;
    y *= 3;
    y -= 1;
    y /= 2;
    y %= 5;
    var s = "n=";
    s ~= y;
    return y;
}

export function comparisons(a is number, b) returns boolean
{
    const limit = b ?? 10;
    return a <= limit && a % 2 == 0;
}

export function coalesce(a, b) returns boolean
{
    // `??` is looser than `||`: this is a ?? (b || true).
    return a ?? b || true;
}

export function moneyOps(a is Money, b is Money) returns Money
{
    const d = a - b;
    const n = -d;
    const q = n / 2;
    const r = q % 3;
    return r ^ 2;
}
