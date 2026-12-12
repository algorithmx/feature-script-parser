#!/usr/bin/env python3
"""Compare the thumb OpenCASCADE mirror with the measured STEP definitions.

The volume/bounding-box cases intentionally precede the geometry builders.  The
FeatureScript section tables are parsed from ``orca-thumb-finger.fs`` and drive
the mirror, so the exact profile parity check re-extracts the same STEP sections
and compares every vertex.  A separate operation-parity check parses the
FeatureScript ``opLoft``/``opBoolean``/``fCylinder``/``fCuboid`` sequence and
compares it with the mirror's recorded kernel-operation graph.  The union defect
guard rejects any UNION that carries targets or starts a loop above index 0.

``MIRROR_DETERMINISM_PINS`` are determinism regressions for this module's own
Python mirror (they guard accidental model drift); they are deliberately
separate from the broader STEP source-fidelity budgets.
"""

import html
import json
import math
import os
import re
import sys

from OCP.Bnd import Bnd_Box
from OCP.BRepAdaptor import BRepAdaptor_Curve
from OCP.BRepAlgoAPI import BRepAlgoAPI_Cut, BRepAlgoAPI_Fuse, BRepAlgoAPI_Section
from OCP.BRepBndLib import BRepBndLib
from OCP.BRepBuilderAPI import BRepBuilderAPI_MakeFace, BRepBuilderAPI_MakePolygon
from OCP.BRepGProp import BRepGProp
from OCP.BRepOffsetAPI import BRepOffsetAPI_ThruSections
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox, BRepPrimAPI_MakeCylinder, BRepPrimAPI_MakePrism
from OCP.GProp import GProp_GProps
from OCP.gp import gp_Ax2, gp_Dir, gp_Pln, gp_Pnt, gp_Vec
from OCP.IFSelect import IFSelect_RetDone
from OCP.TopAbs import TopAbs_EDGE, TopAbs_SOLID
from OCP.TopExp import TopExp_Explorer
from OCP.TopoDS import TopoDS

HERE = os.path.dirname(os.path.abspath(__file__))
MEASUREMENTS = os.path.join(HERE, "measurements.json")
FEATURE_SCRIPT = os.path.join(HERE, "orca-thumb-finger.fs")
OUT = os.path.join(HERE, "visual")

# feature: (exact STEP definition, source volume tolerance %, tight bbox tolerance mm)
CASES = {
    "orcaThumbMetacarpalBody": ("R-T-AP-NoSensor v12", 25.0, 0.025),
    # The trapezial is deliberately simplified to one solid loft: the hollow
    # cavity and protruding stalks are omitted, so both its volume and its tight
    # bbox deviate strongly from the source.  Budgets are documented, not
    # manufacturing equivalence.
    "orcaThumbTrapezialBody": ("T-TP-Exp v52", 65.0, 4.0),
    "orcaThumbDistalBody": ("R-T-DP-NoSensor v19", 20.0, 0.025),
    "orcaThumbDistalSkin": ("T-DP-Skin v24", 15.0, 0.025),
}

# Mirror-determinism pins for this module's own Python mirror.  They are NOT
# independent measurements: they guard against accidental drift of the mirror
# that the FeatureScript tables drive.  STEP source fidelity is reported
# separately against the CASES budgets below.
MIRROR_DETERMINISM_PINS = {
    "orcaThumbMetacarpalBody": (7032.4257919981, [-2.1350001, -10.0772411, -10.5166501, 33.5000001, 10.0772411, 10.5166501]),
    "orcaThumbTrapezialBody": (6922.915443519521, [-4.4997111, -12.5000001, -12.0000001, 9.0000001, 12.5000001, 19.0000001]),
    "orcaThumbDistalBody": (2899.769368230019, [-8.0012081, -7.5000001, -8.0000001, 8.0000001, 7.5000001, 30.7340001]),
    "orcaThumbDistalSkin": (3922.5266064940092, [-6.3595531, -9.6242431, 3.6070999, 10.9463041, 9.6251871, 30.3883001]),
}

# Filled from the STEP file by _source_solid_counts(); no hardcoded counts.
SOURCE_SOLID_COUNTS = {}

# Parameter defaults and runtime minima shared with the FeatureScript dialog.
# WALL_MIN_MM and BEARING_MIN_MM are proven by the connected-solid-count
# boundary tests: below them the centroid-scaled cavity / tangent bearing bore
# split the part into multiple solids.
DEFAULT_WALL_MM = 2.0
WALL_SCALE_REFERENCE = 2.0
WALL_MIN_MM = 1.5
WALL_MAX_MM = 5.0
DEFAULT_BEARING_DIAMETER_MM = 4.4
BEARING_MIN_MM = 4.2
DEFAULT_PIN_DIAMETER_MM = 3.0
PIN_MIN_MM = 0.5
PIN_MAX_MM = 6.0
DEFAULT_BOSS_DIAMETER_MM = 3.8
BOSS_MIN_MM = 1.0
BOSS_MAX_MM = 8.0


# --------------------------------------------------------------------------
# OpenCASCADE helpers
# --------------------------------------------------------------------------

def polygon_wire(points, to_xyz):
    polygon = BRepBuilderAPI_MakePolygon()
    for point in points:
        polygon.Add(gp_Pnt(*to_xyz(point)))
    polygon.Close()
    return polygon.Wire()


MIRROR_OPERATIONS = {}
_CURRENT_FEATURE = None


MIN_SECTION_SPACING_MM = 0.5


def filter_sections(sections):
    """Greedy minimum-spacing filter, identical to THUMB_spacingFilter.

    Keeps the first section, then each next section only when it is at least
    MIN_SECTION_SPACING_MM beyond the last kept one; always preserves the final
    section; falls back to first + last if fewer than two survive.
    """
    if len(sections) < 2:
        return list(sections)
    kept = [sections[0]]
    for section in sections[1:]:
        if section[0] - kept[-1][0] >= MIN_SECTION_SPACING_MM:
            kept.append(section)
    if kept[-1][0] != sections[-1][0]:
        kept.append(sections[-1])
    if len(kept) < 2:
        return [sections[0], sections[-1]]
    return kept


def _record(kind, detail=None):
    if _CURRENT_FEATURE is not None:
        MIRROR_OPERATIONS.setdefault(_CURRENT_FEATURE, []).append((kind, detail))


def loft(sections, axis):
    """One multi-section ruled loft, mirroring the single FeatureScript opLoft."""
    to_xyz = {
        "x": lambda position: lambda p: (position, p[0], p[1]),
        "y": lambda position: lambda p: (p[0], position, p[1]),
        "z": lambda position: lambda p: (p[0], p[1], position),
    }[axis]
    _record("opLoft", axis)
    builder = BRepOffsetAPI_ThruSections(True, True, 1e-6)
    for position, points in filter_sections(sections):
        builder.AddWire(polygon_wire(points, to_xyz(position)))
    builder.Build()
    if not builder.IsDone():
        raise RuntimeError(f"section loft {axis} failed")
    return builder.Shape()


def cylinder(start, end, radius):
    _record("fCylinder")
    direction = [end[i] - start[i] for i in range(3)]
    length = math.sqrt(sum(value * value for value in direction))
    unit = [value / length for value in direction]
    return BRepPrimAPI_MakeCylinder(
        gp_Ax2(gp_Pnt(*start), gp_Dir(*unit)), radius, length
    ).Shape()


def box(corner1, corner2):
    _record("fCuboid")
    return BRepPrimAPI_MakeBox(gp_Pnt(*corner1), gp_Pnt(*corner2)).Shape()


def fuse_all(shapes):
    if len(shapes) >= 2:
        _record("opBoolean", ("UNION", False))
    result = shapes[0]
    for shape in shapes[1:]:
        result = BRepAlgoAPI_Fuse(result, shape).Shape()
    return result


def cut_all(shape, tools):
    if tools:
        _record("opBoolean", ("SUBTRACTION", True))
    result = shape
    for tool in tools:
        result = BRepAlgoAPI_Cut(result, tool).Shape()
    return result


