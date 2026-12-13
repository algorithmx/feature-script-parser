# The output schemas

`fs-lint/1` (`fscript lint --format json`) and `fs-check/1` (`fscript check --format json`).
`fscript lint --format sarif` prints SARIF 2.1.0, which has its own shape (one rule per rule
id, one result per finding, with a `partialFingerprints` entry per result). Each `fscript/v1`
fingerprint hashes the rule, file, byte offset and diagnostic message with length-prefixed fields,
so two findings at one location but for different parameters remain distinct.

# `fscript lint --format json`: output schema `fs-lint/1`

The schema is stable: within `fs-lint/1`, fields are only ever added, never renamed or
removed. Consumers should ignore unknown fields.

The Rust types behind it (`fs_lint::Report`, `fs_lint::Diagnostic`) are *serialize-only*:
`Diagnostic` borrows its rule id, category, basis and documentation from the registry
(`&'static str`), so it cannot be built from a runtime string and the report cannot be
deserialized. A consumer of the Rust API reads the JSON (or `serde_json::Value`).

```json
{
  "schema": "fs-lint/1",
  "files": 1,
  "std_dirs": ["/path/to/onshape-std-library-mirror"],
  "std_versions": [2960],
  "diagnostics": [
    {
      "file": "feature.fs",
      "rule": "bound-spec-unit",
      "severity": "error",
      "message": "`(unitless)` has dimension unitless but `LengthBoundSpec` needs length units (...)",
      "line": 11, "column": 38,
      "end_line": 11, "end_column": 48,
      "byte_start": 412, "byte_end": 422,
      "category": "types",
      "basis": "doc-derived",
      "doc": "https://cad.onshape.com/FsDoc/library.html#LengthBoundSpec (...)"
    }
  ],
  "file_errors": [],
  "truncated_files": [],
  "summary": { "error": 1, "warning": 0, "info": 0, "syntax_only_files": 0, "recovered_files": 0, "files_failed": 0, "truncated_files": 0 },
  "coverage": { "std_mode": "std-source", "unresolved_imports": 0, "opaque_operation_helpers": 0, "unverified_kernel_ops": 0 }
}
```

