#!/usr/bin/env python3
"""Compare OpenCASCADE mirrors of the pinky-finger FeatureScript features.

The two cases are intentionally defined before the builders.  Each case checks
its measured STEP volume and local bounding box, in addition to writing exact
numerical deviations for the work note.  A separate review mode exercises the
union/orchestration guards, the exact FeatureScript/mirror profile and
primitive parity, the monotonic loft boundary and the intended-mirror
regression pins.

Run with::

    /tmp/orca-venv/bin/python -I examples/orca/fingers/pinky/build_visual_comparison.py
    /tmp/orca-venv/bin/python -I examples/orca/fingers/pinky/build_visual_comparison.py --review-tests
"""

import ast
import html
import inspect
import json
import math
import os
import re
import sys
import textwrap

from OCP.Bnd import Bnd_Box
from OCP.BRepClass3d import BRepClass3d_SolidClassifier
from OCP.BRepAdaptor import BRepAdaptor_Curve
from OCP.BRepAlgoAPI import BRepAlgoAPI_Cut, BRepAlgoAPI_Fuse, BRepAlgoAPI_Section
from OCP.BRepBndLib import BRepBndLib
from OCP.BRepBuilderAPI import BRepBuilderAPI_MakeFace, BRepBuilderAPI_MakePolygon
from OCP.BRepGProp import BRepGProp
from OCP.BRepOffsetAPI import BRepOffsetAPI_ThruSections
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox, BRepPrimAPI_MakeCylinder, BRepPrimAPI_MakePrism
from OCP.GProp import GProp_GProps
from OCP.gp import gp_Ax2, gp_Dir, gp_Pln, gp_Pnt, gp_Vec
from OCP.TopAbs import TopAbs_EDGE, TopAbs_IN, TopAbs_SOLID
from OCP.TopExp import TopExp_Explorer
from OCP.TopoDS import TopoDS

HERE = os.path.dirname(os.path.abspath(__file__))
MEASUREMENTS = os.path.join(HERE, "measurements.json")
OUT = os.path.join(HERE, "visual")
FEATURE_SCRIPT = os.path.join(HERE, "orca-pinky-finger.fs")

# feature name: (exact STEP definition, source-fidelity volume tolerance %,
# source-fidelity tight-bbox tolerance mm). These describe allowed simplification;
# MIRROR_PINS independently pins the intended mirror with tight tolerances.
CASES = {
    "orcaPinkyProximalBody": ("R-P-PP v22", 30.0, 0.025),
    "orcaPinkyProximalSkin": ("P-PP-Skin v2", 10.0, 0.025),
}

SOURCE_SOLID_COUNTS = {
    "R-P-PP v22": 1,
    "P-PP-Skin v2": 1,
}

# Independent references.  For R-P-PP v22 this is BRepBndLib.AddOptimal.  For
# P-PP-Skin v2 the AddOptimal Y extent (10.5 mm) is the bound of an untrimmed
# B-spline UV box; the trimmed material envelope below is taken from planar
# sections at the extreme stations (X at z=19.02, Y at z=23.765) and the
# measured bottom/top edges.  The extractor's conservative boxes are still
# reported in visual/comparison_stats.json.
TIGHT_BBOX = {
    "R-P-PP v22": [-8.5000001, -9.5000001, -8.5000001, 8.5000001, 9.5000001, 38.7867420555],
    "P-PP-Skin v2": [-8.9695923, -10.0803933, 4.1254308257, 10.5, 10.0800073, 26.05572819],
}

# Mirror-derived intended default output.  These pins are NOT independent
# source measurements: they are the reviewed OpenCASCADE mirror's default
# output, recorded so a later geometry change cannot hide under the broad
# source-fidelity tolerances above.  They are regenerated from the mirror.
MIRROR_PINS = {
    "orcaPinkyProximalBody": (4273.859383895537, [-8.4993, -9.5, -8.5, 8.5, 9.5, 38.786742]),
    "orcaPinkyProximalSkin": (3453.8691501760145, [-8.9695924, -10.0802, 4.1254307257, 10.5, 10.0802, 26.05572829]),
}
MIRROR_VOLUME_TOLERANCE_MM3 = 0.001
MIRROR_BBOX_TOLERANCE_MM = 0.000001

# Shared mirror/profile contract used by the parity test and production tool.
PROXIMAL_BASE_BORE_PROFILE = {
    "radius": 2.9, "flat": 2.634, "y0": -9.6, "y1": 9.6, "base_face": 4.35,
}
PROXIMAL_BACK_WALL = {"corner1": (7, -8, -5.5), "corner2": (8.5, 8, 33)}
PROXIMAL_JOINT_BORE = {"center_xz": (0.5, 33), "y0": -9.6, "y1": 9.6, "default_diameter": 7.0}
PROXIMAL_COUNTERBORE = {"center_xz": (0.5, 33), "radius": 4.1, "half_length": 7.7}
PROXIMAL_BOSSES = [
    {"bottom": (0, 4.35, 0), "top": (0, 7.5, 0), "radius": 1.9, "flat": 1.634},
    {"bottom": (0, -7.5, 0), "top": (0, -4.35, 0), "radius": 1.9, "flat": 1.634},
]
SKIN_MAX_WALL_MM = 5.0
SKIN_TIP_Z_MM = 26.05572819
SKIN_PRIOR_INNER_Z_MM = 20.75

# Shared FeatureScript/mirror operation orchestration contract. Every array is the
# complete tools-only list that a UNION must consume; first IDs are downstream
# targets or returned first loft bodies.
UNION_PLAN = {
    "orcaPinkyProximalBody": [
        ["webId", "reinforcementId", "baseId", "backWallId", "tabPositiveId", "tabNegativeId",
         "cheekPositiveId", "cheekNegativeId", "earPositiveId", "earNegativeId"],
        ["webId", "bossPositiveId", "bossNegativeId"],
    ],
    # The skin has no direct helper union call: PINKY_loft owns its spans.
    "orcaPinkyProximalSkin": [],
}
UNION_DOWNSTREAM_REQUIRED = {
    "orcaPinkyProximalBody": {"initialUnion": "webId"},
    "orcaPinkyProximalSkin": {},
}
SUBTRACT_TARGET_CONTRACT = {
    "orcaPinkyProximalBody": ["webId"],
    "orcaPinkyProximalSkin": ["outerId"],
}