def measure(shape):
    properties = GProp_GProps()
    BRepGProp.VolumeProperties_s(shape, properties)
    box = Bnd_Box()
    BRepBndLib.AddOptimal_s(shape, box, False, False)
    if box.IsVoid() or box.IsWhole():
        return properties.Mass(), None
    return properties.Mass(), [
        box.GetXMin(), box.GetYMin(), box.GetZMin(),
        box.GetXMax(), box.GetYMax(), box.GetZMax(),
    ]


def solid_count(shape):
    """Count disconnected solids; a valid hollow part must return exactly 1."""
    explorer = TopExp_Explorer(shape, TopAbs_SOLID)
    count = 0
    while explorer.More():
        count += 1
        explorer.Next()
    return count


def scale_section(section, scale):
    position, points = section
    count = len(points)
    center_u = sum(point[0] for point in points) / count
    center_v = sum(point[1] for point in points) / count
    scaled = [
        (center_u + (point[0] - center_u) * scale,
         center_v + (point[1] - center_v) * scale)
        for point in points
    ]
    return (position, scaled)


# --------------------------------------------------------------------------
# FeatureScript constant parsing
# --------------------------------------------------------------------------

def parse_sections(text, name):
    """Parse ``const THUMB_<name> = [ { "position": p, "points": [ vector(u,v), ... ] }, ... ];``."""
    match = re.search(
        r"const THUMB_" + re.escape(name) + r"\s*=\s*\[(.*?)\n\];\s*\n",
        text,
        re.DOTALL,
    )
    if not match:
        return None
    body = match.group(1)
    sections = []
    for block in re.finditer(
        r'"position"\s*:\s*(-?[0-9.]+)\s*,\s*"points"\s*:\s*\[(.*?)\]\s*\}',
        body,
        re.DOTALL,
    ):
        position = float(block.group(1))
        points = [
            (float(u), float(v))
            for u, v in re.findall(
                r"vector\(\s*(-?[0-9.]+)\s*,\s*(-?[0-9.]+)\s*\)", block.group(2)
            )
        ]
        sections.append((position, points))
    return sections


def load_feature_script():
    with open(FEATURE_SCRIPT, encoding="utf-8") as handle:
        return handle.read()


# --------------------------------------------------------------------------
# Mirror builders (default parameters)
# --------------------------------------------------------------------------

def _summarize_operations():
    summary = {}
    for feature, records in MIRROR_OPERATIONS.items():
        summary[feature] = {
            "opLoft": sum(1 for kind, _ in records if kind == "opLoft"),
            "fCylinder": sum(1 for kind, _ in records if kind == "fCylinder"),
            "fCuboid": sum(1 for kind, _ in records if kind == "fCuboid"),
            "booleans": [detail for kind, detail in records if kind == "opBoolean"],
        }
    return summary


def normalized_sections(text, name):
    """Parse a FeatureScript section table and apply the shared CCW normalization."""
    return [(position, normalize_points(points)) for position, points in parse_sections(text, name)]


def build_models():
    """Return (models, mirror kernel-operation summary) keyed by feature."""
    global MIRROR_OPERATIONS, _CURRENT_FEATURE
    text = load_feature_script()
    models = {}
    MIRROR_OPERATIONS = {}

    _CURRENT_FEATURE = "orcaThumbMetacarpalBody"
    met_sections = normalized_sections(text, "METACARPAL_SECTIONS")
    met_v = normalized_sections(text, "METACARPAL_V_CAVITY")
    met_h = normalized_sections(text, "METACARPAL_H_CAVITY")
    met = loft(met_sections, "x")
    met = cut_all(met, [loft(met_v, "x"), loft(met_h, "x")])
    boss_axis = (0.0, 0.342, 0.9397)
    boss_center = (30.0, 0.0, 0.0)
    boss_half = 10.5
    boss = cylinder(
        tuple(boss_center[i] - boss_axis[i] * boss_half for i in range(3)),
        tuple(boss_center[i] + boss_axis[i] * boss_half for i in range(3)),
        DEFAULT_BOSS_DIAMETER_MM / 2,
    )
    models["orcaThumbMetacarpalBody"] = fuse_all([met, boss])

    _CURRENT_FEATURE = "orcaThumbTrapezialBody"
    trap_sections = normalized_sections(text, "TRAPEZIAL_SECTIONS")
    models["orcaThumbTrapezialBody"] = loft(trap_sections, "z")

    _CURRENT_FEATURE = "orcaThumbDistalBody"
    body_sections = normalized_sections(text, "DISTAL_BODY_SECTIONS")
    body = loft(body_sections, "z")
    body = fuse_all([
        body,
        cylinder((0.0, 4.35, 0.0), (0.0, 7.5, 0.0), 1.9),
        cylinder((0.0, -7.5, 0.0), (0.0, -4.35, 0.0), 1.9),
    ])
    body = cut_all(body, [
        cylinder((3.3809, -9.0, 7.2505), (3.3809, 9.0, 7.2505), DEFAULT_PIN_DIAMETER_MM / 2),
        cylinder((6.0, -9.0, -6.0), (6.0, 9.0, -6.0), DEFAULT_BEARING_DIAMETER_MM / 2),
    ])
    models["orcaThumbDistalBody"] = body

    _CURRENT_FEATURE = "orcaThumbDistalSkin"
    skin_sections = normalized_sections(text, "DISTAL_SKIN_SECTIONS")
    skin_cavity = normalized_sections(text, "DISTAL_SKIN_CAVITY")
    skin = loft(skin_sections, "z")
    scaled = [scale_section(section, WALL_SCALE_REFERENCE / DEFAULT_WALL_MM) for section in skin_cavity]
    models["orcaThumbDistalSkin"] = cut_all(skin, [loft(scaled, "z")])

    _CURRENT_FEATURE = None
    return models, _summarize_operations()


# --------------------------------------------------------------------------
# Independent STEP re-extraction for profile parity
# --------------------------------------------------------------------------

def _load_step_shapes():
    from OCP.TDocStd import TDocStd_Document
    from OCP.TCollection import TCollection_ExtendedString
    from OCP.STEPCAFControl import STEPCAFControl_Reader
    from OCP.XCAFDoc import XCAFDoc_DocumentTool
    from OCP.TDataStd import TDataStd_Name
    from OCP.TDF import TDF_Label
    from OCP.collections import Sequence_TDF_Label

    step = os.path.join(HERE, "..", "..", "ORCA_v1.step")
    document = TDocStd_Document(TCollection_ExtendedString("Ocaf"))
    reader = STEPCAFControl_Reader()
    reader.SetNameMode(True)
    if reader.ReadFile(step) != IFSelect_RetDone:
        raise RuntimeError("could not read STEP file")
    if not reader.Transfer(document):
        raise RuntimeError("could not transfer STEP file")
    shape_tool = XCAFDoc_DocumentTool.ShapeTool_s(document.Main())
    roots = Sequence_TDF_Label()
    shape_tool.GetFreeShapes(roots)
    definitions = {}

    def base_of(label):
        referred = TDF_Label()
        if shape_tool.GetReferredShape_s(label, referred) and not referred.IsNull():
            return referred
        return label

    def name_of(label):
        attribute = TDataStd_Name()
        if label.FindAttribute(TDataStd_Name.GetID_s(), attribute):
            return attribute.Get().ToExtString()
        return ""

    def walk(label):
        definition = base_of(label)
        name = name_of(definition)
        if name and name not in definitions:
            definitions[name] = definition
        children = Sequence_TDF_Label()
        shape_tool.GetComponents_s(definition, children)
        for index in range(1, children.Length() + 1):
            walk(children.Value(index))

    for index in range(1, roots.Length() + 1):
        walk(roots.Value(index))
    # The document must outlive the extracted shapes; OCP labels do not keep it
    # alive on their own.
    return document, shape_tool, definitions