| field | type | meaning |
|---|---|---|
| `schema` | string | always `"fs-lint/1"` for this version |
| `files` | integer | number of `.fs` files linted |
| `std_dirs` | array of strings | Standard Library copies used (explicit or auto-detected); empty when none was found (added in milestone 2) |
| `std_versions` | array of integers or nulls | FeatureScript version of each `std_dirs` entry (highest numeric module header, else the highest `FeatureScriptVersionNumber` member); null when unknown (added in v4) |
| `diagnostics[].file` | string | path as given on the command line (directories are expanded) |
| `diagnostics[].rule` | string | rule id; see `docs/RULES.md` or `fscript rules` |
| `diagnostics[].severity` | `"error"` \| `"warning"` \| `"info"` | effective severity after configuration |
| `diagnostics[].message` | string | human-readable text |
| `line`, `column` | integer, 1-based | start position (columns count bytes) |
| `end_line`, `end_column` | integer, 1-based | end position (exclusive) |
| `byte_start`, `byte_end` | integer | byte offsets into the file |
| `category` | string | `syntax`, `structure`, `scope`, `flow`, `types` or `feature` |
| `basis` | string | `doc-derived`, `unverified` or `convention` (the rule's, see RULES.md), or `std-source` when this finding rests on facts read from the loaded std library's source (added in v4) |
| `doc` | string | the official documentation the rule is based on |
| `file_errors` | array of objects | files that could not be linted: `{"file": ..., "message": ...}` (added in the hardening round) |
| `truncated_files` | array of strings | files whose findings are incomplete: the file has more problems than the parser's diagnostic cap allows (added in the hardening round) |
| `summary.error/warning/info` | integer | counts by effective severity |
| `summary.syntax_only_files` | integer | deprecated, always 0: semantic analysis now runs on recovered trees |
| `summary.recovered_files` | integer | files with hard syntax errors whose semantic findings come from the recovered tree, filtered near the errors (added in milestone 2) |
| `summary.files_failed` | integer | files that could not be linted at all (added in the hardening round) |
| `summary.truncated_files` | integer | files whose findings are incomplete (added in the hardening round) |
| `coverage` | object | offline analysis coverage metadata: `std_mode` (`"std-source"` \| `"doc-index-fallback"` \| `"none"`), `unresolved_imports`, `opaque_operation_helpers`, and `unverified_kernel_ops` (3D kernel ops outside the kernel-free examiner's scope) |

Diagnostics are sorted by file, then by position, then by rule and message.

**A file that could not be linted has no findings.** Its absence from
`diagnostics` is not a clean bill of health: it is in `file_errors`, and the
exit status is `1`. The same holds for a file in `truncated_files`: its
findings are the ones that fit under the cap, not all of them.

Exit status: `0` when there are no `error`-severity diagnostics and no file
could not be linted; `1` when there are any; `2` on a usage error.

Configured Standard Library directories are run state, not evidence that an input was read:
text and JSON retain `std_dirs`/`std_versions` even when every input is skipped. An explicit
`--std` without its directory argument is a usage error on `lint`, `eval`, and `std-check`.

# `fscript lint --format sarif`: run-level failures and metadata

In addition to diagnostic `results`, the single run contains:

| field | meaning |
|---|---|
| `invocations[0].executionSuccessful` | `false` when at least one input could not be linted, otherwise `true`; lint findings alone do not make tool execution unsuccessful |
| `invocations[0].toolExecutionNotifications` | one `error` notification per `file_errors` entry and one `warning` per `truncated_files` entry, each with the input's artifact URI and a message |
| `properties.fscript.std_dirs` / `std_versions` | the same configured Standard Library directories and versions as the JSON report |
| `properties.fscript.recovered_files` / `truncated_files` / `files_failed` | the same run-state counts as the JSON summary |

This preserves missing, unreadable, oversized and truncated input identity, plus recovered-run
metadata, instead of silently dropping them when only `results` is consumed.

# `fscript check --format json`: output schema `fs-check/1`

The syntax checker's own report. The schema is stable: within `fs-check/1`, fields are only
ever added, never renamed or removed. Consumers should ignore unknown fields.

```json
{
  "schema": "fs-check/1",
  "files": 1,
  "diagnostics": [
    {
      "file": "feature.fs",
      "rule": "missing-version-header",
      "severity": "error",
      "message": "Missing FeatureScript version",
      "line": 1, "column": 1,
      "end_line": 1, "end_column": 1,
      "byte_start": 0, "byte_end": 0
    }
  ],
  "file_errors": [],
  "truncated_files": [],
  "summary": { "error": 1, "files_with_errors": 1, "files_failed": 0, "truncated_files": 0 }
}
```

| field | type | meaning |
|---|---|---|
| `schema` | string | always `"fs-check/1"` for this version |
| `files` | integer | number of `.fs` files checked |
| `diagnostics[].file` | string | path as given on the command line (directories are expanded) |
| `diagnostics[].rule` | string | rule id; see `docs/RULES.md` |
| `diagnostics[].severity` | `"error"` | `check` reports the error-severity diagnostics only |
| `diagnostics[].message` | string | human-readable text |
| `line`, `column` | integer, 1-based | start position (columns count bytes) |
| `end_line`, `end_column` | integer, 1-based | end position (exclusive) |
| `byte_start`, `byte_end` | integer | byte offsets into the file |
| `file_errors` | array of objects | files that could not be read: `{"file": ..., "message": ...}` (added in the hardening round) |
| `truncated_files` | array of strings | files whose findings are incomplete (added in the hardening round) |
| `summary.error` | integer | number of diagnostics |
| `summary.files_with_errors` | integer | number of files with at least one |
| `summary.files_failed` | integer | files that could not be read (added in the hardening round) |
| `summary.truncated_files` | integer | files whose findings are incomplete (added in the hardening round) |

The diagnostics are sorted by file, then by position.

Exit status: `0` when no file has an error and no file could not be read; `1`
when one has; `2` on a usage error.