# ---------------------------------------------------------------------------
# measured mirror constants (must equal the FeatureScript declarations exactly)
# ---------------------------------------------------------------------------
PROXIMAL_WEB = [
    (-4.644803, 25.517566), (-3.789946, 25.886204), (-2.341410, 24.997270),
    (-1.404588, 24.795702), (0.830186, 20.457042), (2.699765, 20.718834),
    (3.252920, 23.484597), (6.028362, 22.474419), (0.715997, 1.932458),
    (1.680934, 0.077509), (6.812508, -8.197651), (5.500000, -8.500000),
    (0.000000, -8.500000), (-8.499300, 0.112100), (-7.285343, 4.378788),
    (-6.243227, 6.254733), (-2.268010, 1.419052), (-2.335004, 1.050000),
    (-0.715997, 1.932458), (-0.051545, 15.451266), (-0.480805, 17.433449),
]
PROXIMAL_REINFORCEMENT = [
    (1.806177, 8.561555), (1.490716, 7.605279), (4.867768, 6.030534),
    (5.397544, 6.886873), (6.702889, 5.624392), (8.500000, 4.786385),
    (8.500000, -2.076656), (7.628205, -4.286372), (8.487262, -5.776162),
    (5.500000, -8.500000), (0.000000, -8.500000), (-8.499300, 0.112100),
    (-7.285343, 4.378788), (-4.639798, 10.081458), (0.000000, 8.750000),
]
PROXIMAL_BASE = [
    (-5.999694, 3.606061), (-3.608047, 8.500000), (7.000000, 8.500000),
    (7.000000, -5.500000), (5.500000, -7.000000), (0.000000, -7.000000),
]
PROXIMAL_TAB = [
    (-5.900793, 29.703054), (-4.875791, 27.528160), (-1.488207, 26.348021),
    (0.076889, 26.011273), (1.276566, 25.800198), (8.500000, 23.171083),
    (8.500000, 33.000000), (6.023913, 38.786742), (3.331006, 35.965705),
    (-3.374785, 34.340166), (-6.304500, 35.353462),
]
PROXIMAL_CHEEK = [
    (8.500000, 20.032074), (6.023913, 38.786742), (3.331006, 35.965705),
    (-3.374785, 34.340166), (-6.488810, 29.400176), (-5.484109, 27.268208),
    (-5.060864, 25.832130), (-3.612170, 19.851758), (-2.036903, 15.121022),
]
PROXIMAL_EAR = [
    (7.000000, 33.000000), (4.988180, 37.701728),
    (2.916712, 35.531700), (4.000000, 33.000000),
]
PROXIMAL_SKIN_OUTER = [
    (4.1254308257, 9.5, 10.5, -8.012, 8.012, 0.2),
    (8.0, 6.8007, 10.5, -9.5198, 9.5198, 2.0),
    (12.1247166771, -7.971919, 10.5, -9.581028, 9.581028, 2.0),
    (19.02, -8.9695923, 10.5, -9.8149, 9.8149, 2.0),
    (20.75, -8.919686, 10.5, -9.904806, 9.904806, 2.5),
    (23.765, -8.6466, 10.5, -10.0802, 10.0802, 2.5),
    (26.05572819, 8.5, 9.0, -5.9038, 5.9038, 0.5),
]
PROXIMAL_SKIN_INNER_START = [
    (3.9, -6.9695925709, 8.5, -8.5, 8.5, 2.5),
]
PROXIMAL_SKIN_INNER_MIDDLE = [
    (12.1247166771, -4.065659, 8.5, -4.522651, 4.522651, 1.5),
    (20.75, -3.731332, 8.5, -6.925, 6.925, 1.5),
]
PROXIMAL_SKIN_CAP = (-3.9, 8.5, -4.5, 4.5, 1.0)

VECTOR_CONSTS = {
    "PINKY_PROXIMAL_WEB": PROXIMAL_WEB,
    "PINKY_PROXIMAL_REINFORCEMENT": PROXIMAL_REINFORCEMENT,
    "PINKY_PROXIMAL_BASE": PROXIMAL_BASE,
    "PINKY_PROXIMAL_TAB": PROXIMAL_TAB,
    "PINKY_PROXIMAL_CHEEK": PROXIMAL_CHEEK,
    "PINKY_PROXIMAL_EAR": PROXIMAL_EAR,
}
SKIN_CONSTS = {
    "PINKY_PROXIMAL_SKIN_OUTER": PROXIMAL_SKIN_OUTER,
    "PINKY_PROXIMAL_SKIN_INNER_START": PROXIMAL_SKIN_INNER_START,
    "PINKY_PROXIMAL_SKIN_INNER_MIDDLE": PROXIMAL_SKIN_INNER_MIDDLE,
}


# ---------------------------------------------------------------------------
# OpenCASCADE helpers
# ---------------------------------------------------------------------------
def chamfered_rect(u0, u1, v0, v1, corner):
    """Eight-point spline simplification shared with the FeatureScript sketches."""
    c = min(corner, (u1 - u0) / 2, (v1 - v0) / 2)
    return [
        (u0 + c, v0), (u1 - c, v0), (u1, v0 + c), (u1, v1 - c),
        (u1 - c, v1), (u0 + c, v1), (u0, v1 - c), (u0, v0 + c),
    ]


def stadium(cx, cy, radius=2.9, flat=2.634, segments=6):
    """Measured circular articulation opening with two flattened sides."""
    theta = math.acos(flat / radius)
    points = [(cx + flat, cy - radius * math.sin(theta)),
              (cx + flat, cy + radius * math.sin(theta))]
    for i in range(1, segments + 1):
        angle = theta + (math.pi - 2 * theta) * i / segments
        points.append((cx + radius * math.cos(angle), cy + radius * math.sin(angle)))
    points.append((cx - flat, cy - radius * math.sin(theta)))
    for i in range(1, segments):
        angle = math.pi + theta + (math.pi - 2 * theta) * i / segments
        points.append((cx + radius * math.cos(angle), cy + radius * math.sin(angle)))
    return points


def polygon_wire(points, to_xyz):
    polygon = BRepBuilderAPI_MakePolygon()
    for point in points:
        polygon.Add(gp_Pnt(*to_xyz(point)))
    polygon.Close()
    return polygon.Wire()


def prism(points, to_xyz, vector):
    wire = polygon_wire(points, to_xyz)
    face = BRepBuilderAPI_MakeFace(wire)
    return BRepPrimAPI_MakePrism(face.Face(), gp_Vec(*vector)).Shape()


def prism_xz(points, y0, y1):
    return prism(points, lambda p: (p[0], y0, p[1]), (0, y1 - y0, 0))


def cylinder(axis, start, end, radius):
    direction = [end[i] - start[i] for i in range(3)]
    length = math.sqrt(sum(value * value for value in direction))
    unit = [value / length for value in direction]
    return BRepPrimAPI_MakeCylinder(
        gp_Ax2(gp_Pnt(*start), gp_Dir(*unit)), radius, length
    ).Shape()


def box(corner1, corner2):
    return BRepPrimAPI_MakeBox(gp_Pnt(*corner1), gp_Pnt(*corner2)).Shape()


def fuse_all(shapes):
    result = shapes[0]
    for shape in shapes[1:]:
        result = BRepAlgoAPI_Fuse(result, shape).Shape()
    return result


def cut_all(shape, tools):
    result = shape
    for tool in tools:
        result = BRepAlgoAPI_Cut(result, tool).Shape()
    return result


def single_ruled_loft(sections, axis, offset=(0.0, 0.0, 0.0)):
    """One ruled ThruSections through every section (an approximation of the
    FeatureScript pairwise spans, kept only for the ruling comparison)."""
    builder = BRepOffsetAPI_ThruSections(True, True, 1e-6)
    to_xyz = {
        "x": lambda position: lambda p: (position + offset[0], p[0] + offset[1], p[1] + offset[2]),
        "y": lambda position: lambda p: (p[0] + offset[0], position + offset[1], p[1] + offset[2]),
        "z": lambda position: lambda p: (p[0] + offset[0], p[1] + offset[1], position + offset[2]),
    }[axis]
    for position, points in sections:
        builder.AddWire(polygon_wire(points, to_xyz(position)))
    builder.Build()
    if not builder.IsDone():
        raise RuntimeError("section loft failed")
    return builder.Shape()


def pairwise_ruled_loft(sections, axis, offset=(0.0, 0.0, 0.0)):
    """Build each adjacent pair as its own two-section ruled loft, then fuse."""
    spans = []
    for index in range(len(sections) - 1):
        spans.append(single_ruled_loft([sections[index], sections[index + 1]], axis, offset))
    return fuse_all(spans)


def loft(sections, axis, offset=(0.0, 0.0, 0.0)):
    """Exact OpenCASCADE mirror of PINKY_loft's pairwise ruled spans."""
    return pairwise_ruled_loft(sections, axis, offset)


