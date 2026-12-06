
// ===== CASE 24  no-header  (group HDR, mode S) =====
// QUESTION: Is a Feature Studio without the `FeatureScript <n>;` header (and without any import) accepted? HEADER VARIANT: replace the entire text with this file.
// Lines ending in a trailing comment of the form  // [letter-in-capitals]  are the lines under test. Record ALL editor markers, tagged or not.
// See MANIFEST.md case 24 for what to observe.

export function c29() returns number { return 1; }             // [A] whole file has no header
