FeatureScript 3132;
import(path : "onshape/std/geometry.fs", version : "3132.0");

// CHECK 46c: the namespaced import of another tab of this document that exists and is committed.
// WHY: the namespaced import of another tab that exists and is committed (`NS::import(path : "<element id>", version
//      : "<microversion>")`), the form the registry called "not tested": valid and invalid uses through the
//      namespace, and [V] the same element id with a version that does not exist.
// LINTER (baseline): nothing: a namespaced import stays opaque for the linter even when its file resolves ([V]
//      resolves to the same file: the linter does not read the version).
// OBSERVE: per line: colour, text.
// LINTER: three findings, the same three Onshape marks: `unknown-identifier` at [E] ("Variable T46::scratchHidden
//         not found.") and at [G] ("Variable T46::noSuchMember46 not found."), and `call-arity` at [I] ("Function
//         T46::scratchFunction with 2 argument(s) not found"). The tab's own `scratchPlain`, `scratchFunction` and
//         `ScratchEnum` resolve, so [B], [D] and [F] are silent. [V] [J]: the version is not read, so the names
//         resolve there too.
// DECISION: the namespaced import of another tab that exists is silent in Onshape, and its exported names resolve
//           through the namespace ([B] [D] [F]); a member the tab does not export is a red error at module level,
//           "Variable T46::x not found." and "Function T46::x with 2 argument(s) not found" ([E] [G] [I]). The
//           linter reports the same three, with Onshape's wording, since it reads a namespaced import that
//           resolves like a plain one. [V] [J]: an import of the same element with a version that does not exist
//           gives no marker, and the names resolve.

T46::import(path : "496837450ae53b0b1f5abc67", version : "01109f44d50273e22eacc247");    // [A]
T46v::import(path : "496837450ae53b0b1f5abc67", version : "000000000000000000000000");   // [V] the same element, a version that does not exist

const USES_NS_46 = T46::scratchPlain;                  // [B] an exported constant through the namespace
const USES_NS_FN_46 = T46::scratchFunction(1);         // [D] an exported function through the namespace
const USES_NS_MEMBER_46 = T46::ScratchEnum.BETA;       // [F] a member of the exported enum through the namespace
const USES_NS_HIDDEN_46 = T46::scratchHidden;          // [E] a constant the tab does not export
const USES_NS_MISSING_46 = T46::noSuchMember46;        // [G] a name the tab does not have
const USES_NS_ARITY_46 = T46::scratchFunction(1, 2);   // [I] an exported function, wrong arity
const USES_NS_BADVERSION_46 = T46v::scratchPlain;      // [J] through the import of the version that does not exist

annotation { "Feature Type Name" : "ZZ chk46c" }
export const chk46c = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        println(USES_NS_46 ~ USES_NS_FN_46 ~ USES_NS_MEMBER_46 ~ USES_NS_HIDDEN_46 ~ USES_NS_MISSING_46 ~ USES_NS_ARITY_46 ~ USES_NS_BADVERSION_46);
    });
