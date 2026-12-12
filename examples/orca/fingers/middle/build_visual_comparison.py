#!/usr/bin/env python3
"""Compare the middle-finger OpenCASCADE mirror with measured STEP definitions.

The volume/bounding-box cases intentionally precede the geometry builders.
"""

import html
import inspect
import json
import math
import os
import re
import sys

from OCP.Bnd import Bnd_Box
from OCP.BRepAdaptor import BRepAdaptor_Curve
from OCP.BRepAlgoAPI import BRepAlgoAPI_Cut, BRepAlgoAPI_Fuse, BRepAlgoAPI_Section
from OCP.BRepBndLib import BRepBndLib
from OCP.BRepCheck import BRepCheck_Analyzer
from OCP.BRepBuilderAPI import BRepBuilderAPI_MakeFace, BRepBuilderAPI_MakePolygon
from OCP.BRepGProp import BRepGProp
from OCP.BRepOffsetAPI import BRepOffsetAPI_ThruSections
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox, BRepPrimAPI_MakeCylinder, BRepPrimAPI_MakePrism
from OCP.GProp import GProp_GProps
from OCP.gp import gp_Ax2, gp_Dir, gp_Pln, gp_Pnt, gp_Vec
from OCP.TopAbs import TopAbs_EDGE, TopAbs_SHELL, TopAbs_SOLID
from OCP.TopExp import TopExp_Explorer
from OCP.TopoDS import TopoDS

HERE = os.path.dirname(os.path.abspath(__file__))
MEASUREMENTS = os.path.join(HERE, "measurements.json")
OUT = os.path.join(HERE, "visual")

# feature: (exact STEP definition, source volume tolerance %, tight bbox tolerance mm)
CASES = {
    "orcaMiddleProximalBody": ("R-M-PP v22", 30.0, 0.025),
    "orcaMiddleProximalSkin": ("M-PP-Skin v39", 20.0, 0.025),
    "orcaMiddleIntermediateBody": ("R-AP-NoSensor v13", 25.0, 0.025),
    "orcaMiddleDistalBody": ("R-IP v50", 25.0, 0.025),
    "orcaMiddleDistalSkin": ("DP-Skin-Round v47", 5.0, 0.025),
}

SOURCE_SOLID_COUNTS = {
    "R-M-PP v22": 1,
    "M-PP-Skin v39": 1,
    "R-AP-NoSensor v13": 1,
    "R-IP v50": 1,
    # The source holds two coincident copies; compare one usable skin per solid.
    "DP-Skin-Round v47": 2,
}

# Independent BRepBndLib.AddOptimal references in local millimetres.
TIGHT_BBOX = {
    "R-M-PP v22": [-8.5000001, -9.5000001, -8.5000001, 8.5000001, 9.5000001, 51.3796614979],
    "M-PP-Skin v39": [-8.682135034, -10.490027015, 4.1254308257, 10.5000001, 10.4901389973, 39.05572819],
    "R-AP-NoSensor v13": [-2.2992576685, -9.5000001, -8.5000001, 23.5000001, 9.5000001, 8.5000001],
    "R-IP v50": [-8.0000001, -7.5, -8.0000001, 8.0000001, 7.5, 22.1662030836],
    "DP-Skin-Round v47": [-12.7183617252, -9.9381632857, 6.558789131, 9.5735868598, 9.9381632852, 42.215590531],
}


FEATURE_SCRIPT = os.path.join(HERE, "orca-middle-finger.fs")

# Shared measured contract. The FeatureScript module repeats these numbers in
# MIDDLE_-prefixed constants; check_profile_parity rejects any drift.
PROXIMAL_BASE_BORE_PROFILE = {"radius": 2.9, "flat": 2.634, "y0": -9.6, "y1": 9.6}
PROXIMAL_WEB = [
    (-5.3934, 38.573), (-4.6107, 39.0059), (-2.6208, 38.358),
    (0.7428, 28.6468), (2.6779, 28.8341), (3.7342, 36.3094),
    (6.6957, 35.2315), (0.7421, 1.9403), (1.6837, 0.0731),
    (6.8125, -8.1977), (5.5, -8.5), (0.0, -8.5), (-8.5, 0.0),
    (-7.8982, 3.1413), (-6.6068, 6.6924), (-2.2815, 1.42),
    (-2.3488, 1.05), (-0.7421, 1.9403), (-0.037, 21.9507),
    (-0.3436, 23.9922),
]
PROXIMAL_REINFORCEMENT = [
    (1.8062, 8.5616), (1.4907, 7.6053), (4.8678, 6.0305),
    (5.3975, 6.8869), (6.7029, 5.6244), (8.5, 4.7864),
    (8.5, -2.0767), (7.6282, -4.2864), (8.4873, -5.7762),
    (5.5, -8.5), (0.0, -8.5), (-7.8982, 3.1413),
    (-5.4501, 10.6546), (0.0, 8.75),
]
PROXIMAL_BASE = [
    (-4.4797, 8.5), (7.0, 8.5), (7.0, -5.5), (5.5, -7.0),
    (0.0, -7.0), (-7.0, 0.0), (-6.5044, 2.587),
]
PROXIMAL_TAB = [
    (-5.3146, 40.5445), (-6.3035, 43.6436), (-6.1201, 48.831),
    (-3.2698, 47.6121), (0.5, 49.5), (3.5346, 48.7571),
    (6.4211, 51.3797), (8.5, 46.0), (8.5, 36.1711),
    (1.2766, 38.8002), (0.0769, 39.0113), (-1.4896, 39.3466),
]
PROXIMAL_CHEEK = [
    (-2.722, 16.697), (7.0, 16.697), (8.5, 24.948),
    (8.5, 36.171), (1.2766, 38.8002), (-5.626, 38.673),
    (-3.732, 24.924),
]
PROXIMAL_SKIN_OUTER = [
    {"position": 4.1254308257, "u0": -8.682135034, "u1": 10.5, "v0": -10.490027015, "v1": 10.4901389973, "corner": 3.0},
    {"position": 13.854266343, "u0": -6.767216, "u1": 10.5, "v0": -9.623243, "v1": 9.623152, "corner": 3.5},
    {"position": 24.570652174, "u0": -8.665327, "u1": 10.5, "v0": -10.124155, "v1": 10.1242, "corner": 4.0},
    {"position": 35.287038005, "u0": -7.853911, "u1": 10.5, "v0": -10.488162, "v1": 10.488162, "corner": 3.5},
    {"position": 39.05572819, "u0": -8.27, "u1": 9.27, "v0": -7.122, "v1": 7.122, "corner": 2.5},
]
PROXIMAL_SKIN_INNER_MIDDLE = [
    {"position": 13.854266343, "u0": -4.735401, "u1": 8.5, "v0": -4.512299, "v1": 4.512299, "corner": 1.5},
    {"position": 24.570652174, "u0": -3.728557, "u1": 8.5, "v0": -6.206669, "v1": 6.206669, "corner": 1.5},
    {"position": 35.287038005, "u0": -5.565874, "u1": 8.5, "v0": -8.762747, "v1": 8.762747, "corner": 2.0},
]
PROXIMAL_SKIN_INNER_START_Z = 3.9
PROXIMAL_SKIN_INNER_END_Z = 39.3
PROXIMAL_SKIN_MAX_WALL_MM = 6.0
PROXIMAL_BASE_POCKET_Y_MM = 1.75
PROXIMAL_BASE_POCKET_OUTER_Y_MM = 9.6
PROXIMAL_BOSS_OUTER_Y_MM = 7.5
PROXIMAL_POST_X_MM = 1.2988
PROXIMAL_POST_Z_MM = 1.05
PROXIMAL_POST_RADIUS_MM = 1.05
PROXIMAL_POST_Y_MM = 7.5

