import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path


SCRIPT = Path(__file__).resolve().parents[2] / "extract_std_index.py"

DOCUMENT = r'''<div class="fs-file">
<h2 id="module-test.fs"></h2>
<p class="node-signature" id="opTest-Context-Id-map">
<span class="fs-symbol-name">opTest</span>
<span class="fs-symbol-descriptor">function</span>
<span class="fs-function-arguments">(context is Context, definition is map)</span>
</p>
<div class="fs-doc-content">
<p>A test operation.</p>
<table><tbody>
<tr class="top-level"><td class="fs-name-column"><code>definition</code></td></tr>
<tr class="subfield">
<td class="fs-name-column"><ul><li><code><span class="field-doc">options</span></code></li></ul></td>
<td class="fs-type-column">map</td><td class="fs-description-column"></td>
</tr>
<tr class="subfield">
<td class="fs-name-column"><ul><ul><li><code><span class="field-doc">child</span></code></li></ul></ul></td>
<td class="fs-type-column">boolean</td>
<td class="fs-description-column"><p><i>Required if <code>enabled</code> is <code>true</code></i></p></td>
</tr>
<tr class="subfield">
<td class="fs-name-column"><ul><li><code><span class="field-doc">sibling</span></code></li></ul></td>
<td class="fs-type-column">string</td><td class="fs-description-column"><p><i>Optional</i></p></td>
</tr>
</tbody></table>
</div>
</div>
'''


class ExtractStdIndexTests(unittest.TestCase):
    def test_nested_fields_keep_their_parent_and_container_optionality(self):
        with tempfile.TemporaryDirectory() as directory:
            source = Path(directory) / "library.html"
            source.write_text(DOCUMENT, encoding="utf-8")
            result = subprocess.run(
                [sys.executable, "-I", str(SCRIPT), str(source)],
                check=True,
                capture_output=True,
                text=True,
            )
        index = json.loads(result.stdout)
        fields = index["modules"]["test.fs"][0]["fields"]["definition"]
        self.assertEqual([field["name"] for field in fields], ["options", "sibling"])
        options = fields[0]
        self.assertEqual(options["requirement"], "optional")
        self.assertEqual(len(options["fields"]), 1)
        child = options["fields"][0]
        self.assertEqual(child["name"], "child")
        self.assertEqual(child["requirement"], "conditional")
        self.assertEqual(child["condition"]["all"][0]["field"], "enabled")
        self.assertEqual(child.get("fields", []), [])
        self.assertEqual(fields[1]["name"], "sibling")

    def test_reexports_are_read_from_the_librarys_source(self):
        with tempfile.TemporaryDirectory() as directory:
            mirror = Path(directory) / "std"
            mirror.mkdir()
            (mirror / "a.fs").write_text(
                'FeatureScript 1;\n'
                '// export import(path : "onshape/std/commented.fs", version : "1");\n'
                'import(path : "onshape/std/plain.fs", version : "1");\n'
                'export import(path : "onshape/std/b.fs", version : "1");\n'
                'export import(path : "onshape/std/c.fs", version : "1");\n',
                encoding="utf-8",
            )
            for name in ("c.fs", "plain.fs", "notes.txt"):
                (mirror / name).write_text("FeatureScript 1;\n", encoding="utf-8")
            # The documentation calls `opThing`, `fThing`, `realFn` and `isThing` functions and
            # `PLAIN` a constant; the source holds two of the callables in constants.
            (mirror / "b.fs").write_text(
                'FeatureScript 1;\n'
                'export const opThing = function(context is Context, id is Id) {};\n'
                'export const fThing = defineFeature(function(context is Context, id is Id, definition is map) {});\n'
                'export function realFn(x) { return x; }\n'
                'predicate isThing(v) { v is map; }\n'
                'export const PLAIN = 3;\n',
                encoding="utf-8",
            )
            index = Path(directory) / "std_index.json"
            kinds = [("opThing", "function"), ("fThing", "function"), ("realFn", "function"), ("isThing", "predicate"), ("PLAIN", "const")]
            documented = {"source": "s", "fetched": "f", "note": "n", "modules": {"a.fs": [], "b.fs": [{"name": n, "kind": k} for n, k in kinds]}}
            index.write_text(json.dumps(documented, indent=0), encoding="utf-8")

            def record(*extra):
                return subprocess.run(
                    [sys.executable, "-I", str(SCRIPT), "--reexports", str(mirror), str(index), *extra],
                    capture_output=True,
                    text=True,
                )

            written = record()
            self.assertEqual(written.returncode, 0, written.stderr)
            recorded = json.loads(index.read_text(encoding="utf-8"))
            # Only a line that starts with `export import` re-exports; a plain import does not.
            self.assertEqual(recorded["reexports"], {"a.fs": ["b.fs", "c.fs"]})
            self.assertEqual(recorded["source_modules"], ["a.fs", "b.fs", "c.fs", "plain.fs"])
            # A documented function or predicate the source exports as a constant: not one the
            # source declares (`realFn`, `isThing`), not a documented constant (`PLAIN`).
            self.assertEqual(recorded["callable_values"], ["fThing", "opThing"])
            self.assertEqual({key: value for key, value in recorded.items() if key not in ("reexports", "source_modules", "callable_values")}, documented)
            self.assertEqual(record("--check").returncode, 0)

            # The copy moved: the record no longer matches it.
            (mirror / "a.fs").write_text("FeatureScript 1;\n", encoding="utf-8")
            self.assertEqual(record("--check").returncode, 1)

            # A file in another format is left alone.
            index.write_text(index.read_text(encoding="utf-8") + "\n", encoding="utf-8")
            self.assertNotEqual(record().returncode, 0)
            self.assertTrue(index.read_text(encoding="utf-8").endswith("}\n"))


if __name__ == "__main__":
    unittest.main()
