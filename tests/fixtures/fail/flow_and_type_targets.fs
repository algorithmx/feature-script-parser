// fixture: Onshape-confirmed (FS 3132), checks 02d and 18b [K]
// source: https://cad.onshape.com/FsDoc/syntax.html (Loops); https://cad.onshape.com/FsDoc/variables.html (Variables and constants)
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

export function flowAndTypeTargets()
{
    Vector = 1;
    break;
}

// Expected diagnostics (rule @ line), calibrated against Onshape FS 3132:
// expect: assign-to-type @ 9
// expect: unknown-identifier @ 9
// expect: break-outside-loop @ 10