def proximal_base_bore_tools(offset=(0.0, 0.0, 0.0)):
    """Build the two measured stadium pocket prisms used by FeatureScript.

    The pockets stop at the base faces y = +/-4.35 mm, leaving the central
    post; the bosses overlap it.
    """
    profile = PROXIMAL_BASE_BORE_PROFILE
    points = stadium(0.0, 0.0, radius=profile["radius"], flat=profile["flat"])
    return [
        translate(prism_xz(points, profile["base_face"], profile["y1"]), offset),
        translate(prism_xz(points, profile["y0"], -profile["base_face"]), offset),
    ]


def translate(shape, offset):
    if offset == (0.0, 0.0, 0.0):
        return shape
    from OCP.gp import gp_Trsf
    from OCP.BRepBuilderAPI import BRepBuilderAPI_Transform
    transform = gp_Trsf()
    transform.SetTranslation(gp_Vec(*offset))
    return BRepBuilderAPI_Transform(shape, transform, True).Shape()


# ---------------------------------------------------------------------------
# mirror builders (operation order matches the FeatureScript calls)
# ---------------------------------------------------------------------------
def proximal_body(web_thickness=2.05, joint_bore_diameter=7.0, offset=(0.0, 0.0, 0.0)):
    web = translate(prism_xz(PROXIMAL_WEB, 0.75, 0.75 + web_thickness), offset)
    reinforcement = translate(prism_xz(PROXIMAL_REINFORCEMENT, -2.5, -1.5), offset)
    base = translate(prism_xz(PROXIMAL_BASE, -4.35, 4.35), offset)
    back_wall = translate(box(PROXIMAL_BACK_WALL["corner1"], PROXIMAL_BACK_WALL["corner2"]), offset)
    tab_positive = translate(prism_xz(PROXIMAL_TAB, 4.65, 9.5), offset)
    tab_negative = translate(prism_xz(PROXIMAL_TAB, -9.5, -4.65), offset)
    cheek_positive = translate(prism_xz(PROXIMAL_CHEEK, 4.65, 8.0), offset)
    cheek_negative = translate(prism_xz(PROXIMAL_CHEEK, -8.0, -4.65), offset)
    ear_positive = translate(prism_xz(PROXIMAL_EAR, 7.7, 9.5), offset)
    ear_negative = translate(prism_xz(PROXIMAL_EAR, -9.5, -7.7), offset)
    body = fuse_all([web, reinforcement, base, back_wall, tab_positive, tab_negative,
                     cheek_positive, cheek_negative, ear_positive, ear_negative])
    joint = PROXIMAL_JOINT_BORE
    counterbore = PROXIMAL_COUNTERBORE
    base_bore_positive, base_bore_negative = proximal_base_bore_tools(offset)
    joint_bore = translate(cylinder("y", (joint["center_xz"][0], joint["y0"], joint["center_xz"][1]),
                                    (joint["center_xz"][0], joint["y1"], joint["center_xz"][1]),
                                    joint_bore_diameter / 2), offset)
    counterbore = translate(cylinder("y", (counterbore["center_xz"][0], -counterbore["half_length"], counterbore["center_xz"][1]),
                                     (counterbore["center_xz"][0], counterbore["half_length"], counterbore["center_xz"][1]),
                                     counterbore["radius"]), offset)
    tools = [base_bore_positive, base_bore_negative, joint_bore, counterbore]
    body = cut_all(body, tools)
    boss_positive = translate(
        prism_xz(stadium(0.0, 0.0, radius=1.9, flat=1.634), 4.35, 7.5), offset)
    boss_negative = translate(
        prism_xz(stadium(0.0, 0.0, radius=1.9, flat=1.634), -7.5, -4.35), offset)
    return fuse_all([body, boss_positive, boss_negative])


def proximal_skin_inner_specs(wall_thickness):
    if wall_thickness <= 0 or wall_thickness > SKIN_MAX_WALL_MM:
        raise ValueError(
            f"proximal-skin wall thickness must be in (0, {SKIN_MAX_WALL_MM}] mm"
        )
    sections = [
        (position, chamfered_rect(u0, u1, v0, v1, corner))
        for position, u0, u1, v0, v1, corner in PROXIMAL_SKIN_INNER_START
    ]
    for position, u0, u1, v0, v1, corner in PROXIMAL_SKIN_INNER_MIDDLE:
        sections.append((position, chamfered_rect(u0, u1, v0, v1, corner)))
    sections.append((SKIN_TIP_Z_MM - wall_thickness, chamfered_rect(*PROXIMAL_SKIN_CAP)))
    return sections


def proximal_skin(wall_thickness=2.0, offset=(0.0, 0.0, 0.0)):
    outer_sections = [
        (position, chamfered_rect(u0, u1, v0, v1, corner))
        for position, u0, u1, v0, v1, corner in PROXIMAL_SKIN_OUTER
    ]
    outer = loft(outer_sections, "z", offset)
    inner = loft(proximal_skin_inner_specs(wall_thickness), "z", offset)
    return BRepAlgoAPI_Cut(outer, inner).Shape()


def build_models():
    """Mirror the FeatureScript profiles, lofts, unions and measured cuts."""
    return {
        "orcaPinkyProximalBody": proximal_body(),
        "orcaPinkyProximalSkin": proximal_skin(),
    }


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


def model_section_edges(shape, axis, position):
    origins = {
        "x": (position, 0.0, 0.0),
        "y": (0.0, position, 0.0),
        "z": (0.0, 0.0, position),
    }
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


