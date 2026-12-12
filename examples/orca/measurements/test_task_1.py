#!/usr/bin/env python3
"""Task 1 regression tests; run from any directory with Python 3."""

import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import unittest

REPO = Path(__file__).resolve().parents[3]
TOOLS = REPO / "examples" / "orca" / "tools"
RUN_LINT = TOOLS / "run_lint.py"
EXTRACTOR = TOOLS / "extract_finger_measurements.py"
CHECKER = TOOLS / "check_finger_measurements.py"
OCP_PYTHON = Path("/tmp/orca-venv/bin/python")


def sample_cut(axis, bounds, fraction):
    position = bounds[0] + (bounds[1] - bounds[0]) * fraction / 4
    samples = []
    for k in range(9):
        point = [float(k), float(k + 1), float(k + 2)]
        point[{"x": 0, "y": 1, "z": 2}[axis]] = position
        samples.append(point)
    return {
        "axis": axis,
        "position": position,
        "edges": [{"curve": "GeomAbs_Line", "samples": samples}],
    }


def sample_record(name="part one"):
    return {
        "name": name,
        "volume_mm3": 12.5,
        "bbox_mm": [0.0, 1.0, 2.0, 4.0, 6.0, 10.0],
        "surface_counts": {"plane": 2},
        "planes": [],
        "cylinders": [],
        "cones": [],
        "toroids": [],
        "sections": {
            axis: [sample_cut(axis, bounds, fraction) for fraction in (1, 2, 3)]
            for axis, bounds in {"x": (0.0, 4.0), "y": (1.0, 6.0), "z": (2.0, 10.0)}.items()
        },
        "ordered_planar_wires": [],
    }


class CheckerTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.path = Path(self.temp.name) / "measurements.json"

    def tearDown(self):
        self.temp.cleanup()

    def check(self, records, *expected):
        self.path.write_text(json.dumps(records), encoding="utf-8")
        command = [sys.executable, "-I", str(CHECKER), str(self.path)]
        for name in expected:
            command += ["--name", name]
        return subprocess.run(command, text=True, capture_output=True, check=False)

    def test_valid_record_and_repeatable_names_pass(self):
        result = self.check([sample_record("one"), sample_record("two")], "one", "two")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("2 records", result.stdout)

    def test_invalid_geometry_and_coverage_are_rejected(self):
        cases = []
        record = sample_record()
        record["volume_mm3"] = 0
        cases.append((record, "positive volume"))
        record = sample_record()
        record["bbox_mm"][3] = -1
        cases.append((record, "ordered bbox"))
        record = sample_record()
        del record["sections"]["y"]
        cases.append((record, "missing section axis y"))
        record = sample_record()
        record["sections"]["x"][0]["edges"][0]["samples"] = []
        cases.append((record, "nine samples"))
        record = sample_record()
        record["sections"]["x"][0]["edges"] = []
        cases.append((record, "empty section axis x"))
        for record, message in cases:
            with self.subTest(message=message):
                result = self.check([record], "part one")
                self.assertNotEqual(result.returncode, 0)
                self.assertIn(message, result.stderr)

        with self.subTest(message="exact source-name coverage"):
            result = self.check([sample_record("actual")], "expected")
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("source-name coverage", result.stderr)
            self.assertIn("expected", result.stderr)
            self.assertIn("actual", result.stderr)


class ExtractorTests(unittest.TestCase):
    def test_repeatable_names_extract_required_geometry(self):
        if not OCP_PYTHON.exists():
            self.skipTest("OpenCASCADE Python environment is unavailable")
        names = ["DP-Free v10", "R-P-PP v22"]
        with tempfile.TemporaryDirectory() as temp:
            output = Path(temp) / "nested" / "measurements.json"
            command = [str(OCP_PYTHON), "-I", str(EXTRACTOR), "--output", str(output)]
            for name in names:
                command += ["--name", name]
            result = subprocess.run(command, cwd=REPO, text=True, capture_output=True, check=False)
            self.assertEqual(result.returncode, 0, result.stderr)
            records = json.loads(output.read_text(encoding="utf-8"))
            self.assertEqual([record["name"] for record in records], names)
            for record in records:
                self.assertGreater(record["volume_mm3"], 0)
                self.assertEqual(len(record["bbox_mm"]), 6)
                self.assertTrue(record["surface_counts"])
                for key in ("planes", "cylinders", "cones", "toroids", "ordered_planar_wires"):
                    self.assertIsInstance(record[key], list)
                self.assertEqual(set(record["sections"]), {"x", "y", "z"})
                for cuts in record["sections"].values():
                    self.assertEqual(len(cuts), 3)
                    for cut in cuts:
                        for edge in cut["edges"]:
                            self.assertEqual(len(edge["samples"]), 9)
            checked = subprocess.run(
                [sys.executable, "-I", str(CHECKER), str(output), "--name", names[0], "--name", names[1]],
                text=True,
                capture_output=True,
                check=False,
            )
            self.assertEqual(checked.returncode, 0, checked.stderr)