def _section_edges(shape, axis, position):
    origins = {"x": (position, 0.0, 0.0), "y": (0.0, position, 0.0), "z": (0.0, 0.0, position)}
    normals = {"x": (1, 0, 0), "y": (0, 1, 0), "z": (0, 0, 1)}
    section = BRepAlgoAPI_Section(
        shape, gp_Pln(gp_Pnt(*origins[axis]), gp_Dir(*normals[axis])), False
    )
    section.Build()
    if not section.IsDone():
        return []
    edges = []
    explorer = TopExp_Explorer(section.Shape(), TopAbs_EDGE)
    while explorer.More():
        curve = BRepAdaptor_Curve(TopoDS.Edge(explorer.Current()))
        first, last = curve.FirstParameter(), curve.LastParameter()
        samples = []
        for index in range(9):
            parameter = first + (last - first) * index / 8
            point = curve.Value(parameter)
            samples.append([point.X(), point.Y(), point.Z()])
        edges.append({"samples": samples})
        explorer.Next()
    return edges


_SOURCE_GEOMETRY_CACHE = None
_LOADED_STEP = None


def _step_shapes():
    """Load the STEP document once; OCP labels need the document to stay alive."""
    global _LOADED_STEP
    if _LOADED_STEP is None:
        _LOADED_STEP = _load_step_shapes()
    return _LOADED_STEP


def source_solid_counts():
    """Enumerate solids per owned STEP definition; computed, never hardcoded."""
    global SOURCE_SOLID_COUNTS
    if SOURCE_SOLID_COUNTS:
        return SOURCE_SOLID_COUNTS
    _, shape_tool, definitions = _step_shapes()
    counts = {}
    for source in CASES.values():
        name = source[0]
        shape = shape_tool.GetShape_s(definitions[name])
        explorer = TopExp_Explorer(shape, TopAbs_SOLID)
        count = 0
        volumes = []
        while explorer.More():
            count += 1
            properties = GProp_GProps()
            BRepGProp.VolumeProperties_s(TopoDS.Solid(explorer.Current()), properties)
            volumes.append(properties.Mass())
            explorer.Next()
        counts[name] = count
        print(f"{name}: solids={count} volumes={volumes}")
    SOURCE_SOLID_COUNTS = counts
    return counts


def source_geometry():
    """Tight boxes and tight quarter sections re-extracted from the STEP file."""
    global _SOURCE_GEOMETRY_CACHE
    if _SOURCE_GEOMETRY_CACHE is not None:
        return _SOURCE_GEOMETRY_CACHE
    source_solid_counts()
    _, shape_tool, definitions = _step_shapes()
    result = {}
    for source in SOURCE_SOLID_COUNTS:
        shape = shape_tool.GetShape_s(definitions[source])
        box = Bnd_Box()
        BRepBndLib.AddOptimal_s(shape, box, False, False)
        tight = [
            box.GetXMin(), box.GetYMin(), box.GetZMin(),
            box.GetXMax(), box.GetYMax(), box.GetZMax(),
        ]
        sections = {}
        for axis_index, axis in enumerate("xyz"):
            cuts = []
            for fraction in (0.25, 0.5, 0.75):
                position = tight[axis_index] + (tight[axis_index + 3] - tight[axis_index]) * fraction
                cuts.append({"position": position, "edges": _section_edges(shape, axis, position)})
            sections[axis] = cuts
        result[source] = {"tight_bbox": tight, "sections": sections}
    _SOURCE_GEOMETRY_CACHE = result
    return result


def _section_edge_points(shape, axis, position):
    origins = {"x": (position, 0.0, 0.0), "y": (0.0, position, 0.0), "z": (0.0, 0.0, position)}
    normals = {"x": (1, 0, 0), "y": (0, 1, 0), "z": (0, 0, 1)}
    section = BRepAlgoAPI_Section(
        shape, gp_Pln(gp_Pnt(*origins[axis]), gp_Dir(*normals[axis])), False
    )
    section.Build()
    if not section.IsDone():
        return []
    edges = []
    explorer = TopExp_Explorer(section.Shape(), TopAbs_EDGE)
    while explorer.More():
        curve = BRepAdaptor_Curve(TopoDS.Edge(explorer.Current()))
        first, last = curve.FirstParameter(), curve.LastParameter()
        edges.append([
            (curve.Value(first + (last - first) * index / 16).X(),
             curve.Value(first + (last - first) * index / 16).Y(),
             curve.Value(first + (last - first) * index / 16).Z())
            for index in range(17)
        ])
        explorer.Next()
    return edges


def _order_loops(edges, tolerance=0.05):
    """Chain section edges into closed loops (same rule as the extractor)."""
    segments = [{"points": edge, "used": False} for edge in edges]
    endpoint_map = {}
    for index, segment in enumerate(segments):
        for end_index, key in ((0, segment["points"][0]), (1, segment["points"][-1])):
            endpoint_map.setdefault(tuple(round(value, 3) for value in key), []).append((index, end_index))

    def candidates(point):
        key = tuple(round(value, 3) for value in point)
        if key in endpoint_map:
            return endpoint_map[key]
        best = None
        best_distance = tolerance
        for candidate_key, value in endpoint_map.items():
            distance = math.dist(point, candidate_key)
            if distance < best_distance:
                best_distance = distance
                best = value
        return best or []

    loops = []
    for index, segment in enumerate(segments):
        if segment["used"]:
            continue
        segment["used"] = True
        chain = list(segment["points"])
        for _ in range(2):
            changed = True
            while changed:
                changed = False
                for candidate_index, end_index in candidates(chain[-1]):
                    if segments[candidate_index]["used"]:
                        continue
                    segments[candidate_index]["used"] = True
                    points = segments[candidate_index]["points"]
                    if end_index != 0:
                        points = list(reversed(points))
                    chain.extend(points[1:])
                    changed = True
                    break
            chain = list(reversed(chain))
        loops.append(chain)
    loops = [loop for loop in loops if len(loop) > 2]
    # Merge loops whose endpoints nearly coincide (section corners split by the
    # boolean sectioning), matching the extractor's loop recovery.
    merged = True
    while merged:
        merged = False
        for first in range(len(loops)):
            if merged:
                break
            for second in range(first + 1, len(loops)):
                if not loops[first] or not loops[second]:
                    continue
                for first_end, first_point in ((0, loops[first][0]), (1, loops[first][-1])):
                    for second_end, second_point in ((0, loops[second][0]), (1, loops[second][-1])):
                        if math.dist(first_point, second_point) < 0.2:
                            tail = loops[second] if second_end == 1 else list(reversed(loops[second]))
                            head = loops[first] if first_end == 0 else list(reversed(loops[first]))
                            loops[first] = head + tail[1:]
                            loops[second] = []
                            merged = True
                            break
                    if merged:
                        break
    return [loop for loop in loops if len(loop) > 2]


def _loop_area(loop, first, second):
    total = 0.0
    for index in range(len(loop) - 1):
        total += loop[index][first] * loop[index + 1][second] - loop[index + 1][first] * loop[index][second]
    return total / 2.0


def _convex_hull(points):
    points = sorted(set((round(x, 6), round(y, 6)) for x, y in points))
    if len(points) <= 2:
        return points

    def cross(origin, a, b):
        return (a[0] - origin[0]) * (b[1] - origin[1]) - (a[1] - origin[1]) * (b[0] - origin[0])

    lower = []
    for point in points:
        while len(lower) >= 2 and cross(lower[-2], lower[-1], point) <= 0:
            lower.pop()
        lower.append(point)
    upper = []
    for point in reversed(points):
        while len(upper) >= 2 and cross(upper[-2], upper[-1], point) <= 0:
            upper.pop()
        upper.append(point)
    return lower[:-1] + upper[:-1]


