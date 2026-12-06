// fixture: doc-derived
// source: https://cad.onshape.com/FsDoc/tokens.html (non-ASCII characters only in comments and string constants)
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
// comment with é is fine
export const OK = "çà va";
export const café = 1;

// Expected diagnostics (rule @ line), derived from the cited documentation:
// expect: non-ascii-outside-literal @ 7