INTERMEDIATE_BASE = [
    (10.6312, -1.45), (12.3564, -0.7151), (12.3564, 0.3151),
    (11.4378, 1.05), (7.9788, 1.05), (8.1821, 2.0134),
    (9.9347, 6.8288), (0.0, 8.5), (-2.2992577, 8.1831),
    (-2.1354, 3.5), (-2.1354, -8.2274), (0.0, -8.5),
    (4.7401, -8.2365), (5.9081, -5.3939), (7.8675, -1.45),
]
INTERMEDIATE_END = [
    (20.468, -4.2857), (20.9381, -3.3719), (23.5, 0.0),
    (20.9381, 3.3719), (20.468, 4.2857), (21.4041, 6.8577),
    (20.0, 7.0), (12.7058, 7.3968), (12.7058, -7.3964), (20.0, -7.0),
    (21.4041, -6.8577),
]
INTERMEDIATE_BRIDGE_SLOT_X0_MM = 9.3887
INTERMEDIATE_BRIDGE_SLOT_X1_MM = 11.4378

DISTAL_BASE = [
    (6.0, -6.5), (6.5, -6.0), (6.5, 8.0), (-2.7738, 8.0),
    (-5.3211, 3.7331), (-8.0, 0.0), (0.0, -6.5),
]
DISTAL_WEB = [
    (7.5646, -7.2458), (6.0, -8.0), (0.0, -8.0), (-8.0, 0.0),
    (-6.5491, 4.5945), (-6.2215, 5.0701), (2.0, 9.0),
    (2.0, 12.0), (5.0, 12.0), (5.0, 9.0), (4.0257, 0.453),
    (4.5359, -2.0),
]
DISTAL_SIDE = [
    (1.205, 12.0), (5.505, 12.0), (8.0, 14.0), (8.0, 22.1662031),
    (6.5, 21.4667), (3.3546, 20.0), (-1.2909, 17.8338),
]
DISTAL_SKIN_OUTER = [
    (6.558789131, (-3.964, 9.5735868598, -9.0, 9.0, 2.0)),
    (20.29472631, (-4.942, 9.456, -9.9381632857, 9.9381632852, 3.0)),
    (37.5330327053, (-12.7183617252, -1.289, -8.039, 8.039, 2.0)),
    (42.215590531, (-8.724, -6.546, -4.744, 4.744, 1.0)),
]
DISTAL_SKIN_INNER_FIXED = [
    (6.3, (-2.116, 8.0, -5.0, 5.0, 1.5)),
    (20.29472631, (-2.116, 8.0, -6.5, 6.5, 1.5)),
    (37.5330327053, (-5.093, -2.156, -5.733, 5.733, 1.0)),
]
DISTAL_SKIN_CAP = (-7.9, -6.8, -3.5, 3.5, 0.5)
DISTAL_SKIN_MAX_WALL_MM = 4.5
DISTAL_SKIN_TIP_Z_MM = 42.215590531
DISTAL_SKIN_PRIOR_INNER_Z_MM = 37.5330327053
DISTAL_BEARING_POCKET_Y_MM = 2.0


def chamfered_rect(u0, u1, v0, v1, corner):
    """Eight-point spline simplification shared with FeatureScript sketches."""
    c = min(corner, (u1 - u0) / 2, (v1 - v0) / 2)
    return [
        (u0 + c, v0), (u1 - c, v0), (u1, v0 + c), (u1, v1 - c),
        (u1 - c, v1), (u0 + c, v1), (u0, v1 - c), (u0, v0 + c),
    ]


def section_points(spec):
    return chamfered_rect(spec["u0"], spec["u1"], spec["v0"], spec["v1"], spec["corner"])