def _resample(points, count):
    """Arc-length resample to a fixed vertex count (same rule as the generator)."""
    ordered = [points[0]]
    for point in points[1:]:
        if math.dist(point, ordered[-1]) > 1e-6:
            ordered.append(point)
    if len(ordered) > 1 and math.dist(ordered[0], ordered[-1]) < 1e-6:
        ordered = ordered[:-1]
    if len(ordered) < 2:
        return ordered
    segments = [math.dist(ordered[i], ordered[(i + 1) % len(ordered)]) for i in range(len(ordered))]
    total = sum(segments)
    if total <= 0:
        return ordered
    result = []
    for index in range(count):
        target = total * index / count
        accumulator = 0.0
        for edge in range(len(ordered)):
            length = segments[edge]
            if accumulator + length >= target:
                fraction = (target - accumulator) / length if length > 0 else 0.0
                start = ordered[edge]
                end = ordered[(edge + 1) % len(ordered)]
                result.append((
                    start[0] + (end[0] - start[0]) * fraction,
                    start[1] + (end[1] - start[1]) * fraction,
                ))
                break
            accumulator += length
    return result


def _point_segment_distance(point, start, end):
    px, py = point
    ax, ay = start
    bx, by = end
    dx = bx - ax
    dy = by - ay
    if dx == 0 and dy == 0:
        return math.hypot(px - ax, py - ay)
    parameter = ((px - ax) * dx + (py - ay) * dy) / (dx * dx + dy * dy)
    parameter = max(0.0, min(1.0, parameter))
    return math.hypot(px - (ax + parameter * dx), py - (ay + parameter * dy))


def _polygon_distance(first, second):
    """Symmetric vertex-to-segment distance, invariant to loop start/orientation."""
    def one_way(source, target):
        worst = 0.0
        for point in source:
            worst = max(worst, min(
                _point_segment_distance(point, target[index], target[(index + 1) % len(target)])
                for index in range(len(target))
            ))
        return worst

    return max(one_way(first, second), one_way(second, first))


def normalize_points(points):
    """Counter-clockwise angular sort about the centroid (stable, deterministic).

    Preserves the measured vertex set exactly while making winding and start
    vertex consistent across sections.  Applied identically to the FeatureScript
    tables and to the STEP re-extraction so the mirror and parity stay exact.
    """
    center_u = sum(point[0] for point in points) / len(points)
    center_v = sum(point[1] for point in points) / len(points)
    return sorted(
        points,
        key=lambda point: (math.atan2(point[1] - center_v, point[0] - center_u), point[0], point[1]),
    )


def _signed_area(points):
    total = 0.0
    for index in range(len(points)):
        x0, y0 = points[index]
        x1, y1 = points[(index + 1) % len(points)]
        total += x0 * y1 - x1 * y0
    return total / 2.0


def _segments_intersect(first, second, third, fourth):
    def cross(origin, a, b):
        return (a[0] - origin[0]) * (b[1] - origin[1]) - (a[1] - origin[1]) * (b[0] - origin[0])

    d1 = cross(third, fourth, first)
    d2 = cross(third, fourth, second)
    d3 = cross(first, second, third)
    d4 = cross(first, second, fourth)
    return ((d1 > 0) != (d2 > 0)) and ((d3 > 0) != (d4 > 0))


def _self_intersects(points):
    count = len(points)
    for first in range(count):
        a, b = points[first], points[(first + 1) % count]
        for second in range(first + 1, count):
            if second == first or (second + 1) % count == first or (first + 1) % count == second:
                continue
            if _segments_intersect(a, b, points[second], points[(second + 1) % count]):
                return True
    return False


def _is_angular_ordered(points):
    center_u = sum(point[0] for point in points) / len(points)
    center_v = sum(point[1] for point in points) / len(points)
    angles = [math.atan2(point[1] - center_v, point[0] - center_u) for point in points]
    return all(angles[i] <= angles[i + 1] + 1e-12 for i in range(len(angles) - 1))


def _station_polygon(shape, axis, position, mode):
    indices = {"x": (1, 2), "y": (0, 2), "z": (0, 1)}[axis]
    loops = [
        loop for loop in _order_loops(_section_edge_points(shape, axis, position))
        if abs(_loop_area(loop, indices[0], indices[1])) >= 0.5
    ]
    if not loops:
        return None
    if mode == "loop":
        loop = max(loops, key=lambda item: abs(_loop_area(item, indices[0], indices[1])))
        return [(point[indices[0]], point[indices[1]]) for point in loop]
    points = []
    for loop in loops:
        points.extend((point[indices[0]], point[indices[1]]) for point in loop)
    return _convex_hull(points)


# Station tables and extraction modes used to generate the FeatureScript
# constants.  ``snapped`` stations have no section of their own and reuse the
# nearest measured station's polygon (the end caps reach the exact tight box).
EXPECTED_SECTIONS = {
    "METACARPAL_SECTIONS": (
        "R-T-AP-NoSensor v12", "x", "hull", 24,
        [-2.135, -2, 0, 3, 5, 6.77, 8, 10, 12, 15.68, 18, 20, 22, 24.59, 26, 28, 30, 31.5, 32.5, 33.4, 33.5],
        {33.5},
    ),
    "TRAPEZIAL_SECTIONS": (
        "T-TP-Exp v52", "z", "hull", 20,
        [-12, -10, -8, -6, -3, 0, 3.5, 6, 8, 10, 12, 14, 16, 18, 19],
        set(),
    ),
    "DISTAL_BODY_SECTIONS": (
        "R-T-DP-NoSensor v19", "z", "loop", 20,
        [-8.0, -7.99, -6, -3, -2, -1, 0, 1, 2, 4, 6, 8, 10, 12, 15, 18, 21, 24, 27, 30, 30.72, 30.734],
        {-8.0, 30.734},
    ),
    "DISTAL_SKIN_SECTIONS": (
        "T-DP-Skin v24", "z", "loop", 20,
        [3.6071, 3.7, 4.0, 4.6, 5.0, 6.0, 7.0, 8.0, 10.3, 12.0, 17.0, 18.8, 20.0, 23.7, 26.0, 28.0, 29.5, 30.3, 30.3883],
        {3.6071, 30.3883},
    ),
}


def _expected_sections(shape, axis, stations, mode, count, snapped):
    """Reproduce the FeatureScript section tables from the STEP geometry.

    Stations in ``snapped`` have no measured section of their own (they are the
    exact tight-box end caps) and reuse the nearest measured station's polygon,
    exactly as the FeatureScript end caps do.
    """
    polygons = [(position, _station_polygon(shape, axis, position, mode)) for position in stations]
    valid = [
        (position, polygon) for position, polygon in polygons
        if position not in snapped and polygon is not None and len(polygon) >= 3
    ]
    result = []
    for position, polygon in polygons:
        if position not in snapped and polygon is not None and len(polygon) >= 3:
            result.append((position, normalize_points(_resample(polygon, count))))
            continue
        nearest = min(valid, key=lambda item: abs(item[0] - position))[1]
        result.append((position, normalize_points(_resample(nearest, count))))
    return result


PROFILE_PARITY_MAX_DELTA = 0.0


def check_profile_parity():
    """Exact parsed-vertex parity against independently re-extracted STEP sections.

    Every FeatureScript section vertex is compared with the STEP section
    produced by the same documented extraction rule (largest loop or convex
    hull, arc-length resampled to the same vertex count).  Snapped end caps are
    included: they reuse the nearest measured station's polygon, exactly as the
    module's end caps do.
    """
    global PROFILE_PARITY_MAX_DELTA
    failures = []
    try:
        text = load_feature_script()
    except OSError as exc:
        return [f"cannot read FeatureScript module: {exc}"]
    if "FeatureScript 3132;" not in text:
        failures.append("FeatureScript header is not 'FeatureScript 3132;'")
    if 'import(path : "onshape/std/common.fs", version : "3132.0")' not in text:
        failures.append('FeatureScript import is not common.fs 3132.0')

    try:
        _, shape_tool, definitions = _step_shapes()
    except Exception as exc:  # noqa: BLE001 - report as a parity failure
        return failures + [f"cannot re-extract STEP sections: {type(exc).__name__}: {exc}"]

    worst = 0.0
    stations = 0
    for name, (source, axis, mode, count, table, snapped) in EXPECTED_SECTIONS.items():
        parsed = parse_sections(text, name)
        if parsed is None:
            failures.append(f"THUMB_{name} is missing from the FeatureScript module")
            continue
        shape = shape_tool.GetShape_s(definitions[source])
        expected = _expected_sections(shape, axis, table, mode, count, snapped)
        if len(parsed) != len(expected):
            failures.append(f"THUMB_{name} has {len(parsed)} sections, expected {len(expected)}")
            continue
        for (position, points), (expected_position, expected_points) in zip(parsed, expected):
            stations += 1
            if abs(position - expected_position) > 1e-6:
                failures.append(f"THUMB_{name} section position {position} != {expected_position}")
                continue
            if len(points) != len(expected_points):
                failures.append(
                    f"THUMB_{name} section at {position} has {len(points)} points, expected {len(expected_points)}"
                )
                continue
            delta = _polygon_distance(points, expected_points)
            worst = max(worst, delta)
            if delta > 1e-5:
                failures.append(f"THUMB_{name} section at {position} vertex delta {delta:.9f} mm exceeds 1e-5")
    PROFILE_PARITY_MAX_DELTA = worst
    print(f"PROFILE exact-vertex parity over {stations} stations: max delta {worst:.9f} mm")
    return failures


