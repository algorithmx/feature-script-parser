// fixture: Onshape-confirmed (FS 3132), onshape-cases 24 (red "Missing FeatureScript version")
// source: https://cad.onshape.com/FsDoc/top-level.html (every Feature Studio starts with FeatureScript <version>;) — severity info, unverified
// expectations: see the `// expect:` lines at the end of this file
export function g() { return 1; }

// Expected diagnostics (rule @ line), derived from the cited documentation and calibrated against Onshape FS 3132 where noted:
// expect: missing-version-header @ 4