def stadium(cx, cy, radius=2.9, flat=2.634, segments=6):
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


def prism_xy(points, z0, z1):
    return prism(points, lambda p: (p[0], p[1], z0), (0, 0, z1 - z0))


def cylinder(start, end, radius):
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


def loft_sections(sections, axis):
    """Loft each adjacent pair separately, mirroring the FeatureScript spans."""
    to_xyz = {
        "x": lambda position: lambda p: (position, p[0], p[1]),
        "y": lambda position: lambda p: (p[0], position, p[1]),
        "z": lambda position: lambda p: (p[0], p[1], position),
    }[axis]
    spans = []
    for index in range(len(sections) - 1):
        builder = BRepOffsetAPI_ThruSections(True, True, 1e-6)
        for section_index in (index, index + 1):
            position, points = sections[section_index]
            builder.AddWire(polygon_wire(points, to_xyz(position)))
        builder.Build()
        if not builder.IsDone():
            raise RuntimeError(f"section loft {axis} span {index} failed")
        spans.append(builder.Shape())
    return fuse_all(spans)


def proximal_base_bore_tool():
    profile = PROXIMAL_BASE_BORE_PROFILE
    return prism_xz(
        stadium(0.0, 0.0, radius=profile["radius"], flat=profile["flat"]),
        profile["y0"],
        profile["y1"],
    )


def proximal_body():
    parts = [
        prism_xz(PROXIMAL_WEB, 0.75, 2.8),
        prism_xz(PROXIMAL_REINFORCEMENT, -2.5, -1.5),
        prism_xz(PROXIMAL_BASE, -8.0, 8.0),
        box((7.0, -8.0, -5.5), (8.5, 8.0, 46.0)),
        prism_xz(PROXIMAL_CHEEK, 4.15, 6.5),
        prism_xz(PROXIMAL_CHEEK, -6.5, -4.15),
        prism_xz(PROXIMAL_TAB, -9.5, 9.5),
    ]
    body = fuse_all(parts)
    body = cut_all(body, [
        prism_xz(stadium(0.0, 0.0), PROXIMAL_BASE_POCKET_Y_MM,
                 PROXIMAL_BASE_POCKET_OUTER_Y_MM),
        prism_xz(stadium(0.0, 0.0), -PROXIMAL_BASE_POCKET_OUTER_Y_MM,
                 -PROXIMAL_BASE_POCKET_Y_MM),
        cylinder((0.5, -9.6, 46.0), (0.5, 9.6, 46.0), 3.5),
    ])
    bosses = [
        cylinder((0, 4.35, 0), (0, PROXIMAL_BOSS_OUTER_Y_MM, 0), 1.9),
        cylinder((0, -PROXIMAL_BOSS_OUTER_Y_MM, 0), (0, -4.35, 0), 1.9),
        cylinder((0, 4.35, 23), (0, PROXIMAL_BOSS_OUTER_Y_MM, 23), 1.9),
        cylinder((0, -PROXIMAL_BOSS_OUTER_Y_MM, 23), (0, -4.35, 23), 1.9),
        cylinder((-PROXIMAL_POST_X_MM, -PROXIMAL_POST_Y_MM, PROXIMAL_POST_Z_MM),
                 (-PROXIMAL_POST_X_MM, PROXIMAL_POST_Y_MM, PROXIMAL_POST_Z_MM),
                 PROXIMAL_POST_RADIUS_MM),
        cylinder((PROXIMAL_POST_X_MM, -PROXIMAL_POST_Y_MM, PROXIMAL_POST_Z_MM),
                 (PROXIMAL_POST_X_MM, PROXIMAL_POST_Y_MM, PROXIMAL_POST_Z_MM),
                 PROXIMAL_POST_RADIUS_MM),
    ]
    return fuse_all([body] + bosses)


def proximal_skin_inner_specs(wall_thickness):
    if wall_thickness <= 0 or wall_thickness > PROXIMAL_SKIN_MAX_WALL_MM:
        raise ValueError(
            f"proximal-skin wall thickness must be in (0, {PROXIMAL_SKIN_MAX_WALL_MM}] mm"
        )
    outer_first = PROXIMAL_SKIN_OUTER[0]
    outer_last = PROXIMAL_SKIN_OUTER[-1]
    first = {
        "position": PROXIMAL_SKIN_INNER_START_Z,
        "u0": outer_first["u0"] + wall_thickness,
        "u1": outer_first["u1"] - wall_thickness,
        "v0": outer_first["v0"] + wall_thickness,
        "v1": outer_first["v1"] - wall_thickness,
        "corner": 2.5,
    }
    last = {
        "position": PROXIMAL_SKIN_INNER_END_Z,
        "u0": outer_last["u0"] + wall_thickness,
        "u1": outer_last["u1"] - wall_thickness,
        "v0": outer_last["v0"] + wall_thickness,
        "v1": outer_last["v1"] - wall_thickness,
        "corner": 1.0,
    }
    return [first] + PROXIMAL_SKIN_INNER_MIDDLE + [last]


def proximal_skin(wall_thickness=2.0):
    outer = [(spec["position"], section_points(spec)) for spec in PROXIMAL_SKIN_OUTER]
    inner = [
        (spec["position"], section_points(spec))
        for spec in proximal_skin_inner_specs(wall_thickness)
    ]
    return BRepAlgoAPI_Cut(loft_sections(outer, "z"), loft_sections(inner, "z")).Shape()


