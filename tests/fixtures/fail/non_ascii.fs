// fixture: Onshape-confirmed (FS 3132), onshape-cases 21 [J] (red "Character 'é' (\u00e9) is not a valid token ...")
// source: https://cad.onshape.com/FsDoc/tokens.html (non-ASCII characters only in comments and string constants)
// expectations: see the `// expect:` lines at the end of this file
FeatureScript 2960;
// comment with é is fine
export const OK = "çà va";
export const café = 1;

// Expected diagnostics (rule @ line), derived from the cited documentation and calibrated against Onshape FS 3132 where noted:
// expect: non-ascii-outside-literal @ 7
