FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 12: forms the linter calls "not a visibility condition" / "not a documented feature-parameter form" that shipping models use.
// WHY: 22 `precondition-condition-form` hits (e.g. `definition.endBound == SomeEnum.X` when SomeEnum cannot be resolved because it is imported from another document) and
//      1 `precondition-unrecognized-statement` for the pipe form `definition.roundingPrecision->isReal({ (unitless) : [..] } as RealBoundSpec);` (measure-value, v1389);
//      std copy: predicate call `if (methodIsControlPoints(definition))` and dynamic key `profile[uOrV ~ CONDITION]`.
// LINTER (baseline): info precondition-condition-form [C] [D]; info precondition-unrecognized-statement [B] (and, as a consequence, info undeclared-definition-parameter for `precision`).
// OBSERVE: markers per line, whether the dialog shows/hides Group "ZZ chk12 grp" correctly in the Part Studio (toggle "Mode"), and "precondition analysis failed" notices.
// LINTER: clean: Onshape accepts every form.
// DECISION: the infos the linter had for these forms are gone; what `precondition-condition-form` reports is what
//           check 02c [C7]-[C9] recorded: a comparison that names no parameter in either operand, and a predicate
//           called with an argument count no overload takes.
export enum Mode12 { annotation { "Name" : "A" } A, annotation { "Name" : "B" } B }

const R12 = { (unitless) : [1e-6, 0.001, 1e6] } as RealBoundSpec;

predicate modeIsA(definition is map)
{
    definition.mode == Mode12.A;
}

annotation { "Feature Type Name" : "ZZ chk12" }
export const chk12 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Mode" }
        definition.mode is Mode12;

        annotation { "Name" : "Precision" }
        definition.precision->isReal(R12);                                  // [B] pipe form of isReal(definition.precision, R12)

        if (definition.mode == Mode12.A)                                    // [A] control: documented form
        {
            annotation { "Name" : "Only A" }
            definition.onlyA is boolean;
        }
        if (modeIsA(definition))                                            // [C] predicate call
        {
            annotation { "Name" : "Via predicate" }
            definition.viaPredicate is boolean;
        }
        if (definition["mo" ~ "de"] == Mode12.B)                            // [D] computed key
        {
            annotation { "Name" : "Computed key" }
            definition.computed is boolean;
        }
    }
    {
    }, { mode : Mode12.A, precision : 0.01, onlyA : false, viaPredicate : false, computed : false });