def intermediate_body():
    base = prism_xz(INTERMEDIATE_BASE, -8.0, 8.0)
    end = prism_xy(INTERMEDIATE_END, -4.35, 4.35)
    bridge = box((7.8, -4.65, -1.45), (13.0, 4.65, 1.05))
    body = fuse_all([base, end, bridge])
    tools = [
        cylinder((0, -9.6, 0), (0, 9.6, 0), 4.1),
        # Measured bridge slot leaves the Y-side bridge material connected.
        box((INTERMEDIATE_BRIDGE_SLOT_X0_MM, -3.15, -1.45),
             (INTERMEDIATE_BRIDGE_SLOT_X1_MM, 3.15, 1.05)),
        # Blind mid-slot preserves the measured rounded distal tip connection.
        prism_xy(stadium(20.0, 0.0), -3.7, 3.7),
        cylinder((18.72723, 5.35071, -1.65), (18.72723, 5.35071, 1.25), 2.0),
        cylinder((18.72723, -5.35071, -1.65), (18.72723, -5.35071, 1.25), 2.0),
    ]
    body = cut_all(body, tools)
    washers = [
        cylinder((0, 7.7, 0), (0, 9.5, 0), 4.1),
        cylinder((0, -9.5, 0), (0, -7.7, 0), 4.1),
    ]
    body = fuse_all([body] + washers)
    return cut_all(body, [
        cylinder((0, -9.6, 0), (0, 9.6, 0), 3.5),
        box((-4.2, 7.7, -4.2), (-2.2992577, 9.6, 4.2)),
        box((-4.2, -9.6, -4.2), (-2.2992577, -7.7, 4.2)),
    ])


def distal_body():
    parts = [
        prism_xz(DISTAL_BASE, -4.35, 4.35),
        prism_xz(DISTAL_WEB, -0.875, 0.875),
        box((6.5, -5.0, -6.0), (8.0, 5.0, 22.1662031)),
        prism_xz(DISTAL_SIDE, 4.15, 6.5),
        prism_xz(DISTAL_SIDE, -6.5, -4.15),
        box((-1.2909, -4.15, 20.0), (8.0, 4.15, 22.1662031)),
    ]
    body = fuse_all(parts)
    body = cut_all(body, [
        prism_xz(stadium(0.0, 0.0), DISTAL_BEARING_POCKET_Y_MM, 7.6),
        prism_xz(stadium(0.0, 0.0), -7.6, -DISTAL_BEARING_POCKET_Y_MM),
        cylinder((-1.5, 0.0, 16.0), (8.2, 0.0, 16.0), 0.75),
        cylinder((6.4, 0.0, 16.0), (8.2, 0.0, 16.0), 1.75),
    ])
    bosses = [
        cylinder((0, DISTAL_BEARING_POCKET_Y_MM, 0), (0, 7.5, 0), 1.9),
        cylinder((0, -7.5, 0), (0, -DISTAL_BEARING_POCKET_Y_MM, 0), 1.9),
    ]
    return fuse_all([body] + bosses)


def distal_skin_inner_sections(wall_thickness):
    if wall_thickness <= 0 or wall_thickness > DISTAL_SKIN_MAX_WALL_MM:
        raise ValueError(
            f"distal-skin wall thickness must be in (0, {DISTAL_SKIN_MAX_WALL_MM}] mm"
        )
    last_z = DISTAL_SKIN_TIP_Z_MM - wall_thickness
    if last_z <= DISTAL_SKIN_PRIOR_INNER_Z_MM:
        raise ValueError("distal-skin inner sections would reverse or overlap")
    cap = DISTAL_SKIN_CAP
    sections = [
        (position, chamfered_rect(*dimensions))
        for position, dimensions in DISTAL_SKIN_INNER_FIXED
    ]
    return sections + [(last_z, chamfered_rect(*cap))]


def distal_skin(wall_thickness=2.0):
    outer = [(position, chamfered_rect(*dimensions)) for position, dimensions in DISTAL_SKIN_OUTER]
    inner = distal_skin_inner_sections(wall_thickness)
    return BRepAlgoAPI_Cut(loft_sections(outer, "z"), loft_sections(inner, "z")).Shape()


