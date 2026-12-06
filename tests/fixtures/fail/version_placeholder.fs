// fixture: Onshape-confirmed (FS 3132), onshape-cases 03
// source: https://cad.onshape.com/FsDoc/modules.html (version header) ; https://cad.onshape.com/FsDoc/tokens.html (US-ASCII only outside comments and strings)
// The editor-template placeholder header is rejected by Onshape 3132 with red markers
// "Character '✨' (\u2728) is not a valid token ..." and "missing NUMBER at ';'"
// (the linter reports the first one only).
// expect: version-placeholder @ 7
FeatureScript ✨;
import(path : "onshape/std/common.fs", version : "2960.0");
export function f() returns number { return 1; }
