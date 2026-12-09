FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");

// CHECK 51: a `\\u` escape that is half of a surrogate pair.
// WHY: the lexer turns `\\uD83D\\uDE00` into two replacement characters, because a `\\uXXXX` escape
//      names a code point and the pair names one character. tokens.html documents `\\uXXXX`; what
//      Onshape does with a pair was never observed.
// OBSERVE: per line: colour, text; the length of the string the program prints.
// LINTER: nothing: the escape is documented, so the lexer accepts it.
// DECISION: Onshape accepts the pair: the only marker is the yellow "Unused declaration: f51", so
//           the escape is no error. The linter accepted the escape too, but decoded the pair as two
//           replacement characters; tokens.html says the escape is "the same as in Java or
//           JavaScript", where a pair of surrogates names one character, so the lexer now combines
//           them. The value Onshape computes at run time was not observed.
function f51()                      // [A] the declaration Onshape reports as unused
{
    const s = "\uD83D\uDE00";   // [B] the pair, written as two escapes
    const t = "\u00E9";           // [C] one escape, for the comparison
    return size(s) ~ ":" ~ size(t);
}
