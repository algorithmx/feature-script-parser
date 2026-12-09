FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");

// CHECK 46b: companion of 46: the invalid uses under the plain import of the tab.
// WHY: the invalid uses under the plain import of the tab that exists (check 46): a constant it does not export, a
//      name it does not have, a wrong arity, an enum member it does not have. All in the feature body, so that
//      nothing is a module-level error (a red error suppresses every semantic marker).
// LINTER (baseline): `unknown-identifier` for [B] [C], `call-arity` for [D], `unknown-enum-member` for [E].
// OBSERVE: per line: colour, text.
// LINTER: `unknown-identifier` "Variable scratchHidden not found." and "Variable noSuchName46 not found.",
//         `call-arity` "Function scratchFunction with 2 argument(s) not found (overloads take 1)",
//         `unknown-enum-member` "Invalid enum access: ScratchEnum.GAMMA": warnings as Onshape's.
// DECISION: CONFIRMED: through a resolved import of another tab the unknown-name rules give Onshape's texts and
//           colour; a constant without `export` in the tab is "not found" there as here.

import(path : "496837450ae53b0b1f5abc67", version : "01109f44d50273e22eacc247");        // [A]

annotation { "Feature Type Name" : "ZZ chk46b" }
export const chk46b = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        const a = scratchHidden;                      // [B] a constant the tab does not export
        const b = noSuchName46;                       // [C] a name the tab does not have
        const c = scratchFunction(1, 2);              // [D] an exported function, wrong arity
        const d = ScratchEnum.GAMMA;                  // [E] a member the enum does not have
        println(a ~ b ~ c ~ d);
    });