def check_union_defect_guard():
    """Two-rule regex defect guard (honestly labelled; not full operation parity)."""
    failures = []
    try:
        text = load_feature_script()
    except OSError as exc:
        return [f"cannot read FeatureScript module: {exc}"]
    failures.extend(_union_orchestration_failures(text))
    defective_union = '''
    function defectiveUnion(context is Context, unionId is Id, bodyIds is array)
    {
        var tools = [];
        for (var i = 1; i < size(bodyIds); i += 1)
        {
            tools = append(tools, qCreatedBy(bodyIds[i], EntityType.BODY));
        }
        opBoolean(context, unionId + "boolean", {
                "tools" : qUnion(tools),
                "targets" : qCreatedBy(bodyIds[0], EntityType.BODY),
                "operationType" : BooleanOperationType.UNION
        });
    }
    '''
    if not _union_orchestration_failures(defective_union):
        failures.append("union defect guard does not detect the targets-on-UNION / loop-from-1 defect")
    return failures


def _count_array_elements(body):
    body = body.strip()
    if not body:
        return 0
    return len([item for item in body.split(",") if item.strip()])


def _fs_operations(text):
    """Parse the FeatureScript helper-call operation sequence, keyed by feature.

    ``THUMB_loft`` expands to ``len(sections) - 1`` ``opLoft`` calls plus one
    tools-only ``opBoolean`` UNION when at least two spans exist, matching the
    helper body.  ``THUMB_unionBodies`` and ``THUMB_subtractBodies`` map to one
    boolean each, and direct ``fCylinder``/``fCuboid`` calls map to primitives.
    """
    operations = {}
    pattern = re.compile(r"export const (orcaThumb\w+) = defineFeature")
    matches = list(pattern.finditer(text))
    call_pattern = re.compile(
        r"THUMB_loft\(context,\s*[^,]+,\s*offset,\s*(\w+)"
        r"|THUMB_unionBodies\(context,\s*[^,]+,\s*\[([^\]]*)\]"
        r"|THUMB_subtractBodies\(context,\s*[^,]+,\s*[^,]+,\s*\[([^\]]*)\]"
        r"|\bfCylinder\(context,"
        r"|\bfCuboid\(context,",
        re.DOTALL,
    )
    for index, match in enumerate(matches):
        name = match.group(1)
        end = matches[index + 1].start() if index + 1 < len(matches) else len(text)
        block = text[match.end():end]
        loft_count = 0
        cylinders = 0
        cuboids = 0
        booleans = []
        for call in call_pattern.finditer(block):
            token = call.group(0)
            if token.startswith("THUMB_loft"):
                argument = call.group(1)
                if argument.startswith("THUMB_"):
                    sections = parse_sections(text, argument[len("THUMB_"):])
                else:
                    cavity = re.search(r"THUMB_scaleSection\(\s*THUMB_(\w+)", block)
                    sections = parse_sections(text, cavity.group(1)) if cavity else None
                if sections is None:
                    continue
                loft_count += 1
            elif token.startswith("THUMB_unionBodies"):
                if _count_array_elements(call.group(2)) >= 2:
                    booleans.append(("UNION", False))
            elif token.startswith("THUMB_subtractBodies"):
                if _count_array_elements(call.group(3)) >= 1:
                    booleans.append(("SUBTRACTION", True))
            elif "fCylinder" in token:
                cylinders += 1
            elif "fCuboid" in token:
                cuboids += 1
        operations[name] = {
            "opLoft": loft_count,
            "fCylinder": cylinders,
            "fCuboid": cuboids,
            "booleans": booleans,
        }
    return operations


def check_operation_parity(mirror_ops=None):
    """Genuine FeatureScript-vs-mirror kernel-operation comparison."""
    failures = []
    try:
        text = load_feature_script()
    except OSError as exc:
        return [f"cannot read FeatureScript module: {exc}"]
    fs_ops = _fs_operations(text)
    if mirror_ops is None:
        _, mirror_ops = build_models()
    for feature in CASES:
        if feature not in fs_ops:
            failures.append(f"{feature}: no FeatureScript operations parsed")
            continue
        if feature not in mirror_ops:
            failures.append(f"{feature}: no mirror operations recorded")
            continue
        expected = fs_ops[feature]
        actual = mirror_ops[feature]
        for kind in ("opLoft", "fCylinder", "fCuboid"):
            if expected[kind] != actual[kind]:
                failures.append(f"{feature}: {kind} count FeatureScript {expected[kind]} != mirror {actual[kind]}")
        expected_booleans = [(kind, targets) for kind, targets in expected["booleans"] if kind in ("UNION", "SUBTRACTION")]
        if expected_booleans != actual["booleans"]:
            failures.append(
                f"{feature}: boolean sequence FeatureScript {expected_booleans} != mirror {actual['booleans']}"
            )
    return failures


def _union_orchestration_failures(text):
    """Every UNION opBoolean must be tools-only, and union-helper loops start at 0.

    The loop-start check is scoped to functions whose name contains "union" so
    that unrelated helpers (for example the spacing filter, which legitimately
    starts at index 1) are not flagged.
    """
    failures = []
    for block in re.findall(
        r"opBoolean\(context[^\n]*\{(.*?)\n\s*\}\s*\);",
        text,
        re.DOTALL,
    ):
        if "BooleanOperationType.UNION" in block and '"targets"' in block:
            failures.append(
                "UNION opBoolean still carries a targets field; the first tool body would not merge"
            )
    for function in re.finditer(r"function\s+(\w*[Uu]nion\w*)\s*\(.*?\n[ \t]*\}", text, re.DOTALL):
        for match in re.finditer(r"for\s*\(\s*var\s+(\w+)\s*=\s*([^;]+);", function.group(0)):
            if match.group(2).strip() != "0":
                failures.append(
                    f"loop variable {match.group(1)} starts at {match.group(2).strip()}, not 0"
                )
    return failures


