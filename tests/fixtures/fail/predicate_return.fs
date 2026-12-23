// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/top-level.html (Predicate declarations, Precondition)
// onshape: calibrated against the account's parser 3149, check 58b (red `return` in a predicate body, wording and position quoted); the bare and the nested form follow the recorded one, the precondition of an ordinary function follows the checks of the rule's two siblings (04b [A] [B]) and the wording "or preconditions"; each has a case in the pending check tests/onshape/pending/59-predicate-return-forms.fs
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");

export predicate isFour(n)
{
    return n == 4;
}

predicate bare(n)
{
    return;
}

predicate nested(n)
{
    if (n > 0)
    {
        return true;
    }
    false;
}

function withPrecondition(x)
    precondition
    {
        return;
    }
{
    return x;
}

// Controls: a function, a function expression a constant holds and a lambda take `return` as functions do.
function fn(n) returns boolean
{
    return n > 0;
}

const held = function(n)
{
    return n > 0;
};

const arrow = (n) =>
{
    return n > 0;
};

// A feature precondition: the feature pass's finding, as for a declaration or an assignment.
annotation { "Feature Type Name" : "ZZ return in a precondition" }
export const f = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        return;
    }
    {
        println(fn(1) ~ held(2) ~ arrow(3) ~ withPrecondition(4) ~ bare(5) ~ nested(6) ~ isFour(7));
    });

// Expected diagnostics (rule @ line), derived from the cited documentation and calibrated as above:
// expect: predicate-return @ 10
// expect: predicate-return @ 15
// expect: predicate-return @ 22
// expect: predicate-return @ 30
// expect: precondition-analysis-failed @ 54
// expect: precondition-unexpected-statement @ 57
