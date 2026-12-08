FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");

// CHECK 46: the plain import of another tab of this document that exists and is committed.
// WHY: the import of another tab of this document that exists and is committed, in the plain form, stood in the
//      not-covered list (the namespaced form: check 46c). The linter resolves such an import by element id (`<element
//      id>.fs` beside the file, here the committed text of Feature Studio 2, a scratch tab created for these checks
//      and deleted after them) and treats its exports as if they were std. [F] is the third part of check 17: an enum
//      supplied by a resolved import of another tab as a parameter type, under a plain import (46d: under `export
//      import`).
// LINTER (baseline): nothing for [B]-[E] (the tab's text resolves the names); `enum-parameter-not-exported` for [F]:
//      the closure counts a plain import as not exporting.
// OBSERVE: per line: colour, text; whether "ZZ chk46" is offered.
// DECISION CRITERIA: a marker where the linter has none, or none where the linter has one, is recorded with the rule;
//      the enum parameter type follows what Onshape marks.
// LINTER: [B]-[E]: nothing; [F]: `enum-parameter-not-exported` "definition.choice: Enum used as parameter type must
//         be exported" with `precondition-analysis-failed` "Nonconforming feature function 'chk46': precondition
//         analysis failed", errors as Onshape's feature is hidden.
// DECISION: CONFIRMED. A plain import of another tab resolves its exported names on both sides and does not put the
//           tab's enum into the importing module's export closure: the marker is the check 11 one, for a user tab as
//           for a std enum. (The tab's own text, in its own studio: "Unused declaration: scratchHidden" at 24:7, as
//           the linter.)

import(path : "8770b48d11b4d96b689411cf", version : "31a68ce87febbccad76e67e9");        // [A]

const USES_PLAIN_46 = scratchPlain;                    // [B] an exported constant
const USES_TEXT_46 = scratchText;                      // [C] an exported string constant
const USES_FN_46 = scratchFunction(1);                 // [D] an exported function, called
const USES_MEMBER_46 = ScratchEnum.ALPHA;              // [E] a member of the exported enum

annotation { "Feature Type Name" : "ZZ chk46" }
export const chk46 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        definition.choice is ScratchEnum;             // [F] the tab's exported enum as a parameter type
    }
    {
        println(USES_PLAIN_46 ~ USES_TEXT_46 ~ USES_FN_46 ~ USES_MEMBER_46);
    });