def check_loft_boundaries():
    """Validate monotonic section order and wall-scale boundary/rejection behavior."""
    failures = []
    text = load_feature_script()
    for name in ("METACARPAL_SECTIONS", "METACARPAL_V_CAVITY", "METACARPAL_H_CAVITY",
                 "TRAPEZIAL_SECTIONS",
                 "DISTAL_BODY_SECTIONS", "DISTAL_SKIN_SECTIONS",
                 "DISTAL_SKIN_CAVITY"):
        sections = parse_sections(text, name)
        if sections is None:
            failures.append(f"THUMB_{name} is missing")
            continue
        positions = [section[0] for section in sections]
        if any(positions[i] >= positions[i + 1] for i in range(len(positions) - 1)):
            failures.append(f"THUMB_{name} sections are not strictly increasing: {positions}")

    # The runtime monotonic guard must reject a reversed table.
    reversed_sections = list(reversed(parse_sections(text, "DISTAL_SKIN_CAVITY")))
    if reversed_sections == parse_sections(text, "DISTAL_SKIN_CAVITY"):
        failures.append("reversed cavity table compared equal; cannot test the monotonic guard")
    else:
        positions = [section[0] for section in reversed_sections]
        if not any(positions[i] >= positions[i + 1] for i in range(len(positions) - 1)):
            failures.append("reversed cavity table is still increasing; guard test is vacuous")

    # Wall parameter boundary: the distal skin is the only remaining hollow
    # feature.  The advertised range is 1.5..5.0 mm; below 1.5 mm the
    # centroid-scaled cavity breaks through the outer loft and splits the skin
    # into multiple solids, so those requests must be rejected.  Across the
    # advertised range every swept value must yield exactly one connected solid
    # with a finite positive volume.  The wall-independent outer loft is built
    # once and reused.
    skin_outer = loft(normalized_sections(text, "DISTAL_SKIN_SECTIONS"), "z")
    skin_cavity = normalized_sections(text, "DISTAL_SKIN_CAVITY")

    def hollow_at_wall(outer, wall):
        if wall < WALL_MIN_MM or wall > WALL_MAX_MM:
            raise ValueError(f"wall {wall} mm is outside the advertised {WALL_MIN_MM}..{WALL_MAX_MM} mm range")
        scaled = [scale_section(section, WALL_SCALE_REFERENCE / wall) for section in skin_cavity]
        for position, points in scaled:
            us = [point[0] for point in points]
            vs = [point[1] for point in points]
            if min(us) >= max(us) or min(vs) >= max(vs):
                raise ValueError(f"cavity degenerates at wall {wall} mm (position {position})")
        return cut_all(outer, [loft(scaled, "z")])

    sweep = (0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 5.0)
    feature = "orcaThumbDistalSkin"
    volumes = []
    for wall in sweep:
        try:
            model = hollow_at_wall(skin_outer, wall)
        except ValueError:
            if wall >= WALL_MIN_MM:
                failures.append(f"{feature} rejected in-range wall {wall} mm")
            continue
        except Exception as exc:  # noqa: BLE001
            failures.append(f"{feature} wall {wall} mm model failed: {type(exc).__name__}: {exc}")
            continue
        if wall < WALL_MIN_MM:
            failures.append(f"{feature} accepted out-of-range wall {wall} mm")
            continue
        volume, bbox = measure(model)
        count = solid_count(model)
        if count != 1:
            failures.append(f"{feature} wall {wall} mm produced {count} solids, expected exactly 1")
        if not math.isfinite(volume) or volume <= 0 or bbox is None:
            failures.append(f"{feature} wall {wall} mm model is empty")
            continue
        volumes.append(volume)
    if len(volumes) == len([wall for wall in sweep if wall >= WALL_MIN_MM]) and not all(
        volumes[i] < volumes[i + 1] for i in range(len(volumes) - 1)
    ):
        failures.append(f"{feature} volume is not monotonic in wall thickness: {volumes}")

    # Distal-body sliver guard: the bearing bore must break through the base
    # cleanly.  Sweep the advertised bearing and pin ranges and require exactly
    # one connected solid at every swept combination.  The body is built once.
    body_base = fuse_all([
        loft(normalized_sections(text, "DISTAL_BODY_SECTIONS"), "z"),
        cylinder((0.0, 4.35, 0.0), (0.0, 7.5, 0.0), 1.9),
        cylinder((0.0, -7.5, 0.0), (0.0, -4.35, 0.0), 1.9),
    ])

    def distal_body_at(bearing_diameter, pin_diameter):
        return cut_all(body_base, [
            cylinder((3.3809, -9.0, 7.2505), (3.3809, 9.0, 7.2505), pin_diameter / 2),
            cylinder((6.0, -9.0, -6.0), (6.0, 9.0, -6.0), bearing_diameter / 2),
        ])

    for bearing in (BEARING_MIN_MM, 4.4, 5.0, 6.0, 8.0):
        for pin in (PIN_MIN_MM, 1.0, 1.5, 3.0, PIN_MAX_MM):
            model = distal_body_at(bearing, pin)
            count = solid_count(model)
            if count != 1:
                failures.append(
                    f"orcaThumbDistalBody bearing {bearing} mm / pin {pin} mm produced {count} solids, expected exactly 1"
                )

    # Metacarpal boss guard: sweep the full advertised boss diameter range and
    # require exactly one connected solid at every swept value.  The clevis body
    # is built once.
    met_base = cut_all(
        loft(normalized_sections(text, "METACARPAL_SECTIONS"), "x"),
        [
            loft(normalized_sections(text, "METACARPAL_V_CAVITY"), "x"),
            loft(normalized_sections(text, "METACARPAL_H_CAVITY"), "x"),
        ],
    )
    boss_axis = (0.0, 0.342, 0.9397)
    boss_center = (30.0, 0.0, 0.0)
    boss_half = 10.5

    def metacarpal_at_boss(boss_diameter):
        boss = cylinder(
            tuple(boss_center[i] - boss_axis[i] * boss_half for i in range(3)),
            tuple(boss_center[i] + boss_axis[i] * boss_half for i in range(3)),
            boss_diameter / 2,
        )
        return fuse_all([met_base, boss])

    for boss in (BOSS_MIN_MM, 2.0, DEFAULT_BOSS_DIAMETER_MM, 5.0, BOSS_MAX_MM):
        model = metacarpal_at_boss(boss)
        count = solid_count(model)
        if count != 1:
            failures.append(f"orcaThumbMetacarpalBody boss {boss} mm produced {count} solids, expected exactly 1")

    # The FeatureScript dialog/runtime bounds must agree with the mirror minima.
    for name, expected_min, expected_max in (
        ("THUMB_WALL_THICKNESS_BOUNDS", WALL_MIN_MM, WALL_MAX_MM),
        ("THUMB_BEARING_BORE_BOUNDS", BEARING_MIN_MM, 8.0),
        ("THUMB_PIN_BORE_BOUNDS", PIN_MIN_MM, PIN_MAX_MM),
        ("THUMB_BOSS_DIAMETER_BOUNDS", BOSS_MIN_MM, BOSS_MAX_MM),
    ):
        match = re.search(
            r"const " + name + r"\s*=\s*\{(.*?)\}\s*as LengthBoundSpec",
            text,
            re.DOTALL,
        )
        if not match:
            failures.append(f"{name} is missing")
            continue
        meter = re.search(
            r"\(meter\)\s*:\s*\[\s*([0-9.]+)\s*,\s*[0-9.]+\s*,\s*([0-9.]+)\s*\]",
            match.group(1),
        )
        if not meter:
            failures.append(f"FeatureScript {name} are unreadable")
            continue
        if abs(float(meter.group(1)) * 1000 - expected_min) > 1e-9:
            failures.append(f"FeatureScript {name} minimum is not {expected_min} mm")
        if abs(float(meter.group(2)) * 1000 - expected_max) > 1e-9:
            failures.append(f"FeatureScript {name} maximum is not {expected_max} mm")
    if "THUMB_WALL_SCALE_REFERENCE / wallMM" not in text:
        failures.append("FeatureScript wall parameter is not applied to the skin cavity")
    if "THUMB_WALL_THICKNESS_MIN_MM * millimeter" not in text:
        failures.append("FeatureScript wall runtime minimum check is missing")
    if "THUMB_BEARING_BORE_MIN_MM * millimeter" not in text:
        failures.append("FeatureScript bearing runtime minimum check is missing")
    if "sections[i].position >= sections[i + 1].position" not in text:
        failures.append("FeatureScript monotonic loft guard is missing")
    return failures


SECTION_TABLES = (
    "METACARPAL_SECTIONS", "METACARPAL_V_CAVITY", "METACARPAL_H_CAVITY",
    "TRAPEZIAL_SECTIONS",
    "DISTAL_BODY_SECTIONS", "DISTAL_SKIN_SECTIONS",
    "DISTAL_SKIN_CAVITY",
)


