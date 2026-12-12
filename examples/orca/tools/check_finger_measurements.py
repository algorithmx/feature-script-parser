#!/usr/bin/env python3
"""Validate extracted ORCA finger measurements using only the Python stdlib.

Usage::

    python3 -I examples/orca/tools/check_finger_measurements.py PATH \
        --name 'R-I-PP v44' [--name 'I-PP-Skin v3' ...]

``PATH`` is the JSON file written by ``extract_finger_measurements.py``. Each
``--name`` is an exact XCAF STEP definition name. The record set must contain
every expected name exactly once and no other names. Volume, bbox, surface
structure, and ordered wires are validated, and every x/y/z section must have
three non-empty evenly spaced cuts with nine samples per edge. The command exits
0 for a valid file, 1 for validation/read errors, and 2 for command-line usage
errors.
"""

import argparse
from collections import Counter
import json
import math
import sys

AXES = ("x", "y", "z")
AXIS_INDEX = {"x": 0, "y": 1, "z": 2}


def is_number(value):
    return isinstance(value, (int, float)) and not isinstance(value, bool) and math.isfinite(value)


class Validator:
    def __init__(self):
        self.errors = []

    def error(self, label, message):
        self.errors.append(f"{label}: {message}")

    def validate_point(self, point, label):
        if not isinstance(point, list) or len(point) != 3 or not all(is_number(v) for v in point):
            self.error(label, "each sample point must contain three finite coordinates")

    def validate_edges(self, edges, label):
        if not isinstance(edges, list):
            self.error(label, "edges must be a list")
            return
        for edge_index, edge in enumerate(edges):
            edge_label = f"{label} edge {edge_index}"
            if not isinstance(edge, dict):
                self.error(edge_label, "must be an object")
                continue
            samples = edge.get("samples")
            if not isinstance(samples, list) or len(samples) != 9:
                self.error(edge_label, "nine samples per edge required")
                continue
            for sample_index, point in enumerate(samples):
                self.validate_point(point, f"{edge_label} sample {sample_index}")

    def validate_record(self, record, label):
        if not isinstance(record, dict):
            self.error(label, "record must be an object")
            return

        volume = record.get("volume_mm3")
        if not is_number(volume) or volume <= 0:
            self.error(label, "positive volume required (volume_mm3 > 0)")

        bbox = record.get("bbox_mm")
        bbox_valid = isinstance(bbox, list) and len(bbox) == 6 and all(is_number(v) for v in bbox)
        if not bbox_valid or any(bbox[i] > bbox[i + 3] for i in range(3)):
            self.error(label, "ordered bbox required ([xmin, ymin, zmin, xmax, ymax, zmax])")
            bbox_valid = False

        counts = record.get("surface_counts")
        if (not isinstance(counts, dict) or not counts
                or any(not isinstance(key, str) or not key for key in counts)
                or any(not isinstance(value, int) or isinstance(value, bool) or value < 0
                       for value in counts.values())):
            self.error(label, "surface_counts must be a non-empty map of non-negative integer counts")
        elif sum(counts.values()) == 0:
            self.error(label, "surface_counts must contain at least one surface")

        for key in ("planes", "cylinders", "cones", "toroids", "ordered_planar_wires"):
            if not isinstance(record.get(key), list):
                self.error(label, f"{key} must be a list")

        wires = record.get("ordered_planar_wires")
        if isinstance(wires, list):
            for wire_index, wire in enumerate(wires):
                wire_label = f"{label} ordered_planar_wires[{wire_index}]"
                if not isinstance(wire, dict):
                    self.error(wire_label, "must be an object")
                else:
                    self.validate_edges(wire.get("edges"), wire_label)

        sections = record.get("sections")
        if not isinstance(sections, dict):
            self.error(label, "sections must be an object keyed by x, y, z")
            return
        for axis in AXES:
            if axis not in sections:
                self.error(label, f"missing section axis {axis}")
        for axis, cuts in sections.items():
            axis_label = f"{label} section {axis}"
            if axis not in AXES:
                self.error(axis_label, "unexpected section axis")
                continue
            if not isinstance(cuts, list) or len(cuts) != 3:
                self.error(axis_label, "exactly three evenly spaced cuts required")
                continue
            for cut_index, cut in enumerate(cuts):
                cut_label = f"{axis_label} cut {cut_index}"
                if not isinstance(cut, dict):
                    self.error(cut_label, "must be an object")
                    continue
                position = cut.get("position")
                position_valid = is_number(position)
                if not position_valid:
                    self.error(cut_label, "position must be a finite number")
                if cut.get("axis") != axis:
                    self.error(cut_label, f"axis must be {axis!r}")
                edges = cut.get("edges")
                if isinstance(edges, list) and not edges:
                    self.error(axis_label, f"empty section axis {axis} cut {cut_index}")
                if position_valid and bbox_valid:
                    lower, upper = bbox[AXIS_INDEX[axis]], bbox[AXIS_INDEX[axis] + 3]
                    expected = lower + (upper - lower) * (cut_index + 1) / 4
                    tolerance = 1e-6 * max(1.0, abs(expected))
                    if abs(position - expected) > tolerance:
                        self.error(cut_label, "cuts must be evenly spaced at 1/4, 2/4, and 3/4 of the bbox")
                self.validate_edges(cut.get("edges"), cut_label)


def validate(data, expected_names):
    validator = Validator()
    if not isinstance(data, list):
        validator.error("measurements", "top level must be a list of records")
        return validator.errors

    names = []
    for index, record in enumerate(data):
        name = record.get("name") if isinstance(record, dict) else None
        label = repr(name) if isinstance(name, str) and name else f"record {index}"
        if not isinstance(name, str) or not name:
            validator.error(label, "name must be a non-empty string")
        else:
            names.append(name)
        validator.validate_record(record, label)

    actual_counts = Counter(names)
    expected_counts = Counter(expected_names)
    missing = sorted(set(expected_counts) - set(actual_counts))
    unexpected = sorted(set(actual_counts) - set(expected_counts))
    duplicate_records = sorted(name for name, count in actual_counts.items() if count != 1)
    duplicate_expected = sorted(name for name, count in expected_counts.items() if count != 1)
    if missing or unexpected or duplicate_records or duplicate_expected:
        details = []
        if missing:
            details.append("missing=[" + ", ".join(missing) + "]")
        if unexpected:
            details.append("unexpected=[" + ", ".join(unexpected) + "]")
        if duplicate_records:
            details.append("duplicate records=[" + ", ".join(duplicate_records) + "]")
        if duplicate_expected:
            details.append("duplicate --name values=[" + ", ".join(duplicate_expected) + "]")
        validator.error("measurements", "source-name coverage mismatch; " + "; ".join(details))
    return validator.errors


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("path", help="measurement JSON file to validate")
    parser.add_argument(
        "--name", action="append", required=True, metavar="STEP_DEFINITION",
        help="expected exact STEP definition name; repeat once per required record",
    )
    args = parser.parse_args(argv)
    try:
        with open(args.path, encoding="utf-8") as handle:
            data = json.load(handle)
    except (OSError, json.JSONDecodeError) as exc:
        print(f"{args.path}: {exc}", file=sys.stderr)
        return 1

    errors = validate(data, args.name)
    if errors:
        for error in errors:
            print(f"{args.path}: {error}", file=sys.stderr)
        print(f"{args.path}: FAILED with {len(errors)} validation error(s)", file=sys.stderr)
        return 1
    print(f"OK {args.path}: {len(data)} records ({', '.join(args.name)})")
    return 0


if __name__ == "__main__":
    sys.exit(main())
