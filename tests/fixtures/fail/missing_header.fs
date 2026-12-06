// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/top-level.html (every Feature Studio starts with FeatureScript <version>;) — severity info, unverified
// expectations: see the `// expect:` lines at the end of this file
export function g() { return 1; }

// Expected diagnostics (rule @ line), derived from the cited documentation:
// expect: missing-version-header @ 4