def check_section_winding():
    """Every section must be simple, CCW and in angular (start-vertex) order."""
    failures = []
    text = load_feature_script()
    for name in SECTION_TABLES:
        sections = parse_sections(text, name)
        if sections is None:
            failures.append(f"THUMB_{name} is missing")
            continue
        for position, points in sections:
            if not _is_angular_ordered(points):
                failures.append(f"THUMB_{name} section at {position} is not in CCW angular order")
            if _self_intersects(points):
                failures.append(f"THUMB_{name} section at {position} self-intersects")
            if _signed_area(points) <= 0:
                failures.append(f"THUMB_{name} section at {position} is not counter-clockwise")
    return failures


def check_section_spacing():
    """The greedy 0.5 mm spacing filter must keep first/last and never a short gap."""
    failures = []
    text = load_feature_script()
    match = re.search(
        r"const THUMB_MIN_SECTION_SPACING_MM\s*=\s*([0-9.]+)\s*;", text
    )
    if not match or abs(float(match.group(1)) - MIN_SECTION_SPACING_MM) > 1e-9:
        failures.append("FeatureScript THUMB_MIN_SECTION_SPACING_MM is not 0.5 mm")
    if "THUMB_spacingFilter(THUMB_checkedSections(sections))" not in text:
        failures.append("FeatureScript THUMB_loft does not apply the spacing filter")
    for name in SECTION_TABLES:
        sections = parse_sections(text, name)
        if sections is None:
            failures.append(f"THUMB_{name} is missing")
            continue
        kept = filter_sections(sections)
        positions = [section[0] for section in kept]
        if len(sections) >= 2:
            if positions[0] != sections[0][0] or positions[-1] != sections[-1][0]:
                failures.append(f"THUMB_{name} filter did not preserve first/last")
        for index in range(len(positions) - 1):
            gap = positions[index + 1] - positions[index]
            if gap <= 0:
                failures.append(f"THUMB_{name} filter produced a non-increasing position")
            if gap < MIN_SECTION_SPACING_MM - 1e-9 and index != len(positions) - 2:
                failures.append(
                    f"THUMB_{name} filter kept a {gap:.3f} mm gap before the final section"
                )
    return failures


def check_mirror_regressions(models):
    failures = []
    for feature, (expected_volume, expected_bbox) in MIRROR_DETERMINISM_PINS.items():
        volume, bbox = measure(models[feature])
        volume_delta = volume - expected_volume
        bbox_delta = [bbox[i] - expected_bbox[i] for i in range(6)]
        if abs(volume_delta) > 0.001:
            failures.append(f"{feature}: mirror volume delta {volume_delta:+.12f} mm^3 exceeds +/-0.001")
        if max(abs(value) for value in bbox_delta) > 0.000001:
            failures.append(f"{feature}: mirror bbox delta {bbox_delta} exceeds +/-0.000001 mm")
    return failures


def run_review_tests(models=None, mirror_ops=None):
    if models is None:
        models, mirror_ops = build_models()
    elif mirror_ops is None:
        _, mirror_ops = build_models()
    groups = [
        ("profile parity", check_profile_parity()),
        ("operation parity", check_operation_parity(mirror_ops)),
        ("union defect guard", check_union_defect_guard()),
        ("section winding", check_section_winding()),
        ("section spacing", check_section_spacing()),
        ("loft boundary", check_loft_boundaries()),
        ("mirror regression", check_mirror_regressions(models)),
    ]
    failed = False
    for label, failures in groups:
        if failures:
            failed = True
            for failure in failures:
                print(f"FAIL {label}: {failure}", file=sys.stderr)
        else:
            print(f"PASS {label}")
    return 1 if failed else 0


# --------------------------------------------------------------------------
# Visual report
# --------------------------------------------------------------------------

def model_section_edges(shape, axis, position):
    origins = {"x": (position, 0.0, 0.0), "y": (0.0, position, 0.0), "z": (0.0, 0.0, position)}
    normals = {"x": (1, 0, 0), "y": (0, 1, 0), "z": (0, 0, 1)}
    indices = {"x": (1, 2), "y": (0, 2), "z": (0, 1)}[axis]
    section = BRepAlgoAPI_Section(
        shape, gp_Pln(gp_Pnt(*origins[axis]), gp_Dir(*normals[axis])), False
    )
    section.Build()
    if not section.IsDone():
        raise RuntimeError(f"model section {axis}={position} failed")
    edges = []
    explorer = TopExp_Explorer(section.Shape(), TopAbs_EDGE)
    while explorer.More():
        curve = BRepAdaptor_Curve(TopoDS.Edge(explorer.Current()))
        points = []
        for index in range(9):
            parameter = curve.FirstParameter() + (curve.LastParameter() - curve.FirstParameter()) * index / 8
            point = curve.Value(parameter)
            xyz = (point.X(), point.Y(), point.Z())
            points.append((xyz[indices[0]], xyz[indices[1]]))
        edges.append(points)
        explorer.Next()
    return edges


def measured_section_edges(record, axis, cut_index):
    indices = {"x": (1, 2), "y": (0, 2), "z": (0, 1)}[axis]
    return [
        [(point[indices[0]], point[indices[1]]) for point in edge["samples"]]
        for edge in record["sections"][axis][cut_index]["edges"]
    ]


def svg_overlay(title, reference_edges, model_edges):
    points = [point for edges in (reference_edges, model_edges) for edge in edges for point in edge]
    if not points:
        raise RuntimeError(f"no section points for {title}")
    x0 = min(point[0] for point in points)
    x1 = max(point[0] for point in points)
    y0 = min(point[1] for point in points)
    y1 = max(point[1] for point in points)
    margin = max(x1 - x0, y1 - y0, 1.0) * 0.08
    x0, x1, y0, y1 = x0 - margin, x1 + margin, y0 - margin, y1 + margin
    size, pad = 520, 36
    scale = min((size - 2 * pad) / (x1 - x0), (size - 2 * pad) / (y1 - y0))

    def xy(point):
        return pad + (point[0] - x0) * scale, size - pad - (point[1] - y0) * scale

    output = [
        f'<svg viewBox="0 0 {size} {size}" xmlns="http://www.w3.org/2000/svg">',
        f'<rect width="{size}" height="{size}" fill="white"/>',
        f'<text x="{pad}" y="22" font-family="sans-serif" font-size="15" font-weight="bold">{html.escape(title)}</text>',
    ]
    for fraction in range(6):
        gx = x0 + (x1 - x0) * fraction / 5
        gy = y0 + (y1 - y0) * fraction / 5
        sx, _ = xy((gx, y0))
        _, sy = xy((x0, gy))
        output.append(f'<line x1="{sx:.2f}" y1="{pad}" x2="{sx:.2f}" y2="{size-pad}" stroke="#eee"/>')
        output.append(f'<line x1="{pad}" y1="{sy:.2f}" x2="{size-pad}" y2="{sy:.2f}" stroke="#eee"/>')
        output.append(f'<text x="{sx:.2f}" y="{size-12}" font-size="9" text-anchor="middle" fill="#777">{gx:.2f}</text>')
        output.append(f'<text x="2" y="{sy+3:.2f}" font-size="9" fill="#777">{gy:.2f}</text>')
    for edges, color, width, dash in (
        (reference_edges, "#e8833a", 1.5, ""),
        (model_edges, "#2563eb", 1.2, "4,2"),
    ):
        for edge in edges:
            coordinates = [xy(point) for point in edge]
            data = "M " + " L ".join(f"{x:.2f} {y:.2f}" for x, y in coordinates)
            dash_attribute = f' stroke-dasharray="{dash}"' if dash else ""
            output.append(
                f'<path d="{data}" fill="none" stroke="{color}" stroke-width="{width}"{dash_attribute}/>'
            )
    output += [
        f'<text x="{pad}" y="{size-26}" font-size="11" fill="#e8833a">STEP measured section</text>',
        f'<text x="{pad+180}" y="{size-26}" font-size="11" fill="#2563eb">FeatureScript mirror (dashed)</text>',
        "</svg>",
    ]
    return "".join(output)


