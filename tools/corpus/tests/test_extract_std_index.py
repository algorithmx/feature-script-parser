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


if __name__ == "__main__":
    unittest.main()