class ExtractorCutTests(unittest.TestCase):
    def test_tight_boxes_fill_problematic_thumb_sections(self):
        if not OCP_PYTHON.exists():
            self.skipTest("OpenCASCADE Python environment is unavailable")
        names = ["R-T-DP-NoSensor v19", "T-DP-Skin v24"]
        bounds = {
            "R-T-DP-NoSensor v19": {"x": (-20.0, 20.0), "z": (-20.0, 50.0)},
            "T-DP-Skin v24": {"x": (-20.0, 20.0), "z": (-20.0, 50.0)},
        }
        with tempfile.TemporaryDirectory() as temp:
            output = Path(temp) / "measurements.json"
            command = [str(OCP_PYTHON), "-I", str(EXTRACTOR), "--output", str(output)]
            for name in names:
                command += ["--name", name]
            result = subprocess.run(command, cwd=REPO, text=True, capture_output=True, check=False)
            self.assertEqual(result.returncode, 0, result.stderr)
            records = json.loads(output.read_text(encoding="utf-8"))
            for record in records:
                for axis, (lower, upper) in bounds[record["name"]].items():
                    index = {"x": 0, "y": 1, "z": 2}[axis]
                    self.assertGreater(record["bbox_mm"][index], lower, (record["name"], axis))
                    self.assertLess(record["bbox_mm"][index + 3], upper, (record["name"], axis))
                for axis, cuts in record["sections"].items():
                    for cut in cuts:
                        self.assertGreater(len(cut["edges"]), 0, (record["name"], axis, cut["position"]))
            checked = subprocess.run(
                [sys.executable, "-I", str(CHECKER), str(output), "--name", names[0], "--name", names[1]],
                text=True,
                capture_output=True,
                check=False,
            )
            self.assertEqual(checked.returncode, 0, checked.stderr)


class ConcurrencyTests(unittest.TestCase):
    def test_four_default_invocations_allocate_four_runs_and_index_rows(self):
        log_root = REPO / "examples" / "orca" / "linter-logs"
        token = f"task1-lock-{os.getpid()}"
        slugs = [f"{token}-{letter}" for letter in "abcd"]
        log_root.mkdir(parents=True, exist_ok=True)
        padding = [log_root / f"task1-padding-{os.getpid()}-{number}" for number in range(4000)]
        for path in padding:
            path.touch()
        self.addCleanup(lambda: [path.unlink(missing_ok=True) for path in padding])
        before = {path.name for path in log_root.iterdir()}

        # Release all four interpreters together; padding widens the unlocked
        # scan window so this test reliably distinguishes locking from luck.
        gate_read, gate_write = os.pipe()
        launcher = (
            "import os,sys; os.read(int(sys.argv[1]),1); "
            "os.execv(sys.executable,[sys.executable,sys.argv[2],sys.argv[3]])"
        )
        processes = [
            subprocess.Popen(
                [sys.executable, "-I", "-c", launcher, str(gate_read), str(RUN_LINT), slug],
                cwd=REPO,
                text=True,
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
                pass_fds=(gate_read,),
            )
            for slug in slugs
        ]
        os.close(gate_read)
        os.write(gate_write, b"1234")
        os.close(gate_write)
        results = [process.communicate(timeout=120) + (process.returncode,) for process in processes]
        for slug, (stdout, stderr, returncode) in zip(slugs, results):
            self.assertEqual(returncode, 0, f"{slug}: {stderr}\n{stdout}")
        after = {path.name for path in log_root.iterdir()}
        created = sorted(after - before)
        own_directories = [name for name in created if any(name.endswith("-" + slug) for slug in slugs)]
        self.assertEqual(len(own_directories), 4, f"run directories: {own_directories}")
        self.assertEqual(len(set(own_directories)), 4)
        for name in own_directories:
            self.assertTrue(re.fullmatch(r"\d{3}-task1-lock-\d+-[abcd]", name), name)
            for filename in ("command.txt", "stdout.txt", "stderr.txt", "exit-code.txt", "report.md"):
                self.assertTrue((log_root / name / filename).is_file(), f"{name}/{filename}")

        index_rows = [
            line for line in (log_root / "INDEX.md").read_text(encoding="utf-8").splitlines()
            if any(f"[{slug}]" in line for slug in slugs)
        ]
        self.assertEqual(len(index_rows), 4, f"INDEX rows: {index_rows}")
        indices = []
        for row in index_rows:
            match = re.fullmatch(
                r"\| (\d{3}) \| \[(task1-lock-\d+-[abcd])\]\((\d{3})-\2/report\.md\) \| (\d+) \| (.+) \|",
                row,
            )
            self.assertIsNotNone(match, row)
            self.assertEqual(match.group(1), match.group(3), row)
            self.assertTrue((log_root / f"{match.group(1)}-{match.group(2)}" / "report.md").is_file(), row)
            indices.append(match.group(1))
        self.assertEqual(len(set(indices)), 4, indices)


if __name__ == "__main__":
    unittest.main(verbosity=2)