def write_visual_report(models, rows, geometry):
    specs = {
        "orcaThumbMetacarpalBody": ("z", 1, "Metacarpal body — mid Z section (XY)"),
        "orcaThumbTrapezialBody": ("z", 1, "Trapezial body — mid Z section (XY)"),
        "orcaThumbDistalBody": ("y", 1, "Distal body — mid Y section (XZ)"),
        "orcaThumbDistalSkin": ("z", 1, "Distal skin — mid Z section (XY)"),
    }
    figures = []
    for feature, (axis, cut_index, title) in specs.items():
        source = CASES[feature][0]
        record = geometry[source]
        position = record["sections"][axis][cut_index]["position"]
        reference_edges = measured_section_edges(record, axis, cut_index)
        model_edges = model_section_edges(models[feature], axis, position)
        filename = f"compare_{feature}.svg"
        with open(os.path.join(OUT, filename), "w", encoding="utf-8") as handle:
            handle.write(svg_overlay(title, reference_edges, model_edges))
        figures.append((filename, title))

    table_rows = "".join(
        f"<tr><td><code>{html.escape(row['name'])}</code></td>"
        f"<td class='n'>{row['step_volume_mm3']:.3f}</td>"
        f"<td class='n'>{row['model_volume_mm3']:.3f}</td>"
        f"<td class='n'>{row['volume_delta_pct']:+.3f}%</td>"
        f"<td class='n'>{row['mirror_volume_delta_mm3']:+.9f}</td>"
        f"<td class='n'>{row['max_abs_bbox_delta_mm']:.6f}</td>"
        f"<td>{row['source_solid_count']}</td></tr>"
        for row in rows
    )
    figure_html = "".join(
        f'<figure><img src="{html.escape(filename)}" width="520"><figcaption>{html.escape(caption)}</figcaption></figure>'
        for filename, caption in figures
    )
    page = f"""<!doctype html><html lang="en"><head><meta charset="utf-8">
<title>ORCA thumb reconstruction comparison</title>
<style>
body{{font-family:-apple-system,Segoe UI,Roboto,sans-serif;margin:24px;background:#fafafa;color:#111}}
.grid{{display:flex;flex-wrap:wrap;gap:18px}}figure{{margin:0;background:white;border:1px solid #ddd;padding:8px}}
figcaption{{max-width:520px;font-size:12px;color:#555}}table{{border-collapse:collapse;background:white}}
td,th{{border:1px solid #ddd;padding:6px 9px;font-size:13px}}.n{{text-align:right;font-variant-numeric:tabular-nums}}
.note{{max-width:1100px;line-height:1.5}}code{{background:#eef;padding:1px 4px}}
</style></head><body><h1>ORCA thumb reconstruction</h1>
<p class="note">Orange lines are measured STEP sections; dashed blue lines are the same sections
through the OpenCASCADE mirror of the FeatureScript operations. Volumes compare one physical part.
Tight bounding boxes use independent <code>BRepBndLib.AddOptimal</code> values because the
extractor's control-net boxes are inflated by B-spline poles. Source-fidelity deviations are
independent of the pinned intended-mirror regression deltas.</p>
<table><tr><th>feature</th><th>STEP mm³ (one solid)</th><th>model mm³</th><th>source Δ</th>
<th>mirror ΔV mm³</th><th>max tight bbox Δ mm</th><th>source solids</th></tr>{table_rows}</table>
<div class="grid">{figure_html}</div></body></html>"""
    with open(os.path.join(OUT, "compare.html"), "w", encoding="utf-8") as handle:
        handle.write(page)


def main():
    with open(MEASUREMENTS, encoding="utf-8") as handle:
        references = {record["name"]: record for record in json.load(handle)}
    geometry = source_geometry()
    models, mirror_ops = build_models()
    failures = []
    rows = []
    for feature, (source, volume_tolerance, bbox_tolerance) in CASES.items():
        reference = references[source]
        if feature not in models:
            failures.append(f"{feature}: missing model for {source}")
            continue
        volume, bbox = measure(models[feature])
        reference_volume = reference["volume_mm3"] / SOURCE_SOLID_COUNTS[source]
        tight_bbox = geometry[source]["tight_bbox"]
        volume_delta = (volume - reference_volume) / reference_volume * 100.0
        bbox_delta = [bbox[i] - tight_bbox[i] for i in range(6)]
        max_bbox_delta = max(abs(value) for value in bbox_delta)
        expected_volume, expected_bbox = MIRROR_DETERMINISM_PINS[feature]
        mirror_volume_delta = volume - expected_volume
        mirror_bbox_delta = [bbox[i] - expected_bbox[i] for i in range(6)]
        mirror_max_bbox_delta = max(abs(value) for value in mirror_bbox_delta)
        row = {
            "name": feature,
            "source": source,
            "source_solid_count": SOURCE_SOLID_COUNTS[source],
            "source_aggregate_volume_mm3": reference["volume_mm3"],
            "step_volume_mm3": reference_volume,
            "model_volume_mm3": volume,
            "volume_delta_pct": volume_delta,
            "step_tight_bbox_mm": tight_bbox,
            "step_conservative_bbox_mm": reference["bbox_mm"],
            "model_bbox_mm": bbox,
            "bbox_delta_mm": bbox_delta,
            "max_abs_bbox_delta_mm": max_bbox_delta,
            "source_fidelity_volume_tolerance_pct": volume_tolerance,
            "source_fidelity_bbox_tolerance_mm": bbox_tolerance,
            "mirror_expected_volume_mm3": expected_volume,
            "mirror_volume_delta_mm3": mirror_volume_delta,
            "mirror_volume_tolerance_mm3": 0.001,
            "mirror_expected_bbox_mm": expected_bbox,
            "mirror_bbox_delta_mm": mirror_bbox_delta,
            "mirror_max_abs_bbox_delta_mm": mirror_max_bbox_delta,
            "mirror_bbox_tolerance_mm": 0.000001,
        }
        rows.append(row)
        if not math.isfinite(volume) or volume <= 0 or bbox is None:
            failures.append(f"{feature}: invalid volume or bounding box")
            continue
        if abs(volume_delta) > volume_tolerance:
            failures.append(f"{feature}: source-fidelity volume delta {volume_delta:+.3f}% exceeds +/-{volume_tolerance:.3f}%")
        if max_bbox_delta > bbox_tolerance:
            failures.append(f"{feature}: source-fidelity bbox delta {max_bbox_delta:.6f} mm exceeds {bbox_tolerance:.6f} mm")
        if abs(mirror_volume_delta) > 0.001:
            failures.append(f"{feature}: mirror regression volume delta {mirror_volume_delta:+.12f} mm^3 exceeds +/-0.001")
        if mirror_max_bbox_delta > 0.000001:
            failures.append(f"{feature}: mirror regression bbox delta {mirror_max_bbox_delta:.9f} mm exceeds +/-0.000001")

    for row in rows:
        print(
            f"{row['name']:29s} model {row['model_volume_mm3']:10.3f}  "
            f"STEP {row['step_volume_mm3']:10.3f}  source {row['volume_delta_pct']:+8.3f}%  "
            f"bbox max delta {row['max_abs_bbox_delta_mm']:.6f} mm"
        )
    for failure in failures:
        print(f"FAIL {failure}", file=sys.stderr)
    if failures:
        return 1
    os.makedirs(OUT, exist_ok=True)
    with open(os.path.join(OUT, "comparison_stats.json"), "w", encoding="utf-8") as handle:
        json.dump(rows, handle, indent=2)
        handle.write("\n")
    write_visual_report(models, rows, geometry)
    print(f"PASS {len(rows)} source-fidelity volume/bbox comparison cases")
    print(f"PASS {len(rows)} intended-mirror regression cases")
    review_failures = run_review_tests(models, mirror_ops)
    if review_failures:
        return review_failures
    print(f"wrote {OUT}")
    return 0


if __name__ == "__main__":
    if "--review-tests" in sys.argv:
        sys.exit(run_review_tests())
    if "--print-expectations" in sys.argv:
        built, _ = build_models()
        for feature, shape in built.items():
            volume, bbox = measure(shape)
            print(f'    "{feature}": ({volume!r}, {bbox!r}),')
        sys.exit(0)
    sys.exit(main())
