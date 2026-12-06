// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/tokens.html (Tokens and Keywords: "Assignment operators are = += -= *= /= ^= %= ||= &&= ??= ~="). Written for this repo: the assignment operators no other pass fixture used.
// expect: none
FeatureScript 2960;

export function compound(flags is map) returns map
{
    var power = 2;
    power ^= 3;
    var any = false;
    any ||= flags.a == true;
    var all = true;
    all &&= flags.b == true;
    var name = flags.name;
    name ??= "unnamed";
    var m = { "count" : 1 };
    m.count ^= 2;
    m["label"] ??= "none";
    return { "power" : power, "any" : any, "all" : all, "name" : name, "m" : m };
}