def write_visual_report(models, references, rows):
    specs = {
        "orcaPinkyProximalBody": ("y", 1, "Pinky proximal body — mid Y section (XZ)"),
        "orcaPinkyProximalSkin": ("z", 1, "Pinky proximal skin — measured Z section (XY)"),
    }
    figures = []
    for feature, (axis, cut_index, title) in specs.items():
        source = CASES[feature][0]
        record = references[source]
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
<title>ORCA pinky-finger reconstruction comparison</title>
<style>
body{{font-family:-apple-system,Segoe UI,Roboto,sans-serif;margin:24px;background:#fafafa;color:#111}}
.grid{{display:flex;flex-wrap:wrap;gap:18px}}figure{{margin:0;background:white;border:1px solid #ddd;padding:8px}}
figcaption{{max-width:520px;font-size:12px;color:#555}}table{{border-collapse:collapse;background:white}}
td,th{{border:1px solid #ddd;padding:6px 9px;font-size:13px}}.n{{text-align:right;font-variant-numeric:tabular-nums}}
.note{{max-width:1100px;line-height:1.5}}code{{background:#eef;padding:1px 4px}}
</style></head><body><h1>ORCA pinky-finger reconstruction</h1>
<p class="note">Orange lines are measured STEP sections; dashed blue lines are the same sections
through the OpenCASCADE mirror of the FeatureScript operations. Volumes compare one physical part.
Bounding-box acceptance uses the measured envelopes described in WORK_NOTE.md; conservative
extractor boxes and deviations are also retained. Source-fidelity deviations are independent of
the mirror-derived regression deltas.</p>
<table><tr><th>feature</th><th>STEP mm³ (one solid)</th><th>model mm³</th><th>source Δ</th>
<th>mirror ΔV mm³</th><th>max tight bbox Δ mm</th><th>source solids</th></tr>{table_rows}</table>
<div class="grid">{figure_html}</div></body></html>"""
    with open(os.path.join(OUT, "compare.html"), "w", encoding="utf-8") as handle:
        handle.write(page)


# ---------------------------------------------------------------------------
# FeatureScript parsing helpers
# ---------------------------------------------------------------------------
def _parse_vector_const(feature_script, name):
    """Parse `const NAME = [ vector(a, b) * millimeter, ... ];` exactly."""
    match = re.search(
        r"const " + re.escape(name) + r" = \[(.*?)\];",
        feature_script,
        re.DOTALL,
    )
    if not match:
        return None
    body = match.group(1)
    pairs = re.findall(
        r"vector\(\s*(-?[0-9.]+)\s*,\s*(-?[0-9.]+)\s*\)\s*\*\s*millimeter",
        body,
    )
    return [(float(a), float(b)) for a, b in pairs]


def _parse_spec_const(feature_script, name):
    """Parse a skin section array of maps into tuples."""
    match = re.search(
        r"const " + re.escape(name) + r" = \[(.*?)\];",
        feature_script,
        re.DOTALL,
    )
    if not match:
        return None
    body = match.group(1)
    tuples = []
    for item in re.findall(r"\{(.*?)\}", body, re.DOTALL):
        values = re.findall(r":\s*(-?[0-9.]+)", item)
        if len(values) != 6:
            return None
        tuples.append(tuple(float(value) for value in values))
    return tuples


def _parse_cuboids(feature_script):
    """Return {id_name: (corner1, corner2)} for every fCuboid call."""
    result = {}
    pattern = re.compile(
        r"fCuboid\(context,\s*([A-Za-z0-9_]+),\s*\{(.*?)\}\s*\);",
        re.DOTALL,
    )
    for match in pattern.finditer(feature_script):
        body = match.group(2)
        vectors = re.findall(
            r"vector\(\s*(-?[0-9.]+)\s*,\s*(-?[0-9.]+)\s*,\s*(-?[0-9.]+)\s*\)\s*\*\s*millimeter",
            body,
        )
        if len(vectors) == 2:
            result[match.group(1)] = (
                tuple(float(v) for v in vectors[0]),
                tuple(float(v) for v in vectors[1]),
            )
    return result


def _parse_numeric_consts(feature_script):
    """Return {name: value} for plain numeric top-level constants."""
    result = {}
    for match in re.finditer(r"const\s+([A-Za-z0-9_]+)\s*=\s*(-?[0-9.]+)\s*;", feature_script):
        result[match.group(1)] = float(match.group(2))
    return result


def _resolve_token(token, constants):
    token = token.strip()
    sign = 1.0
    if token.startswith("-"):
        sign = -1.0
        token = token[1:]
    try:
        return sign * float(token)
    except ValueError:
        if token in constants:
            return sign * constants[token]
    raise KeyError(f"cannot resolve FeatureScript numeric token {token!r}")


def _parse_cylinders(feature_script):
    """Return {id_name: {bottom, top, radius_expr}} for every fCylinder call."""
    constants = _parse_numeric_consts(feature_script)
    token = r"(?:-?[0-9.]+|-?[A-Za-z_][A-Za-z0-9_]*)"
    result = {}
    pattern = re.compile(
        r"fCylinder\(context,\s*([A-Za-z0-9_]+),\s*\{(.*?)\}\s*\);",
        re.DOTALL,
    )
    for match in pattern.finditer(feature_script):
        body = match.group(2)
        vectors = re.findall(
            r"vector\(\s*(" + token + r")\s*,\s*(" + token + r")\s*,\s*(" + token + r")\s*\)\s*\*\s*millimeter",
            body,
        )
        radius = re.search(r'"radius"\s*:\s*([^,\n}]+)', body)
        if len(vectors) == 2 and radius:
            result[match.group(1)] = {
                "bottom": tuple(_resolve_token(value, constants) for value in vectors[0]),
                "top": tuple(_resolve_token(value, constants) for value in vectors[1]),
                "radius_expr": radius.group(1).strip(),
            }
    return result


def _parse_loft_profile_counts(feature_script):
    """Return the number of profileSubqueries for each opLoft call."""
    counts = []
    for match in re.finditer(r"opLoft\(context[^\n]*\{(.*?)\n\s*\}\s*\);", feature_script, re.DOTALL):
        body = match.group(1)
        sub = re.search(r'"profileSubqueries"\s*:\s*\[(.*?)\]', body, re.DOTALL)
        if sub:
            counts.append(len(re.findall(r"qSketchRegion", sub.group(1))))
    return counts


# ---------------------------------------------------------------------------
# parity and guard checks
# ---------------------------------------------------------------------------
def check_profile_parity():
    """Require the FeatureScript and mirror to use identical measured profiles
    and primitive dimensions."""
    failures = []
    with open(FEATURE_SCRIPT, encoding="utf-8") as handle:
        feature_script = handle.read()
    for name, expected in VECTOR_CONSTS.items():
        actual = _parse_vector_const(feature_script, name)
        if actual is None:
            failures.append(f"FeatureScript const {name} is missing or unparsable")
        elif actual != expected:
            failures.append(
                f"FeatureScript {name} differs from the mirror contract "
                f"({len(actual)} vs {len(expected)} points)"
            )
    for name, expected in SKIN_CONSTS.items():
        actual = _parse_spec_const(feature_script, name)
        if actual is None:
            failures.append(f"FeatureScript const {name} is missing or unparsable")
        elif actual != expected:
            failures.append(f"FeatureScript {name} differs from the mirror contract")

    # proximal base bore: two stadium pockets stopping at the base faces
    block_match = re.search(
        r"const baseBorePositiveId = id \+ \"baseBorePositiveTool\";(.*?)const jointBoreId",
        feature_script,
        re.DOTALL,
    )
    if not block_match:
        failures.append("FeatureScript proximal base-bore block is missing")
    else:
        block = block_match.group(1)
        if "PINKY_extrudeXZ" not in block or "PINKY_stadium" not in block or "fCylinder" in block:
            failures.append("FeatureScript proximal base bore is not a stadium XZ prism")
        profile_match = re.search(
            r"PINKY_stadium\(\s*0\s*\*\s*millimeter\s*,\s*0\s*\*\s*millimeter\s*,"
            r"\s*([0-9.]+)\s*\*\s*millimeter\s*,\s*([0-9.]+)\s*\*\s*millimeter",
            block,
        )
        if not profile_match:
            failures.append("FeatureScript stadium dimensions could not be read")
        else:
            radius, flat = (float(value) for value in profile_match.groups())
            if radius != PROXIMAL_BASE_BORE_PROFILE["radius"] or flat != PROXIMAL_BASE_BORE_PROFILE["flat"]:
                failures.append(
                    f"FeatureScript stadium R{radius}/flat{flat} != mirror contract "
                    f"R{PROXIMAL_BASE_BORE_PROFILE['radius']}/flat{PROXIMAL_BASE_BORE_PROFILE['flat']}"
                )
        positive_limits = re.search(
            r"PINKY_extrudeXZ\(\s*context\s*,\s*baseBorePositiveId\s*,\s*offset\s*,"
            r"\s*(-?[0-9.]+)\s*\*\s*millimeter\s*,\s*(-?[0-9.]+)\s*\*\s*millimeter",
            block,
        )
        negative_limits = re.search(
            r"PINKY_extrudeXZ\(\s*context\s*,\s*baseBoreNegativeId\s*,\s*offset\s*,"
            r"\s*(-?[0-9.]+)\s*\*\s*millimeter\s*,\s*(-?[0-9.]+)\s*\*\s*millimeter",
            block,
        )
        if not positive_limits or not negative_limits:
            failures.append("FeatureScript stadium pocket limits could not be read")
        else:
            pos_y0, pos_y1 = (float(value) for value in positive_limits.groups())
            neg_y0, neg_y1 = (float(value) for value in negative_limits.groups())
            face = PROXIMAL_BASE_BORE_PROFILE["base_face"]
            if (pos_y0, pos_y1) != (face, PROXIMAL_BASE_BORE_PROFILE["y1"]) or \
                    (neg_y0, neg_y1) != (-PROXIMAL_BASE_BORE_PROFILE["y1"], -face):
                failures.append(
                    f"FeatureScript stadium pockets {pos_y0}..{pos_y1} and {neg_y0}..{neg_y1} "
                    f"!= mirror contract {face}..{PROXIMAL_BASE_BORE_PROFILE['y1']} and "
                    f"{-PROXIMAL_BASE_BORE_PROFILE['y1']}..{-face}"
                )

    # back-wall cuboid
    cuboids = _parse_cuboids(feature_script)
    if "backWallId" not in cuboids:
        failures.append("FeatureScript back-wall fCuboid is missing or unparsable")
    elif [list(value) for value in cuboids["backWallId"]] != [
        list(PROXIMAL_BACK_WALL["corner1"]), list(PROXIMAL_BACK_WALL["corner2"])
    ]:
        failures.append(f"FeatureScript back wall {cuboids['backWallId']} != mirror {PROXIMAL_BACK_WALL}")

    # cylinders: joint bore, counterbore, bosses
    cylinders = _parse_cylinders(feature_script)
    joint = PROXIMAL_JOINT_BORE
    expected_joint = {
        "bottom": (joint["center_xz"][0], joint["y0"], joint["center_xz"][1]),
        "top": (joint["center_xz"][0], joint["y1"], joint["center_xz"][1]),
    }
    if "jointBoreId" not in cylinders:
        failures.append("FeatureScript joint-bore fCylinder is missing or unparsable")
    else:
        actual_joint = cylinders["jointBoreId"]
        if list(actual_joint["bottom"]) != list(expected_joint["bottom"]) or list(actual_joint["top"]) != list(expected_joint["top"]):
            failures.append(f"FeatureScript joint-bore centre {actual_joint['bottom']}..{actual_joint['top']} != mirror {expected_joint}")
        if actual_joint["radius_expr"] != "definition.jointBoreDiameter / 2":
            failures.append(f"FeatureScript joint-bore radius expr {actual_joint['radius_expr']!r} != 'definition.jointBoreDiameter / 2'")

    counterbore = PROXIMAL_COUNTERBORE
    expected_counterbore = {
        "bottom": (counterbore["center_xz"][0], -counterbore["half_length"], counterbore["center_xz"][1]),
        "top": (counterbore["center_xz"][0], counterbore["half_length"], counterbore["center_xz"][1]),
    }
    if "counterboreId" not in cylinders:
        failures.append("FeatureScript counterbore fCylinder is missing or unparsable")
    else:
        actual_counterbore = cylinders["counterboreId"]
        if list(actual_counterbore["bottom"]) != list(expected_counterbore["bottom"]) or list(actual_counterbore["top"]) != list(expected_counterbore["top"]):
            failures.append(f"FeatureScript counterbore centre {actual_counterbore['bottom']}..{actual_counterbore['top']} != mirror {expected_counterbore}")
        if actual_counterbore["radius_expr"] != "PINKY_PROXIMAL_COUNTERBORE_RADIUS_MM * millimeter":
            failures.append(f"FeatureScript counterbore radius expr {actual_counterbore['radius_expr']!r} != measured R4.1 constant")

    # numeric binding of the measured bore constants and the dialog default
    numeric_consts = _parse_numeric_consts(feature_script)
    if numeric_consts.get("PINKY_PROXIMAL_COUNTERBORE_RADIUS_MM") != PROXIMAL_COUNTERBORE["radius"]:
        failures.append(
            f"PINKY_PROXIMAL_COUNTERBORE_RADIUS_MM {numeric_consts.get('PINKY_PROXIMAL_COUNTERBORE_RADIUS_MM')} "
            f"!= measured {PROXIMAL_COUNTERBORE['radius']}"
        )
    if numeric_consts.get("PINKY_PROXIMAL_COUNTERBORE_HALF_LENGTH_MM") != PROXIMAL_COUNTERBORE["half_length"]:
        failures.append(
            f"PINKY_PROXIMAL_COUNTERBORE_HALF_LENGTH_MM {numeric_consts.get('PINKY_PROXIMAL_COUNTERBORE_HALF_LENGTH_MM')} "
            f"!= measured {PROXIMAL_COUNTERBORE['half_length']}"
        )
    joint_bounds = re.search(
        r"const PINKY_PROXIMAL_JOINT_BORE_BOUNDS\s*=\s*\{(.*?)\}\s*as LengthBoundSpec",
        feature_script,
        re.DOTALL,
    )
    if not joint_bounds:
        failures.append("FeatureScript joint-bore bounds are missing")
    else:
        default_match = re.search(r"\(millimeter\)\s*:\s*([0-9.]+)", joint_bounds.group(1))
        if not default_match or float(default_match.group(1)) != PROXIMAL_JOINT_BORE["default_diameter"]:
            failures.append(
                f"FeatureScript joint-bore dialog default {default_match.group(1) if default_match else None} "
                f"!= measured through bore {PROXIMAL_JOINT_BORE['default_diameter']} mm"
            )

    for index, boss_id in enumerate(["bossPositiveId", "bossNegativeId"]):
        expected_boss = PROXIMAL_BOSSES[index]
        boss_match = re.search(
            r"PINKY_extrudeXZ\(context,\s*" + boss_id + r",\s*offset,\s*"
            r"(-?[0-9.]+)\s*\*\s*millimeter,\s*(-?[0-9.]+)\s*\*\s*millimeter,\s*"
            r"PINKY_stadium\(\s*0\s*\*\s*millimeter,\s*0\s*\*\s*millimeter,\s*"
            r"([0-9.]+)\s*\*\s*millimeter,\s*([0-9.]+)\s*\*\s*millimeter\)",
            feature_script,
        )
        if not boss_match:
            failures.append(f"FeatureScript {boss_id} is not a measured stadium XZ prism")
            continue
        y0, y1, radius, flat = (float(value) for value in boss_match.groups())
        expected_y0 = expected_boss["bottom"][1]
        expected_y1 = expected_boss["top"][1]
        if (y0, y1) != (expected_y0, expected_y1):
            failures.append(
                f"FeatureScript {boss_id} Y span {y0}..{y1} != mirror {expected_y0}..{expected_y1}"
            )
        if radius != expected_boss["radius"] or flat != expected_boss["flat"]:
            failures.append(
                f"FeatureScript {boss_id} stadium R{radius}/flat{flat} != measured "
                f"R{expected_boss['radius']}/flat{expected_boss['flat']}"
            )

    # the mirror base-bore builder must exist and have the polygon-prism volume
    mirror_source = inspect.getsource(proximal_body)
    tool_builder = globals().get("proximal_base_bore_tools")
    if tool_builder is None or "proximal_base_bore_tools(offset)" not in mirror_source:
        failures.append("proximal body does not call the shared proximal_base_bore_tools profile builder")
    else:
        points = stadium(
            0.0,
            0.0,
            radius=PROXIMAL_BASE_BORE_PROFILE["radius"],
            flat=PROXIMAL_BASE_BORE_PROFILE["flat"],
        )
        area = abs(sum(
            points[i][0] * points[(i + 1) % len(points)][1]
            - points[(i + 1) % len(points)][0] * points[i][1]
            for i in range(len(points))
        ) / 2)
        pocket_length = PROXIMAL_BASE_BORE_PROFILE["y1"] - PROXIMAL_BASE_BORE_PROFILE["base_face"]
        expected_volume = 2 * area * pocket_length
        actual_volume = sum(measure(tool)[0] for tool in tool_builder())
        if abs(actual_volume - expected_volume) > 0.000001:
            failures.append(
                f"mirror stadium pocket volume {actual_volume} != polygon-prism volume {expected_volume}"
            )
    return failures


def check_loft_ruling():
    """The FeatureScript loft is pairwise two-profile ruled spans; the mirror
    must use the same construction.  A single ruled ThruSections through every
    section is only an approximation and its deviation is reported."""
    failures = []
    with open(FEATURE_SCRIPT, encoding="utf-8") as handle:
        feature_script = handle.read()
    counts = _parse_loft_profile_counts(feature_script)
    if not counts or any(count != 2 for count in counts):
        failures.append(f"FeatureScript opLoft profile counts {counts} are not all pairwise two-profile spans")
    mirror_source = inspect.getsource(loft)
    if "pairwise_ruled_loft" not in mirror_source:
        failures.append("mirror loft does not build pairwise ruled spans like PINKY_loft")

    outer_sections = [
        (position, chamfered_rect(u0, u1, v0, v1, corner))
        for position, u0, u1, v0, v1, corner in PROXIMAL_SKIN_OUTER
    ]
    inner_sections = proximal_skin_inner_specs(2.0)
    for label, sections in (("outer", outer_sections), ("inner", inner_sections)):
        pairwise_volume, pairwise_bbox = measure(pairwise_ruled_loft(sections, "z"))
        single_volume, single_bbox = measure(single_ruled_loft(sections, "z"))
        delta_pct = abs(pairwise_volume - single_volume) / single_volume * 100.0
        if delta_pct > 1.0:
            failures.append(
                f"{label} loft: single ruled ThruSections differs from the pairwise spans by "
                f"{delta_pct:.3f}% (> 1%)"
            )
        if pairwise_bbox is None or single_bbox is None or max(
            abs(pairwise_bbox[i] - single_bbox[i]) for i in range(6)
        ) > 0.025:
            failures.append(f"{label} loft: pairwise bbox {pairwise_bbox} != single ruled bbox {single_bbox}")
    return failures


def _point_inside(shape, x, y, z):
    classifier = BRepClass3d_SolidClassifier(shape, gp_Pnt(x, y, z), 1e-7)
    return classifier.State() == TopAbs_IN


def check_clevis_gap(model):
    """Focused regression: the distal clevis has two outer lugs at |Y| >= 4.65
    mm and an empty gap at |Y| < 4.65 mm.  Aggregate volume/bbox checks miss a
    lug that fills the gap, so probe the material directly.  The z = 30 mm and
    z = 38 mm probes lie outside the R4.1 through-bore radius (the bore spans
    z 28.9..37.1 mm), so their emptiness asserts the gap independently of the
    bore."""
    failures = []
    gap_points = [
        # z = 33 mm probes sit inside the R4.1 counterbore radius
        (0.0, 0.0, 33.0), (0.0, 2.0, 33.0), (0.0, -2.0, 33.0),
        (2.0, 0.0, 33.0), (-2.0, 0.0, 33.0), (0.0, 4.0, 33.0),
        (0.0, -4.0, 33.0), (2.0, 2.0, 33.0), (-2.0, -2.0, 33.0),
        # independent probes outside the through-bore radius
        (0.0, 0.0, 30.0), (0.0, 2.0, 30.0), (0.0, -2.0, 30.0),
        (2.0, 0.0, 30.0), (0.0, 0.0, 38.0), (0.0, 4.0, 38.0),
        (0.0, -4.0, 38.0), (-2.0, 0.0, 38.0),
    ]
    lug_points = [
        (-5.0, 6.0, 33.0), (6.0, 6.0, 33.0), (-5.0, -6.0, 33.0), (6.0, -6.0, 33.0),
        (-5.0, 8.0, 33.0), (6.0, 8.0, 33.0), (-5.0, -8.0, 33.0), (6.0, -8.0, 33.0),
        (-5.0, 5.0, 33.0), (6.0, -5.0, 33.0),
        # outer-ear material at z = 38 mm, outside the through-bore radius
        (6.0, 6.0, 38.0), (6.0, -6.0, 38.0), (6.0, 8.0, 38.0),
    ]
    for point in gap_points:
        if _point_inside(model, *point):
            failures.append(f"clevis gap point {point} is filled; the source has no lug material at |Y| < 4.65 mm")
    for point in lug_points:
        if not _point_inside(model, *point):
            failures.append(f"outer lug point {point} is empty; the source has material at |Y| >= 4.65 mm")
    return failures


def solid_count(shape):
    explorer = TopExp_Explorer(shape, TopAbs_SOLID)
    count = 0
    while explorer.More():
        count += 1
        explorer.Next()
    return count


def check_solid_count(models):
    """Hard gate: every feature must be exactly one connected solid at the
    default parameters.  A through-cut that removes a central post leaves
    floating bosses and yields extra solids."""
    failures = []
    for feature, model in models.items():
        count = solid_count(model)
        if count != 1:
            failures.append(
                f"{feature}: mirror yields {count} connected solids; expected exactly 1"
            )
    return failures


def check_mirror_regressions(models):
    failures = []
    for feature, (expected_volume, expected_bbox) in MIRROR_PINS.items():
        volume, bbox = measure(models[feature])
        volume_delta = volume - expected_volume
        bbox_delta = [bbox[i] - expected_bbox[i] for i in range(6)]
        if abs(volume_delta) > MIRROR_VOLUME_TOLERANCE_MM3:
            failures.append(
                f"{feature}: mirror volume {volume:.12f} differs from the mirror-derived pin "
                f"{expected_volume:.12f} by {volume_delta:+.12f} mm^3"
            )
        if max(abs(value) for value in bbox_delta) > MIRROR_BBOX_TOLERANCE_MM:
            failures.append(f"{feature}: mirror bbox differs from the mirror-derived pin: {bbox_delta}")
    return failures


def check_loft_boundary():
    failures = []
    with open(FEATURE_SCRIPT, encoding="utf-8") as handle:
        feature_script = handle.read()
    bounds_match = re.search(
        r"const PINKY_PROXIMAL_SKIN_WALL_BOUNDS\s*=\s*\{(.*?)\}\s*as LengthBoundSpec",
        feature_script,
        re.DOTALL,
    )
    if not bounds_match:
        failures.append("FeatureScript proximal-skin bounds are missing")
    else:
        meter_match = re.search(
            r"\(meter\)\s*:\s*\[\s*[0-9.]+\s*,\s*[0-9.]+\s*,\s*([0-9.]+)\s*\]",
            bounds_match.group(1),
        )
        if not meter_match or abs(float(meter_match.group(1)) * 1000 - SKIN_MAX_WALL_MM) > 1e-9:
            failures.append("FeatureScript proximal-skin dialog maximum is not 5 mm")
    if "definition.wallThickness > PINKY_PROXIMAL_SKIN_MAX_WALL * millimeter" not in feature_script:
        failures.append("FeatureScript proximal-skin runtime maximum check is missing")

    section_builder = globals().get("proximal_skin_inner_specs")
    if section_builder is None:
        failures.append("parameterized proximal_skin_inner_specs builder is missing")
    else:
        sections = section_builder(SKIN_MAX_WALL_MM)
        positions = [section[0] for section in sections]
        if any(positions[i] >= positions[i + 1] for i in range(len(positions) - 1)):
            failures.append(f"proximal-skin inner sections are not strictly increasing at 5 mm: {positions}")
        expected_last = SKIN_TIP_Z_MM - SKIN_MAX_WALL_MM
        if abs(positions[-1] - expected_last) > 1e-9:
            failures.append(f"proximal-skin last inner Z {positions[-1]} != {expected_last}")
        if positions[-1] <= SKIN_PRIOR_INNER_Z_MM:
            failures.append("proximal-skin cap ordering is reversed at the advertised 5 mm limit")
        outer_positions = [row[0] for row in PROXIMAL_SKIN_OUTER]
        if any(outer_positions[i] >= outer_positions[i + 1] for i in range(len(outer_positions) - 1)):
            failures.append(f"proximal-skin outer sections are not strictly increasing: {outer_positions}")

    try:
        shape = proximal_skin(wall_thickness=SKIN_MAX_WALL_MM)
        volume, bbox = measure(shape)
        if not math.isfinite(volume) or volume <= 0 or bbox is None:
            failures.append("proximal-skin 5 mm boundary model is empty or non-finite")
    except Exception as exc:
        failures.append(f"proximal-skin 5 mm boundary model failed: {type(exc).__name__}: {exc}")

    try:
        proximal_skin(wall_thickness=SKIN_MAX_WALL_MM + 0.000001)
    except ValueError:
        pass
    except Exception as exc:
        failures.append(f"proximal-skin beyond-limit rejection used {type(exc).__name__}, expected ValueError")
    else:
        failures.append("proximal-skin accepted 5.000001 mm beyond its advertised maximum")
    return failures


def _union_orchestration_failures(text):
    """Every UNION opBoolean must be tools-only, with no targets field, and the
    helper must iterate from index 0."""
    failures = []
    for block in re.findall(
        r"opBoolean\(context[^\n]*\{(.*?)\n\s*\}\s*\);",
        text,
        re.DOTALL,
    ):
        if "BooleanOperationType.UNION" in block and '"targets"' in block:
            failures.append("UNION opBoolean carries targets; the first tool body would not merge")
    return failures


def _union_loop_failures(text):
    """A tools-only UNION helper must loop over every body from index 0."""
    failures = []
    helper_match = re.search(r"function\s+(\w*[Uu]nion\w*)\s*\(.*?\n\}", text, re.DOTALL)
    if not helper_match:
        failures.append("union helper is missing")
        return failures
    helper = helper_match.group(0)
    if "for (var i = 0; i < size(bodyIds); i += 1)" not in helper:
        failures.append("union helper does not iterate all bodyIds from index 0")
    if re.search(r"for \(var i = 1; i < size\(bodyIds\); i \+= 1\)", helper):
        failures.append("union helper excludes bodyIds[0] from the UNION tools")
    if '"targets"' in helper:
        failures.append("union helper supplies targets for a UNION")
    return failures


def check_union_orchestration():
    failures = []
    with open(FEATURE_SCRIPT, encoding="utf-8") as handle:
        feature_script = handle.read()
    failures.extend(_union_orchestration_failures(feature_script))
    failures.extend(_union_loop_failures(feature_script))

    if "PINKY_unionBodies(context, loftId + \"spanUnion\", spanIds);" not in feature_script:
        failures.append("PINKY_loft does not union all span bodies")
    if not re.search(r"PINKY_unionBodies\(context, loftId \+ \"spanUnion\", spanIds\);\s*\n\s*return spanIds\[0\];", feature_script):
        failures.append("PINKY_loft does not return the first span body after union")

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
    defective_failures = _union_orchestration_failures(defective_union) + _union_loop_failures(defective_union)
    if not defective_failures:
        failures.append("union orchestration regression does not detect the defective fixture")
    else:
        if not any("index 0" in failure for failure in defective_failures):
            failures.append("union orchestration regression does not detect a loop starting above index 0")

    feature_names = list(CASES)
    starts = [feature_script.index(f"export const {name}") for name in feature_names]
    for index, name in enumerate(feature_names):
        end = starts[index + 1] if index + 1 < len(starts) else len(feature_script)
        segment = feature_script[starts[index]:end]
        actual_arrays = [
            [item.strip() for item in match.split(",")]
            for match in re.findall(
                r"PINKY_unionBodies\(context,\s*[^,]+,\s*\[([^\]]+)\]", segment, re.DOTALL
            )
        ]
        expected_arrays = UNION_PLAN[name]
        if actual_arrays != expected_arrays:
            failures.append(
                f"{name}: UNION plan {actual_arrays} != shared orchestration {expected_arrays}"
            )
        for label, first_id in UNION_DOWNSTREAM_REQUIRED[name].items():
            label_match = re.search(
                r"PINKY_unionBodies\(context,\s*id \+ \"" + re.escape(label) + r"\",\s*\[([^\]]+)\]",
                segment,
                re.DOTALL,
            )
            if not label_match:
                failures.append(f"{name}: union call {label} is missing")
                continue
            call_start = label_match.start()
            if first_id not in [item.strip() for item in label_match.group(1).split(",")]:
                failures.append(f"{name}: {label} does not merge downstream target {first_id}")
            if first_id not in segment[call_start + len(label_match.group(0)):]:
                failures.append(f"{name}: downstream target {first_id} is not used after {label}")
        subtraction_targets = re.findall(
            r"PINKY_subtractBodies\(context,\s*[^,]+,\s*([^,]+),", segment
        )
        subtraction_targets = [target.strip() for target in subtraction_targets]
        if subtraction_targets != SUBTRACT_TARGET_CONTRACT[name]:
            failures.append(
                f"{name}: subtraction targets {subtraction_targets} != "
                f"shared downstream contract {SUBTRACT_TARGET_CONTRACT[name]}"
            )

    for name in ("orcaPinkyProximalSkin",):
        skin_start = feature_script.index(f"export const {name}")
        skin_index = feature_names.index(name)
        skin_end = starts[skin_index + 1] if skin_index + 1 < len(starts) else len(feature_script)
        segment = feature_script[skin_start:skin_end]
        if "const outerId = PINKY_loftSpecs(" not in segment or "const innerId = PINKY_loftSpecs(" not in segment:
            failures.append(f"{name}: loft return IDs are not retained for orchestration")
        elif "PINKY_subtractBodies(context, id + \"hollow\", outerId, [innerId])" not in segment:
            failures.append(f"{name}: returned outer loft body is not the subtraction target")
    return failures


def _literal_length(node, assignments):
    if isinstance(node, ast.List):
        return len(node.elts)
    if isinstance(node, ast.Name):
        return _literal_length(assignments[node.id], assignments)
    if isinstance(node, ast.BinOp) and isinstance(node.op, ast.Add):
        left = _literal_length(node.left, assignments)
        right = _literal_length(node.right, assignments)
        if left is not None and right is not None:
            return left + right
    return None


def _mirror_stages(feature):
    source = inspect.getsource(globals()[{
        "orcaPinkyProximalBody": "proximal_body",
        "orcaPinkyProximalSkin": "proximal_skin",
    }[feature]])
    tree = ast.parse(textwrap.dedent(source))
    function = tree.body[0]
    assignments = {}
    for node in ast.walk(function):
        if isinstance(node, ast.Assign) and isinstance(node.value, (ast.List, ast.BinOp)):
            for target in node.targets:
                if isinstance(target, ast.Name):
                    assignments[target.id] = node.value
    calls = [node for node in ast.walk(function) if isinstance(node, ast.Call)]
    stages = []
    for call in sorted(calls, key=lambda node: node.lineno):
        name = call.func.id if isinstance(call.func, ast.Name) else None
        if name == "fuse_all" and call.args:
            length = _literal_length(call.args[0], assignments)
            if length is not None:
                stages.append(("union", length))
        elif name == "cut_all" and len(call.args) >= 2:
            length = _literal_length(call.args[1], assignments)
            if length is not None:
                stages.append(("cut", length + 1))
        elif (
            (isinstance(call.func, ast.Attribute) and call.func.attr == "Cut"
             and isinstance(call.func.value, ast.Name)
             and call.func.value.id == "BRepAlgoAPI_Cut")
            or (isinstance(call.func, ast.Name) and call.func.id == "BRepAlgoAPI_Cut")
        ):
            stages.append(("cut", len(call.args)))
    return stages


def _feature_script_stages(feature, feature_script):
    names = list(CASES)
    start = feature_script.index(f"export const {feature}")
    next_index = names.index(feature) + 1
    end = feature_script.index(f"export const {names[next_index]}") if next_index < len(names) else len(feature_script)
    segment = feature_script[start:end]
    matches = []
    for match in re.finditer(
        r"PINKY_unionBodies\(context,\s*[^,]+,\s*\[([^\]]+)\]", segment, re.DOTALL
    ):
        tools = [item.strip() for item in match.group(1).split(",")]
        matches.append((match.start(), ("union", len(tools))))
    for match in re.finditer(
        r"PINKY_subtractBodies\(context,\s*[^,]+,\s*[^,]+,\s*\[([^\]]+)\]",
        segment,
        re.DOTALL,
    ):
        tools = [item.strip() for item in match.group(1).split(",")]
        matches.append((match.start(), ("cut", len(tools) + 1)))
    return [stage for _, stage in sorted(matches)]


def check_mirror_operation_orchestration():
    with open(FEATURE_SCRIPT, encoding="utf-8") as handle:
        feature_script = handle.read()
    failures = []
    for feature in CASES:
        expected = _feature_script_stages(feature, feature_script)
        actual = _mirror_stages(feature)
        if actual != expected:
            failures.append(
                f"{feature}: mirror operation stages {actual} != FeatureScript stages {expected}"
            )
    return failures


def run_review_tests(models=None):
    if models is None:
        models = build_models()
    groups = [
        ("union orchestration", check_union_orchestration()),
        ("operation parity", check_mirror_operation_orchestration()),
        ("profile and primitive parity", check_profile_parity()),
        ("clevis gap", check_clevis_gap(models["orcaPinkyProximalBody"])),
        ("solid count", check_solid_count(models)),
        ("loft ruling", check_loft_ruling()),
        ("loft boundary", check_loft_boundary()),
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


def main():
    with open(MEASUREMENTS, encoding="utf-8") as handle:
        references = {record["name"]: record for record in json.load(handle)}
    models = build_models()
    rows = []
    union_failures = check_union_orchestration()
    operation_failures = check_mirror_operation_orchestration()
    parity_failures = check_profile_parity()
    clevis_failures = (
        check_clevis_gap(models["orcaPinkyProximalBody"])
        if "orcaPinkyProximalBody" in models else []
    )
    solid_failures = check_solid_count(models)
    ruling_failures = check_loft_ruling()
    boundary_failures = check_loft_boundary()
    failures = (union_failures + operation_failures + parity_failures + clevis_failures
                + solid_failures + ruling_failures + boundary_failures)
    for feature, (source, volume_tolerance, bbox_tolerance) in CASES.items():
        reference = references[source]
        if feature not in models:
            failures.append(f"{feature}: missing model for {source}")
            continue
        volume, bbox = measure(models[feature])
        reference_volume = reference["volume_mm3"] / SOURCE_SOLID_COUNTS[source]
        tight_bbox = TIGHT_BBOX[source]
        volume_delta = (volume - reference_volume) / reference_volume * 100.0
        bbox_delta = [bbox[i] - tight_bbox[i] for i in range(6)]
        conservative_bbox_delta = [bbox[i] - reference["bbox_mm"][i] for i in range(6)]
        max_bbox_delta = max(abs(value) for value in bbox_delta)
        expected_volume, expected_bbox = MIRROR_PINS[feature]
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
            "step_conservative_bbox_mm": reference["bbox_mm"],
            "step_tight_bbox_mm": tight_bbox,
            "model_bbox_mm": bbox,
            "bbox_delta_mm": bbox_delta,
            "conservative_bbox_delta_mm": conservative_bbox_delta,
            "max_abs_bbox_delta_mm": max_bbox_delta,
            "source_fidelity_volume_tolerance_pct": volume_tolerance,
            "source_fidelity_bbox_tolerance_mm": bbox_tolerance,
            "mirror_pin_origin": "mirror-derived",
            "mirror_expected_volume_mm3": expected_volume,
            "mirror_volume_delta_mm3": mirror_volume_delta,
            "mirror_volume_tolerance_mm3": MIRROR_VOLUME_TOLERANCE_MM3,
            "mirror_expected_bbox_mm": expected_bbox,
            "mirror_bbox_delta_mm": mirror_bbox_delta,
            "mirror_max_abs_bbox_delta_mm": mirror_max_bbox_delta,
            "mirror_bbox_tolerance_mm": MIRROR_BBOX_TOLERANCE_MM,
        }
        rows.append(row)
        if not math.isfinite(volume) or volume <= 0:
            failures.append(f"{feature}: non-positive or non-finite volume {volume}")
        if abs(volume_delta) > volume_tolerance:
            failures.append(
                f"{feature}: source-fidelity volume delta {volume_delta:+.3f}% exceeds +/-{volume_tolerance:.3f}%"
            )
        if max_bbox_delta > bbox_tolerance:
            failures.append(
                f"{feature}: source-fidelity bbox delta {max_bbox_delta:.6f} mm exceeds {bbox_tolerance:.6f} mm"
            )
        if abs(mirror_volume_delta) > MIRROR_VOLUME_TOLERANCE_MM3:
            failures.append(
                f"{feature}: mirror regression volume delta {mirror_volume_delta:+.12f} mm^3 "
                f"exceeds +/-{MIRROR_VOLUME_TOLERANCE_MM3:.6f} mm^3"
            )
        if mirror_max_bbox_delta > MIRROR_BBOX_TOLERANCE_MM:
            failures.append(
                f"{feature}: mirror regression bbox delta {mirror_max_bbox_delta:.9f} mm "
                f"exceeds {MIRROR_BBOX_TOLERANCE_MM:.9f} mm"
            )

    for row in rows:
        print(
            f"{row['name']:28s} model {row['model_volume_mm3']:10.3f}  "
            f"STEP {row['step_volume_mm3']:10.3f}  source {row['volume_delta_pct']:+8.3f}%  "
            f"mirror dV {row['mirror_volume_delta_mm3']:+.9f} mm^3  "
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
    write_visual_report(models, references, rows)
    print(f"PASS {len(rows)} source-fidelity volume/bbox comparison cases")
    print(f"PASS {len(rows)} mirror-derived regression cases")
    if not union_failures:
        print("PASS union orchestration")
    if not operation_failures:
        print("PASS operation parity")
    if not parity_failures:
        print("PASS profile and primitive parity")
    if not clevis_failures:
        print("PASS clevis gap")
    if not solid_failures:
        print("PASS solid count")
    if not ruling_failures:
        print("PASS loft ruling")
    if not boundary_failures:
        print("PASS loft boundary")
    print(f"wrote {OUT}")
    return 0


if __name__ == "__main__":
    if "--review-tests" in sys.argv:
        sys.exit(run_review_tests())
    sys.exit(main())