def build_models():
    """Return the FeatureScript operation mirror, keyed by exported feature."""
    return {
        "orcaMiddleProximalBody": proximal_body(),
        "orcaMiddleProximalSkin": proximal_skin(),
        "orcaMiddleIntermediateBody": intermediate_body(),
        "orcaMiddleDistalBody": distal_body(),
        "orcaMiddleDistalSkin": distal_skin(),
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


def solid_count(shape):
    explorer = TopExp_Explorer(shape, TopAbs_SOLID)
    count = 0
    while explorer.More():
        count += 1
        explorer.Next()
    return count


def check_solid_counts(models):
    failures = []
    for feature, shape in models.items():
        count = solid_count(shape)
        if count != 1:
            failures.append(f"{feature}: mirror has {count} solids, expected exactly 1")
        if not BRepCheck_Analyzer(shape).IsValid():
            failures.append(f"{feature}: BRepCheck_Analyzer reports an invalid shape")
        explorer = TopExp_Explorer(shape, TopAbs_SHELL)
        shells = 0
        while explorer.More():
            shells += 1
            explorer.Next()
        if shells != 1:
            failures.append(f"{feature}: mirror has {shells} shells, expected exactly 1")
    return failures


def _fs_vector_array(name, text):
    match = re.search(
        r"const MIDDLE_" + re.escape(name) + r"\s*=\s*\[(.*?)\]\s*;",
        text,
        re.DOTALL,
    )
    if not match:
        return None
    return [
        (float(x), float(y))
        for x, y in re.findall(
            r"vector\(\s*(-?[0-9.]+)\s*,\s*(-?[0-9.]+)\s*\)\s*\*\s*millimeter",
            match.group(1),
        )
    ]


def _fs_section_specs(name, text):
    match = re.search(
        r"const MIDDLE_" + re.escape(name) + r"\s*=\s*\[(.*?)\]\s*;",
        text,
        re.DOTALL,
    )
    if not match:
        return None
    specs = []
    for block in re.findall(r"\{(.*?)\}", match.group(1), re.DOTALL):
        specs.append({
            key: float(value)
            for key, value in re.findall(
                r'"(position|u0|u1|v0|v1|corner)"\s*:\s*(-?[0-9.]+)',
                block,
            )
        })
    return specs


def _union_orchestration_failures(text):
    """Every UNION opBoolean must be tools-only, with no targets field."""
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
    return failures


def check_profile_parity():
    """Require FeatureScript measured profiles to equal the mirror contract."""
    failures = []
    try:
        with open(FEATURE_SCRIPT, encoding="utf-8") as handle:
            text = handle.read()
    except OSError as exc:
        return [f"cannot read FeatureScript mirror contract: {exc}"]
    if "FeatureScript 3132;" not in text or 'version : "3132.0"' not in text:
        failures.append("FeatureScript header is not 3132/common.fs 3132.0")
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
        failures.append("union orchestration regression does not detect the targets-on-UNION defect")
    for name in ("PROXIMAL_WEB", "PROXIMAL_REINFORCEMENT", "PROXIMAL_BASE",
                 "PROXIMAL_TAB", "PROXIMAL_CHEEK", "INTERMEDIATE_BASE",
                 "INTERMEDIATE_END", "DISTAL_BASE", "DISTAL_WEB", "DISTAL_SIDE"):
        expected = globals()[name]
        actual = _fs_vector_array(name, text)
        if actual is None or len(actual) != len(expected) or any(
            abs(actual[i][axis] - expected[i][axis]) > 1e-9 for i in range(len(expected)) for axis in (0, 1)
        ):
            failures.append(f"MIDDLE_{name} differs from the shared mirror profile")
    for name in ("PROXIMAL_SKIN_OUTER", "PROXIMAL_SKIN_INNER_MIDDLE"):
        expected = globals()[name]
        actual = _fs_section_specs(name, text)
        if actual is None or len(actual) != len(expected) or any(
            any(abs(spec[key] - expected[i][key]) > 1e-9 for key in expected[i])
            for i, spec in enumerate(actual)
        ):
            failures.append(f"MIDDLE_{name} differs from the shared mirror section contract")
    for name, expected in (
        ("PROXIMAL_SKIN_INNER_START_Z", PROXIMAL_SKIN_INNER_START_Z),
        ("PROXIMAL_SKIN_INNER_END_Z", PROXIMAL_SKIN_INNER_END_Z),
        ("PROXIMAL_SKIN_MAX_WALL", PROXIMAL_SKIN_MAX_WALL_MM),
        ("PROXIMAL_BASE_POCKET_Y", PROXIMAL_BASE_POCKET_Y_MM),
        ("PROXIMAL_BASE_POCKET_OUTER_Y", PROXIMAL_BASE_POCKET_OUTER_Y_MM),
        ("PROXIMAL_BOSS_OUTER_Y", PROXIMAL_BOSS_OUTER_Y_MM),
        ("PROXIMAL_POST_X", PROXIMAL_POST_X_MM),
        ("PROXIMAL_POST_Z", PROXIMAL_POST_Z_MM),
        ("PROXIMAL_POST_RADIUS", PROXIMAL_POST_RADIUS_MM),
        ("PROXIMAL_POST_Y", PROXIMAL_POST_Y_MM),
        ("INTERMEDIATE_BRIDGE_SLOT_X0", INTERMEDIATE_BRIDGE_SLOT_X0_MM),
        ("INTERMEDIATE_BRIDGE_SLOT_X1", INTERMEDIATE_BRIDGE_SLOT_X1_MM),
    ):
        match = re.search(
            r"const MIDDLE_" + name + r"\s*=\s*(-?[0-9]+(?:\.[0-9]+)?)\s*;",
            text,
        )
        if not match or abs(float(match.group(1)) - expected) > 1e-9:
            failures.append(f"MIDDLE_{name} differs from the shared proximal-skin mirror contract")
    if "MIDDLE_proximalSkinInnerSpecs(definition.wallThickness / millimeter)" not in text:
        failures.append("FeatureScript proximal skin does not apply its wall parameter to the inner loft")
    bore_match = re.search(
        r"MIDDLE_stadium\(\s*0\s*\*\s*millimeter\s*,\s*0\s*\*\s*millimeter\s*,"
        r"\s*([0-9.]+)\s*\*\s*millimeter\s*,\s*([0-9.]+)\s*\*\s*millimeter",
        text,
    )
    if not bore_match or (float(bore_match.group(1)), float(bore_match.group(2))) != (
        PROXIMAL_BASE_BORE_PROFILE["radius"], PROXIMAL_BASE_BORE_PROFILE["flat"]
    ):
        failures.append("FeatureScript flattened articulation bore does not match mirror contract")
    if "fCylinder(context, baseBoreId" in text:
        failures.append("FeatureScript proximal base bore must use the stadium prism, not a cylinder")
    for token in (
        "basePocketPositiveTool", "basePocketNegativeTool",
        "postPositiveId", "postNegativeId", "bridgeSlotId",
        "bearingPocketPositiveTool", "bearingPocketNegativeTool",
        "MIDDLE_extrudeXZ(context, bearingPocketPositiveId",
    ):
        if token not in text:
            failures.append(f"FeatureScript is missing reviewed connectivity token {token}")
    if "channelToolId" in text:
        failures.append("FeatureScript intermediate still uses the bridge-severing channel tool")
    if "MIDDLE_extrudeYZ(context, bearingToolId" in text or "bearingToolId" in text:
        failures.append("FeatureScript distal bearing must use XZ stadium pockets swept along Y")
    if "MIDDLE_extrudeXY(context, endBoreId, offset, -3.7 * millimeter, 3.7 * millimeter" not in text:
        failures.append("FeatureScript distal end bore does not preserve the connecting end caps")
    if "vector(0, 7.7, 0)" not in text or "vector(0, -7.7, 0)" not in text:
        failures.append("FeatureScript intermediate washers do not overlap the measured base rim")

    for name, expected in (
        ("DISTAL_SKIN_OUTER", [[position, *dimensions] for position, dimensions in DISTAL_SKIN_OUTER]),
        ("DISTAL_SKIN_INNER_FIXED", [[position, *dimensions] for position, dimensions in DISTAL_SKIN_INNER_FIXED]),
        ("DISTAL_SKIN_CAP", [list(DISTAL_SKIN_CAP)]),
    ):
        match = re.search(
            r"const MIDDLE_" + name + r"\s*=\s*\[(.*?)\]\s*;",
            text,
            re.DOTALL,
        )
        if not match:
            failures.append(f"MIDDLE_{name} is missing")
            continue
        actual = [float(value) for value in re.findall(r"-?[0-9]+(?:\.[0-9]+)?", match.group(1))]
        expected_flat = [value for row in expected for value in row]
        if len(actual) != len(expected_flat) or any(
            abs(actual[i] - expected_flat[i]) > 1e-9 for i in range(len(actual))
        ):
            failures.append(f"MIDDLE_{name} differs from the shared distal-skin mirror contract")
    for name, expected in (
        ("DISTAL_SKIN_TIP_Z", DISTAL_SKIN_TIP_Z_MM),
        ("DISTAL_SKIN_PRIOR_INNER_Z", DISTAL_SKIN_PRIOR_INNER_Z_MM),
        ("DISTAL_SKIN_MAX_WALL", DISTAL_SKIN_MAX_WALL_MM),
        ("DISTAL_BEARING_POCKET_Y", DISTAL_BEARING_POCKET_Y_MM),
    ):
        match = re.search(
            r"const MIDDLE_" + name + r"\s*=\s*(-?[0-9]+(?:\.[0-9]+)?)\s*;",
            text,
        )
        if not match or abs(float(match.group(1)) - expected) > 1e-9:
            failures.append(f"MIDDLE_{name} differs from the mirror cap contract")

    mirror_source = (
        inspect.getsource(proximal_body) + inspect.getsource(intermediate_body)
        + inspect.getsource(distal_body) + inspect.getsource(distal_skin)
    )
    for token in ("PROXIMAL_WEB", "PROXIMAL_REINFORCEMENT", "PROXIMAL_BASE",
                  "PROXIMAL_CHEEK", "PROXIMAL_TAB", "PROXIMAL_BASE_POCKET_Y_MM",
                  "PROXIMAL_BASE_POCKET_OUTER_Y_MM", "PROXIMAL_POST_X_MM",
                  "PROXIMAL_POST_Z_MM", "PROXIMAL_POST_RADIUS_MM",
                  "PROXIMAL_POST_Y_MM", "INTERMEDIATE_END", "INTERMEDIATE_BASE",
                  "INTERMEDIATE_BRIDGE_SLOT_X0_MM", "INTERMEDIATE_BRIDGE_SLOT_X1_MM",
                  "DISTAL_BASE", "DISTAL_WEB", "DISTAL_SKIN_OUTER",
                  "distal_skin_inner_sections"):
        if token not in mirror_source:
            failures.append(f"OpenCASCADE mirror does not consume shared contract token {token}")
    return failures


def check_loft_boundaries():
    """Validate monotonic section order and distal cap rejection boundaries."""
    failures = []
    proximal_inner_builder = globals().get("proximal_skin_inner_specs")
    if proximal_inner_builder is None:
        failures.append("parameterized proximal_skin_inner_specs builder is missing")
        proximal_sections = []
    else:
        proximal_sections = proximal_inner_builder(2.0)
        max_proximal_sections = proximal_inner_builder(PROXIMAL_SKIN_MAX_WALL_MM)
        for label, sections in (
            ("proximal-skin inner default", proximal_sections),
            ("proximal-skin inner maximum", max_proximal_sections),
        ):
            positions = [section["position"] for section in sections]
            if any(positions[i] >= positions[i + 1] for i in range(len(positions) - 1)):
                failures.append(f"{label} sections are not increasing: {positions}")
            for spec in sections:
                if spec["u0"] >= spec["u1"] or spec["v0"] >= spec["v1"]:
                    failures.append(f"{label} has reversed profile extents: {spec}")
        first, last = max_proximal_sections[0], max_proximal_sections[-1]
        outer_first = PROXIMAL_SKIN_OUTER[0]
        outer_last = PROXIMAL_SKIN_OUTER[-1]
        expected_first = {
            "u0": outer_first["u0"] + PROXIMAL_SKIN_MAX_WALL_MM,
            "u1": outer_first["u1"] - PROXIMAL_SKIN_MAX_WALL_MM,
            "v0": outer_first["v0"] + PROXIMAL_SKIN_MAX_WALL_MM,
            "v1": outer_first["v1"] - PROXIMAL_SKIN_MAX_WALL_MM,
        }
        expected_last = {
            "u0": outer_last["u0"] + PROXIMAL_SKIN_MAX_WALL_MM,
            "u1": outer_last["u1"] - PROXIMAL_SKIN_MAX_WALL_MM,
            "v0": outer_last["v0"] + PROXIMAL_SKIN_MAX_WALL_MM,
            "v1": outer_last["v1"] - PROXIMAL_SKIN_MAX_WALL_MM,
        }
        for key, value in expected_first.items():
            if abs(first[key] - value) > 1e-9:
                failures.append(f"proximal-skin first inner {key} is not inset by the wall")
        for key, value in expected_last.items():
            if abs(last[key] - value) > 1e-9:
                failures.append(f"proximal-skin last inner {key} is not inset by the wall")
        try:
            proximal_skin_inner_specs(PROXIMAL_SKIN_MAX_WALL_MM + 0.000001)
        except ValueError:
            pass
        except Exception as exc:
            failures.append(f"proximal-skin over-limit rejection used {type(exc).__name__}, expected ValueError")
        else:
            failures.append("proximal-skin accepted wall thickness above its 6 mm maximum")
        try:
            boundary_shape = proximal_skin(PROXIMAL_SKIN_MAX_WALL_MM)
            boundary_volume, boundary_bbox = measure(boundary_shape)
            if not math.isfinite(boundary_volume) or boundary_volume <= 0 or boundary_bbox is None:
                failures.append("proximal-skin 6 mm boundary model is empty")
            default_volume, _ = measure(proximal_skin(2.0))
            if abs(boundary_volume - default_volume) < 1e-6:
                failures.append("proximal-skin wall parameter does not change the model")
        except Exception as exc:
            failures.append(f"proximal-skin 6 mm boundary model failed: {type(exc).__name__}: {exc}")

    for label, sections in (
        ("proximal-skin outer", PROXIMAL_SKIN_OUTER),
        ("distal-skin outer", [{"position": item[0]} for item in DISTAL_SKIN_OUTER]),
        ("distal-skin inner", [{"position": item[0]} for item in DISTAL_SKIN_INNER_FIXED]),
    ):
        positions = [section["position"] for section in sections]
        if any(positions[i] >= positions[i + 1] for i in range(len(positions) - 1)):
            failures.append(f"{label} sections are not increasing: {positions}")

    builder = globals().get("distal_skin_inner_sections")
    if builder is None:
        failures.append("parameterized distal_skin_inner_sections builder is missing")
        return failures
    sections = builder(DISTAL_SKIN_MAX_WALL_MM)
    positions = [section[0] for section in sections]
    if any(positions[i] >= positions[i + 1] for i in range(len(positions) - 1)):
        failures.append(f"distal-skin inner sections reverse at the 4.5 mm boundary: {positions}")
    if abs(positions[-1] - (DISTAL_SKIN_TIP_Z_MM - DISTAL_SKIN_MAX_WALL_MM)) > 1e-9:
        failures.append("distal-skin cap position is not tip minus wall thickness")
    try:
        distal_skin(DISTAL_SKIN_MAX_WALL_MM)
        volume, bbox = measure(distal_skin(DISTAL_SKIN_MAX_WALL_MM))
        if not math.isfinite(volume) or volume <= 0 or bbox is None:
            failures.append("distal-skin 4.5 mm boundary model is empty")
    except Exception as exc:
        failures.append(f"distal-skin 4.5 mm boundary model failed: {type(exc).__name__}: {exc}")
    try:
        distal_skin(DISTAL_SKIN_MAX_WALL_MM + 0.000001)
    except ValueError:
        pass
    except Exception as exc:
        failures.append(f"distal-skin over-limit rejection used {type(exc).__name__}, expected ValueError")
    else:
        failures.append("distal-skin accepted wall thickness above its 4.5 mm maximum")

    try:
        with open(FEATURE_SCRIPT, encoding="utf-8") as handle:
            text = handle.read()
    except OSError as exc:
        failures.append(f"cannot read FeatureScript boundary contract: {exc}")
    else:
        bounds_match = re.search(
            r"const MIDDLE_DISTAL_SKIN_WALL_BOUNDS\s*=\s*\{(.*?)\}\s*as LengthBoundSpec",
            text,
            re.DOTALL,
        )
        if not bounds_match:
            failures.append("FeatureScript distal-skin bounds are missing")
        else:
            meter_match = re.search(
                r"\(meter\)\s*:\s*\[\s*[0-9.]+\s*,\s*[0-9.]+\s*,\s*([0-9.]+)\s*\]",
                bounds_match.group(1),
            )
            if not meter_match or abs(float(meter_match.group(1)) * 1000 - DISTAL_SKIN_MAX_WALL_MM) > 1e-9:
                failures.append("FeatureScript distal-skin dialog maximum is not 4.5 mm")
        if "MIDDLE_DISTAL_SKIN_MAX_WALL * millimeter" not in text:
            failures.append("FeatureScript distal-skin runtime maximum check is missing")
        proximal_bounds_match = re.search(
            r"const MIDDLE_PROXIMAL_SKIN_WALL_BOUNDS\s*=\s*\{(.*?)\}\s*as LengthBoundSpec",
            text,
            re.DOTALL,
        )
        if not proximal_bounds_match:
            failures.append("FeatureScript proximal-skin bounds are missing")
        else:
            proximal_meter_match = re.search(
                r"\(meter\)\s*:\s*\[\s*[0-9.]+\s*,\s*[0-9.]+\s*,\s*([0-9.]+)\s*\]",
                proximal_bounds_match.group(1),
            )
            if not proximal_meter_match or abs(
                float(proximal_meter_match.group(1)) * 1000 - PROXIMAL_SKIN_MAX_WALL_MM
            ) > 1e-9:
                failures.append("FeatureScript proximal-skin dialog maximum is not 6 mm")
        if "MIDDLE_PROXIMAL_SKIN_MAX_WALL * millimeter" not in text:
            failures.append("FeatureScript proximal-skin runtime maximum check is missing")
    return failures


MIRROR_EXPECTATIONS = {
    "orcaMiddleProximalBody": (7392.01011790294, [-8.5, -9.500000000000002, -8.5, 8.5, 9.500000000000002, 51.3797]),
    "orcaMiddleProximalSkin": (5987.7767009432955, [-8.682135134, -10.490027115, 4.1254307257, 10.5000001, 10.4901390973, 39.05572829]),
    "orcaMiddleIntermediateBody": (2873.4492817893256, [-2.2992577, -9.5, -8.5, 23.5, 9.500000000000002, 8.5]),
    "orcaMiddleDistalBody": (2311.4165542144583, [-8.0, -7.5, -8.0, 8.0, 7.5, 22.1662031]),
    "orcaMiddleDistalSkin": (4744.065291689281, [-12.7183618252, -9.9381633857, 6.558789031, 9.5735869598, 9.9381633852, 42.215590631]),
}


def check_mirror_regressions(models):
    failures = []
    for feature, (expected_volume, expected_bbox) in MIRROR_EXPECTATIONS.items():
        volume, bbox = measure(models[feature])
        volume_delta = volume - expected_volume
        bbox_delta = [bbox[i] - expected_bbox[i] for i in range(6)]
        if abs(volume_delta) > 0.001:
            failures.append(f"{feature}: mirror volume delta {volume_delta:+.12f} mm^3 exceeds +/-0.001")
        if max(abs(value) for value in bbox_delta) > 0.000001:
            failures.append(f"{feature}: mirror bbox delta {bbox_delta} exceeds +/-0.000001 mm")
    return failures


def run_review_tests(models=None):
    if models is None:
        models = build_models()
    groups = [
        ("profile parity", check_profile_parity()),
        ("loft boundary", check_loft_boundaries()),
        ("solid count", check_solid_counts(models)),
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


def write_visual_report(models, references, rows):
    specs = {
        "orcaMiddleProximalBody": ("y", 1, "Proximal body — mid Y section (XZ)"),
        "orcaMiddleProximalSkin": ("z", 1, "Proximal skin — measured middle Z section (XY)"),
        "orcaMiddleIntermediateBody": ("y", 1, "Intermediate body — mid Y section (XZ)"),
        "orcaMiddleDistalBody": ("y", 1, "Distal body — mid Y section (XZ)"),
        "orcaMiddleDistalSkin": ("z", 1, "Distal skin — measured Z section (XY)"),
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
<title>ORCA middle-finger reconstruction comparison</title>
<style>
body{{font-family:-apple-system,Segoe UI,Roboto,sans-serif;margin:24px;background:#fafafa;color:#111}}
.grid{{display:flex;flex-wrap:wrap;gap:18px}}figure{{margin:0;background:white;border:1px solid #ddd;padding:8px}}
figcaption{{max-width:520px;font-size:12px;color:#555}}table{{border-collapse:collapse;background:white}}
td,th{{border:1px solid #ddd;padding:6px 9px;font-size:13px}}.n{{text-align:right;font-variant-numeric:tabular-nums}}
.note{{max-width:1100px;line-height:1.5}}code{{background:#eef;padding:1px 4px}}
</style></head><body><h1>ORCA middle-finger reconstruction</h1>
<p class="note">Orange lines are measured STEP sections; dashed blue lines are the same sections
through the OpenCASCADE mirror of the FeatureScript operations. Volumes compare one physical part.
The distal-skin source definition contains two coincident solids, so its aggregate JSON volume is
reported separately in <code>comparison_stats.json</code>. Bounding-box acceptance uses tight
<code>BRepBndLib.AddOptimal</code> boxes. Source-fidelity deviations are independent of the pinned
intended-mirror regression deltas.</p>
<table><tr><th>feature</th><th>STEP mm³ (one solid)</th><th>model mm³</th><th>source Δ</th>
<th>mirror ΔV mm³</th><th>max tight bbox Δ mm</th><th>source solids</th></tr>{table_rows}</table>
<div class="grid">{figure_html}</div></body></html>"""
    with open(os.path.join(OUT, "compare.html"), "w", encoding="utf-8") as handle:
        handle.write(page)


def main():
    with open(MEASUREMENTS, encoding="utf-8") as handle:
        references = {record["name"]: record for record in json.load(handle)}
    models = build_models()
    failures = []
    rows = []
    for feature, (source, volume_tolerance, bbox_tolerance) in CASES.items():
        reference = references[source]
        if feature not in models:
            failures.append(f"{feature}: missing model for {source}")
            continue
        volume, bbox = measure(models[feature])
        model_solids = solid_count(models[feature])
        reference_volume = reference["volume_mm3"] / SOURCE_SOLID_COUNTS[source]
        tight_bbox = TIGHT_BBOX[source]
        volume_delta = (volume - reference_volume) / reference_volume * 100.0
        bbox_delta = [bbox[i] - tight_bbox[i] for i in range(6)]
        conservative_bbox_delta = [bbox[i] - reference["bbox_mm"][i] for i in range(6)]
        max_bbox_delta = max(abs(value) for value in bbox_delta)
        expected_volume, expected_bbox = MIRROR_EXPECTATIONS[feature]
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
            "model_solid_count": model_solids,
            "volume_delta_pct": volume_delta,
            "step_conservative_bbox_mm": reference["bbox_mm"],
            "step_tight_bbox_mm": tight_bbox,
            "model_bbox_mm": bbox,
            "bbox_delta_mm": bbox_delta,
            "conservative_bbox_delta_mm": conservative_bbox_delta,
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
        if model_solids != 1:
            failures.append(f"{feature}: mirror has {model_solids} solids, expected exactly 1")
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
    write_visual_report(models, references, rows)
    print(f"PASS {len(rows)} source-fidelity volume/bbox comparison cases")
    print(f"PASS {len(rows)} intended-mirror regression cases")
    review_failures = run_review_tests(models)
    if review_failures:
        return review_failures
    print(f"wrote {OUT}")
    return 0


if __name__ == "__main__":
    if "--review-tests" in sys.argv:
        sys.exit(run_review_tests())
    sys.exit(main())
