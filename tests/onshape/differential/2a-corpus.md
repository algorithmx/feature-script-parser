# The linter against Onshape on corpus studios (phase 2a)

49 studios of 39 documents, opened read-only on 2026-12-07 (a locked page: the buffer is never set; the notices of the committed source as it is). The same text, fetched through the studio API, was linted with the std mirror and the import map (linter binary sha256 a371b17d1d9ea8bb). Details, notice by notice: `2a-corpus.json`.

| rule | both | linter-only |
|---|---:|---:|
| `unknown-enum-member` | 0 | 12 |
| `unknown-definition-field` | 0 | 8 |
| `parameter-default-type` | 0 | 5 |
| `missing-conditional-definition-field` | 0 | 3 |
| `call-arity` | 0 | 2 |
| `call-argument-type` | 0 | 1 |
| `expected-type-declaration` | 1 | 0 |
| `return-type-mismatch` | 0 | 1 |
| `definition-field-type` | 0 | 1 |
| *(Onshape-only notices, no linter finding)* | | 0 |

Infos: 11 Onshape infos with a linter info on the line, 0 without; 139 linter infos beyond them (by rule: {'bound-spec-legacy-minmax': 71, 'unknown-enum-member': 12, 'missing-definition-field': 12, 'undeclared-definition-parameter': 9, 'unresolved-import': 8, 'unknown-identifier': 8, 'unknown-definition-field': 8, 'unused-declaration': 6, 'unknown-type': 2, 'unreachable-code': 2, 'likely-undeclared-variable': 1}).

## The linter-only findings, classified

| class | findings | rules | what it is |
|---|---:|---|---|
| import pins a microversion the corpus lacks | 16 | `unknown-enum-member` 12, `parameter-default-type` 4 | the import names a microversion of `Spur gear Feature Studio` older than the one pulled (another workspace, header 1576): the enum members were renamed since (`GearInputType.module` is `MODULE`); Onshape loads the pinned one and shows nothing |
| std copy version gap | 8 | `unknown-definition-field` 6, `call-arity` 2 | the std at the file's version had that field or signature; the linter has one std copy (the mirror, v2960) |
| beyond Onshape static (true at run time) | 4 | `unknown-definition-field` 2, `call-argument-type` 1, `return-type-mismatch` 1 | Onshape reports it only at regeneration (the registry's evidence: checks 04, 05, 15) |
| beyond Onshape static (doc-derived; run time not observed) | 4 | `missing-conditional-definition-field` 3, `parameter-default-type` 1 | a rule derived from the documentation; Onshape shows nothing static |
| documentation inaccuracy (D10) | 1 | `definition-field-type` 1 | the documentation index describes the field otherwise than the std source uses it (GRAMMAR_AUDIT D10) |

The linter infos Onshape has no info for, where the v6 round decided something:

* `unused-declaration` (6): Onshape marks an unused declaration from FeatureScript 1948 on (a version search on the text of check 26); these studios are older
* `likely-undeclared-variable` (1): a name no import the linter can read supplies; an info since the triage of phase 4 (Onshape marks none of them here)
* `unresolved-import` (8): every one is an import of a document the session cannot read (403); Onshape shows no notice in the committed studios

