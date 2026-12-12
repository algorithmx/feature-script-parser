#!/usr/bin/env python3
"""Compare OpenCASCADE mirrors of the index-finger FeatureScript features.

The six cases are intentionally defined before the builders.  Each case checks
its measured STEP volume and local bounding box, in addition to writing exact
numerical deviations for the work note.

Run with::

    /tmp/orca-venv/bin/python -I examples/orca/fingers/index/build_visual_comparison.py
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
from OCP.BRepAdaptor import BRepAdaptor_Curve
from OCP.BRepAlgoAPI import BRepAlgoAPI_Cut, BRepAlgoAPI_Fuse, BRepAlgoAPI_Section
from OCP.BRepBndLib import BRepBndLib
from OCP.BRepBuilderAPI import BRepBuilderAPI_MakeFace, BRepBuilderAPI_MakePolygon
from OCP.BRepGProp import BRepGProp
from OCP.BRepOffsetAPI import BRepOffsetAPI_ThruSections
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox, BRepPrimAPI_MakeCylinder, BRepPrimAPI_MakePrism
from OCP.GProp import GProp_GProps
from OCP.gp import gp_Ax2, gp_Dir, gp_Pln, gp_Pnt, gp_Vec
from OCP.TopAbs import TopAbs_EDGE, TopAbs_SOLID
from OCP.TopExp import TopExp_Explorer
from OCP.TopoDS import TopoDS

HERE = os.path.dirname(os.path.abspath(__file__))
MEASUREMENTS = os.path.join(HERE, "measurements.json")
OUT = os.path.join(HERE, "visual")
FEATURE_SCRIPT = os.path.join(HERE, "orca-index-finger.fs")

# feature name: (exact STEP definition, source-fidelity volume tolerance %,
# source-fidelity tight-bbox tolerance mm). These describe allowed simplification;
# MIRROR_EXPECTATIONS independently pins the intended mirror with tight tolerances.
CASES = {
    "orcaIndexProximalBody": ("R-I-PP v44", 22.0, 0.025),
    "orcaIndexProximalSkin": ("I-PP-Skin v3", 15.0, 0.025),
    "orcaIndexIntermediateBody": ("R-AP-NoSensor v17", 6.0, 0.025),
    "orcaTipCarrier": ("DP-Free v10", 10.0, 0.025),
    "orcaIndexDistalBody": ("R-IP v49", 12.0, 0.025),
    "orcaIndexDistalSkin": ("DP-Skin-Round v46", 5.0, 0.025),
}

SOURCE_SOLID_COUNTS = {
    "R-I-PP v44": 1,
    "I-PP-Skin v3": 1,
    "R-AP-NoSensor v17": 1,
    "DP-Free v10": 1,
    "R-IP v49": 1,
    # The XCAF definition holds two coincident copies of this one skin.
    "DP-Skin-Round v46": 2,
}

# Independent BRepBndLib.AddOptimal references.  The extractor's stored boxes
# are conservative B-spline control-net envelopes and are still reported below.
TIGHT_BBOX = {
    "R-I-PP v44": [-8.5000001, -9.5000001, -8.5000001, 8.5000001, 9.5000001, 43.7515056355],
    "I-PP-Skin v3": [-8.9357670773, -10.31165531, 4.1254308257, 10.5000001, 10.3135759248, 31.05572819],
    "R-AP-NoSensor v17": [-2.2992576685, -9.5000001, -8.5000001, 23.5000001, 9.5000001, 8.5000001],
    "DP-Free v10": [-25.0004262732, -5.1256730292, -0.0000001, 7.6425449263, 5.1256730292, 13.0000001],
    "R-IP v49": [-8.0000001, -7.5, -8.0000001, 8.0000001, 7.5, 22.1662030836],
    "DP-Skin-Round v46": [-12.7183617252, -9.9381632857, 6.558789131, 9.5735868598, 9.9381632852, 42.215590531],
}

# Intended default mirror output. These tight regression references are separate
# from the broad source-fidelity tolerances above and pin the reviewed construction.
MIRROR_EXPECTATIONS = {
    "orcaIndexProximalBody": (4683.60209719252, [-8.5, -9.5, -8.5, 8.5, 9.5, 43.7515056]),
    "orcaIndexProximalSkin": (4891.295427461672, [-8.9357671773, -10.31165541, 4.1254307257, 10.5000001, 10.3135760248, 31.05572829]),
    "orcaIndexIntermediateBody": (3144.7112966121467, [-2.2993, -9.5, -8.5, 23.5, 9.5, 8.5]),
    "orcaTipCarrier": (1637.2102960997563, [-25.0004263732, -5.1256731292, -0.0000001, 7.6425449263, 5.1256731292, 13.0000001]),
    "orcaIndexDistalBody": (2352.6775982566814, [-8.0, -7.5, -8.0, 8.0, 7.5, 22.1662031]),
    "orcaIndexDistalSkin": (4744.0652916892805, [-12.7183618252, -9.9381633857, 6.558789031, 9.5735869598, 9.9381633852, 42.215590631]),
}
MIRROR_VOLUME_TOLERANCE_MM3 = 0.001
MIRROR_BBOX_TOLERANCE_MM = 0.000001

# Shared mirror/profile contract used by the parity test and production tool.
PROXIMAL_BASE_BORE_PROFILE = {"radius": 2.9, "flat": 2.634, "y0": -9.6, "y1": 9.6}
DISTAL_SKIN_MAX_WALL_MM = 4.5
DISTAL_SKIN_TIP_Z_MM = 42.215590531
DISTAL_SKIN_PRIOR_INNER_Z_MM = 37.5330327053

# Shared FeatureScript/mirror operation orchestration contract. Every array is the
# complete tools-only list that a UNION must consume; first IDs are downstream
# targets or returned first loft bodies.
UNION_PLAN = {
    "orcaIndexProximalBody": [
        ["webId", "reinforcementId", "baseId", "backWallId", "tabId"],
        ["webId", "bossPositiveId", "bossNegativeId"],
    ],
    "orcaIndexIntermediateBody": [
        ["baseId", "endId", "bridgeId"],
        ["baseId", "bossCylinderPositiveId", "bossCylinderNegativeId",
         "bossLugPositiveId", "bossLugNegativeId"],
    ],
    "orcaTipCarrier": [["carrierId", "tabId"]],
    "orcaIndexDistalBody": [
        ["baseId", "webId", "backWallId", "sidePositiveId", "sideNegativeId", "capId"],
        ["baseId", "bossPositiveId", "bossNegativeId"],
    ],
    # The two skins have no direct helper union call: INDEX_loft owns their spans.
    "orcaIndexProximalSkin": [],
    "orcaIndexDistalSkin": [],
}
UNION_DOWNSTREAM_REQUIRED = {
    "orcaIndexProximalBody": {"initialUnion": "webId"},
    "orcaIndexProximalSkin": {},
    "orcaIndexIntermediateBody": {"initialUnion": "baseId"},
    "orcaTipCarrier": {},
    "orcaIndexDistalBody": {"initialUnion": "baseId"},
    "orcaIndexDistalSkin": {},
}
SUBTRACT_TARGET_CONTRACT = {
    "orcaIndexProximalBody": ["baseId", "webId"],
    "orcaIndexProximalSkin": ["outerId"],
    "orcaIndexIntermediateBody": ["baseId", "baseId"],
    "orcaTipCarrier": ["carrierId"],
    "orcaIndexDistalBody": ["baseId", "baseId"],
    "orcaIndexDistalSkin": ["outerId"],
}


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
    points = [(cx + flat, cy -radius * math.sin(theta)),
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


def loft(sections, axis):
    """Loft equally oriented eight-point sections along one principal axis."""
    builder = BRepOffsetAPI_ThruSections(True, True, 1e-6)
    to_xyz = {
        "x": lambda position: lambda p: (position, p[0], p[1]),
        "y": lambda position: lambda p: (p[0], position, p[1]),
        "z": lambda position: lambda p: (p[0], p[1], position),
    }[axis]
    for position, points in sections:
        builder.AddWire(polygon_wire(points, to_xyz(position)))
    builder.Build()
    if not builder.IsDone():
        raise RuntimeError("section loft failed")
    return builder.Shape()


PROXIMAL_WEB = [
    (-4.9987, 30.56), (-0.4167, 19.9638), (-0.7281, 1.9361),
    (-2.3414, 1.05), (-6.3948, 6.4367), (-7.602, 3.8026),
    (-8.5, 0.0), (0.0, -8.5), (5.5, -8.5), (6.8125, -8.1977),
    (0.7281, 1.9361), (6.3369, 27.3621), (3.4735, 28.4043),
    (2.6869, 23.8398), (0.7836, 23.6127), (-1.9398, 29.9109),
    (-4.1887, 30.9574),
]
PROXIMAL_BASE = [
    (-4.0163, 8.5), (7.0, 8.5), (7.0, -5.5), (5.5, -7.0),
    (0.0, -7.0), (-7.0, 0.0), (-6.2604, 3.1316),
]
PROXIMAL_TAB = [
    (-5.0768, 32.5374), (-6.1086, 35.1423), (-6.148, 40.7649),
    (-3.3549, 39.6033), (0.5, 41.5), (3.4019, 41.0016),
    (6.0606, 43.7515056), (8.5, 38.0), (8.5, 28.1711),
    (1.2766, 30.8002), (0.0769, 31.0113), (-1.4896, 31.3466),
]


def proximal_base_bore_tool(y0, y1):
    """Build one measured flattened stadium side-pocket prism."""
    profile = PROXIMAL_BASE_BORE_PROFILE
    return prism_xz(
        stadium(0.0, 0.0, radius=profile["radius"], flat=profile["flat"]),
        y0,
        y1,
    )


def proximal_body():
    base = prism_xz(PROXIMAL_BASE, -4.35, 4.35)
    # Keep the central post/core: the stadium is a pocket in each side plate,
    # not a through-cut over the complete +/-9.6 mm boss span.
    base = cut_all(base, [
        proximal_base_bore_tool(3.5, 4.35),
        proximal_base_bore_tool(-4.35, -3.5),
    ])
    parts = [
        prism_xz(PROXIMAL_WEB, 0.75, 2.8),
        prism_xz(PROXIMAL_WEB, -2.5, -1.5),
        base,
        box((7.0, -8.0, -5.5), (8.5, 8.0, 38.0)),
        prism_xz(PROXIMAL_TAB, -8.0, 8.0),
    ]
    body = fuse_all(parts)
    body = cut_all(body, [
        cylinder("y", (0.5, -9.6, 38.0), (0.5, 9.6, 38.0), 3.5),
    ])
    # The measured 3.8 mm bosses start at the retained core and establish Y +/-9.5.
    bosses = [
        cylinder("y", (0, 3.5, 0), (0, 9.5, 0), 1.9),
        cylinder("y", (0, -9.5, 0), (0, -3.5, 0), 1.9),
    ]
    return fuse_all([body] + bosses)


PROXIMAL_SKIN_OUTER = [
    (4.1254308257, chamfered_rect(-8.9357670773, 10.5, -10.31165531, 10.3135759248, 3.0)),
    (12.1226074091, chamfered_rect(-7.199, 10.5, -9.581, 9.581, 3.5)),
    (20.75, chamfered_rect(-8.901, 10.5, -9.905, 9.905, 4.0)),
    (31.05572819, chamfered_rect(-8.279, 10.474, -9.636, 9.636, 3.5)),
]
PROXIMAL_SKIN_INNER = [
    (3.9, chamfered_rect(-6.9357670773, 8.5, -8.31165531, 8.3135759248, 2.5)),
    (12.1226074091, chamfered_rect(-4.537, 8.5, -4.467, 4.467, 1.5)),
    (20.75, chamfered_rect(-3.611, 8.5, -6.08, 6.081, 1.5)),
    (31.3, chamfered_rect(-6.279, 8.474, -7.636, 7.636, 2.0)),
]


def proximal_skin():
    outer = loft(PROXIMAL_SKIN_OUTER, "z")
    inner = loft(PROXIMAL_SKIN_INNER, "z")
    return BRepAlgoAPI_Cut(outer, inner).Shape()


INTERMEDIATE_BASE = [
    (10.6312, -1.45), (11.2221, -1.1944), (11.6419, -1.11),
    (11.8637, -1.1092), (12.3564, -0.7151), (12.3564, 0.3151),
    (11.4378, 1.05), (7.9788, 1.05), (8.0464, 1.5389),
    (8.1419, 1.8966), (9.9347, 6.8288), (8.6591, 7.3515),
    (7.2889, 7.7586), (5.878, 8.0604), (4.4787, 8.2696),
    (3.1421, 8.4005), (1.9181, 8.4698), (0.0, 8.5),
    (-1.1605, 8.4204), (-2.2993, 8.1831), (-2.1354, 3.5),
    (-0.0745, 4.0993), (2.0068, 3.5753), (3.5382, 2.0715),
    (4.1, 0.0), (3.5382, -2.0715), (2.0068, -3.5753),
    (-0.0745, -4.0993), (-2.1354, -3.5), (-2.1354, -8.2274),
    (-1.0764, -8.4316), (0.0, -8.5), (1.4395, -8.4852),
    (2.6589, -8.4333), (4.7401, -8.2365), (5.1122, -6.8478),
    (5.328, -6.2594), (5.6452, -5.7189), (6.2695, -4.9693),
    (6.6004, -4.5205), (7.1645, -3.5594), (7.5897, -2.5292),
    (7.8675, -1.45), (10.2858, -1.45),
]
INTERMEDIATE_END = [
    (21.4041, -6.8577), (20.468, -4.2857), (20.4329, -4.1461),
    (20.4509, -3.8602), (20.582, -3.6055), (20.6837, -3.5036),
    (21.9653, -2.8961), (22.7869, -2.1174), (23.3169, -1.1171),
    (23.5, 0.0), (23.3169, 1.1171), (22.7869, 2.1174),
    (21.9653, 2.8961), (20.6837, 3.5036), (20.582, 3.6055),
    (20.4509, 3.8602), (20.4329, 4.1461), (20.468, 4.2857),
    (21.4041, 6.8577), (20.8812, 6.9443), (20.3533, 6.9911),
    (18.1732, 7.0258), (16.3477, 7.1024), (14.5251, 7.229),
    (12.7057, 7.3964), (12.7058, -7.3968), (14.5251, -7.229),
    (16.3477, -7.1024), (18.1732, -7.0258), (20.3533, -6.9911),
    (21.2306, -6.891),
]
INTERMEDIATE_BOSS = [
    (-2.1354, -6.6663), (-2.1354, -3.5), (-1.8229, -2.9878),
    (-0.0636, -3.4994), (1.7132, -3.0521), (3.0204, -1.7683),
    (3.5, 0.0), (3.0204, 1.7683), (1.7132, 3.0521),
    (-0.0636, 3.4994), (-1.8229, 2.9878), (-2.1354, 3.5),
    (-2.2449, 6.6303), (-1.4184, 6.8548), (-0.8549, 6.9476),
    (-0.2856, 6.9942), (2.1033, 6.9605), (4.2, 6.7922),
    (4.2, -6.7922), (2.1033, -6.9605), (0.0, -7.0),
    (-0.542, -6.979), (-1.0807, -6.9161), (-1.8756, -6.7441),
]


def intermediate_body():
    base = prism_xz(INTERMEDIATE_BASE, -8.0, 8.0)
    end = prism_xy(INTERMEDIATE_END, -4.35, 4.35)
    bridge = box((7.8, -4.65, -1.45), (13.0, 4.65, 1.05))
    body = fuse_all([base, end, bridge])
    # The pivot bore leaves the central bridge; only the distal bearing and two
    # measured blind recesses are cut after the bridge has been fused.
    tools = [
        cylinder("y", (0, -9.6, 0), (0, 9.6, 0), 4.1),
        prism_xy(stadium(20.0, 0.0), -4.5, 4.5),
        cylinder("z", (18.727, 5.351, -1.65), (18.727, 5.351, 1.25), 2.0),
        cylinder("z", (18.727, -5.351, -1.65), (18.727, -5.351, 1.25), 2.0),
    ]
    body = cut_all(body, tools)
    bosses = [
        cylinder("y", (0, 4.65, 0), (0, 8.2, 0), 4.1),
        cylinder("y", (0, -8.2, 0), (0, -4.65, 0), 4.1),
        prism_xz(INTERMEDIATE_BOSS, 8.2, 9.5),
        prism_xz(INTERMEDIATE_BOSS, -9.5, -8.2),
    ]
    body = fuse_all([body] + bosses)
    return cut_all(body, [
        cylinder("y", (0, 4.65, 0), (0, 9.6, 0), 3.5),
        cylinder("y", (0, -9.6, 0), (0, -4.65, 0), 3.5),
        box((-4.2, 4.5, -4.2), (-2.2992577, 9.6, 4.2)),
        box((-4.2, -9.6, -4.2), (-2.2992577, -4.5, 4.2)),
    ])


TIP_SECTIONS = [
    (-25.0004262732, chamfered_rect(0.4156, 2.4156, 5.5, 7.5, 0.2)),
    (-17.0791618659, chamfered_rect(-0.95, 2.4156, 0.703, 12.297, 0.6)),
    (-8.8364441809, chamfered_rect(-2.596, 2.982, 0.181, 12.818, 0.8)),
    (-0.5937264959, chamfered_rect(-5.1256730292, 5.1256730292, 0.0, 13.0, 1.5)),
    (0.0, chamfered_rect(-5.1256730292, 5.1256730292, 0.0, 13.0, 1.5)),
]
TIP_TAB = [
    (0.0, -3.6195), (1.2804, -2.8038), (5.1364, -4.6019),
    (5.9521, -4.9823), (7.6425449263, -1.357), (6.8269, -0.9767),
    (0.5196, 1.9644), (0.0, 2.7801),
]


def tip_carrier():
    carrier = loft(TIP_SECTIONS, "x")
    tab = prism_xy(TIP_TAB, 2.5, 10.5)
    body = fuse_all([carrier, tab])
    opening = cylinder("z", (-18.0, 1.1199, 2.2593), (-18.0, 1.1199, 10.7407), 2.0)
    return BRepAlgoAPI_Cut(body, opening).Shape()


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


def distal_body():
    base = prism_xz(DISTAL_BASE, -4.35, 4.35)
    # The measured bearing stadium is an XZ profile swept along Y. Cut it as
    # side pockets and retain the central core so the bosses stay connected.
    base = cut_all(base, [
        prism_xz(stadium(0.0, 0.0), 3.5, 4.35),
        prism_xz(stadium(0.0, 0.0), -4.35, -3.5),
    ])
    parts = [
        base,
        prism_xz(DISTAL_WEB, -0.875, 0.875),
        box((6.5, -5.0, -6.0), (8.0, 5.0, 22.1662031)),
        prism_xz(DISTAL_SIDE, 4.15, 6.5),
        prism_xz(DISTAL_SIDE, -6.5, -4.15),
        box((-1.2909, -4.15, 20.0), (8.0, 4.15, 22.1662031)),
    ]
    body = fuse_all(parts)
    body = cut_all(body, [
        cylinder("x", (-1.5, 0.0, 16.0), (8.2, 0.0, 16.0), 0.75),
        cylinder("x", (6.4, 0.0, 16.0), (8.2, 0.0, 16.0), 1.75),
    ])
    bosses = [
        cylinder("y", (0, 3.5, 0), (0, 7.5, 0), 1.9),
        cylinder("y", (0, -7.5, 0), (0, -3.5, 0), 1.9),
    ]
    return fuse_all([body] + bosses)


DISTAL_SKIN_OUTER = [
    (6.558789131, chamfered_rect(-3.964, 9.5735868598, -9.0, 9.0, 2.0)),
    (20.29472631, chamfered_rect(-4.942, 9.456, -9.9381632857, 9.9381632852, 3.0)),
    (37.5330327053, chamfered_rect(-12.7183617252, -1.289, -8.039, 8.039, 2.0)),
    (42.215590531, chamfered_rect(-8.724, -6.546, -4.744, 4.744, 1.0)),
]
DISTAL_SKIN_INNER_FIXED = [
    (6.3, chamfered_rect(-2.116, 8.0, -5.0, 5.0, 1.5)),
    (20.29472631, chamfered_rect(-2.116, 8.0, -6.5, 6.5, 1.5)),
    (37.5330327053, chamfered_rect(-5.093, -2.156, -5.733, 5.733, 1.0)),
]


def distal_skin_inner_sections(wall_thickness):
    if wall_thickness <= 0 or wall_thickness > DISTAL_SKIN_MAX_WALL_MM:
        raise ValueError(
            f"distal-skin wall thickness must be in (0, {DISTAL_SKIN_MAX_WALL_MM}] mm"
        )
    last_z = DISTAL_SKIN_TIP_Z_MM - wall_thickness
    if last_z <= DISTAL_SKIN_PRIOR_INNER_Z_MM:
        raise ValueError("distal-skin inner sections would reverse or overlap")
    return DISTAL_SKIN_INNER_FIXED + [
        (last_z, chamfered_rect(-7.9, -6.8, -3.5, 3.5, 0.5)),
    ]


def distal_skin(wall_thickness=2.0):
    outer = loft(DISTAL_SKIN_OUTER, "z")
    inner = loft(distal_skin_inner_sections(wall_thickness), "z")
    return BRepAlgoAPI_Cut(outer, inner).Shape()


def build_models():
    """Mirror the FeatureScript profiles, lofts, unions and measured cuts."""
    return {
        "orcaIndexProximalBody": proximal_body(),
        "orcaIndexProximalSkin": proximal_skin(),
        "orcaIndexIntermediateBody": intermediate_body(),
        "orcaTipCarrier": tip_carrier(),
        "orcaIndexDistalBody": distal_body(),
        "orcaIndexDistalSkin": distal_skin(),
    }


def solid_count(shape):
    explorer = TopExp_Explorer(shape, TopAbs_SOLID)
    count = 0
    while explorer.More():
        count += 1
        explorer.Next()
    return count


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
        "orcaIndexProximalBody": ("y", 1, "Proximal body — mid Y section (XZ)"),
        "orcaIndexProximalSkin": ("z", 1, "Proximal skin — measured Z section (XY)"),
        "orcaIndexIntermediateBody": ("y", 1, "Intermediate body — mid Y section (XZ)"),
        "orcaTipCarrier": ("x", 0, "Shared tip carrier — joint-near X section (YZ)"),
        "orcaIndexDistalBody": ("y", 1, "Distal body — mid Y section (XZ)"),
        "orcaIndexDistalSkin": ("z", 1, "Distal skin — measured Z section (XY)"),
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
        f"<td>{row['model_solid_count']}</td><td>{row['source_solid_count']}</td></tr>"
        for row in rows
    )
    figure_html = "".join(
        f'<figure><img src="{html.escape(filename)}" width="520"><figcaption>{html.escape(caption)}</figcaption></figure>'
        for filename, caption in figures
    )
    page = f"""<!doctype html><html lang="en"><head><meta charset="utf-8">
<title>ORCA index-finger reconstruction comparison</title>
<style>
body{{font-family:-apple-system,Segoe UI,Roboto,sans-serif;margin:24px;background:#fafafa;color:#111}}
.grid{{display:flex;flex-wrap:wrap;gap:18px}}figure{{margin:0;background:white;border:1px solid #ddd;padding:8px}}
figcaption{{max-width:520px;font-size:12px;color:#555}}table{{border-collapse:collapse;background:white}}
td,th{{border:1px solid #ddd;padding:6px 9px;font-size:13px}}.n{{text-align:right;font-variant-numeric:tabular-nums}}
.note{{max-width:1100px;line-height:1.5}}code{{background:#eef;padding:1px 4px}}
</style></head><body><h1>ORCA index-finger reconstruction</h1>
<p class="note">Orange lines are measured STEP sections; dashed blue lines are the same sections
through the OpenCASCADE mirror of the FeatureScript operations. Volumes compare one physical part.
The distal-skin source definition contains two coincident solids, so its aggregate JSON volume is
reported separately in <code>comparison_stats.json</code>. Bounding-box acceptance uses tight
<code>BRepBndLib.AddOptimal</code> boxes; conservative extractor boxes and deviations are also retained.
Source-fidelity deviations are independent of the pinned intended-mirror regression deltas.</p>
<table><tr><th>feature</th><th>STEP mm³ (one solid)</th><th>model mm³</th><th>source Δ</th>
<th>mirror ΔV mm³</th><th>max tight bbox Δ mm</th><th>model solids</th><th>source solids</th></tr>{table_rows}</table>
<div class="grid">{figure_html}</div></body></html>"""
    with open(os.path.join(OUT, "compare.html"), "w", encoding="utf-8") as handle:
        handle.write(page)


def check_profile_parity():
    """Require the FeatureScript and mirror to use the same base-bore profile."""
    failures = []
    with open(FEATURE_SCRIPT, encoding="utf-8") as handle:
        feature_script = handle.read()
    proximal_start = feature_script.index("export const orcaIndexProximalBody")
    proximal_end = feature_script.index("export const orcaIndexProximalSkin")
    proximal_segment = feature_script[proximal_start:proximal_end]
    if "baseBoreTool" in proximal_segment:
        failures.append("FeatureScript proximal body still has a through base-bore tool")
    pocket_matches = re.findall(
        r"INDEX_extrudeXZ\(context, basePocket(?:Positive|Negative)Id, offset,\s*"
        r"(-?[0-9.]+)\s*\*\s*millimeter,\s*(-?[0-9.]+)\s*\*\s*millimeter,\s*"
        r"INDEX_stadium\(\s*0\s*\*\s*millimeter\s*,\s*0\s*\*\s*millimeter\s*,\s*"
        r"([0-9.]+)\s*\*\s*millimeter\s*,\s*([0-9.]+)\s*\*\s*millimeter\)",
        proximal_segment,
        re.DOTALL,
    )
    expected_pockets = {(3.5, 4.35), (-4.35, -3.5)}
    actual_pockets = {(float(y0), float(y1)) for y0, y1, _, _ in pocket_matches}
    if actual_pockets != expected_pockets or len(pocket_matches) != 2:
        failures.append(
            f"FeatureScript proximal stadium pockets {actual_pockets} != {expected_pockets}"
        )
    for _, _, radius_text, flat_text in pocket_matches:
        radius, flat = float(radius_text), float(flat_text)
        if radius != PROXIMAL_BASE_BORE_PROFILE["radius"] or flat != PROXIMAL_BASE_BORE_PROFILE["flat"]:
            failures.append(
                f"FeatureScript stadium R{radius}/flat{flat} != mirror contract "
                f"R{PROXIMAL_BASE_BORE_PROFILE['radius']}/flat{PROXIMAL_BASE_BORE_PROFILE['flat']}"
            )

    mirror_source = inspect.getsource(proximal_body)
    if 'cylinder("y", (0, -9.6, 0), (0, 9.6, 0), 2.9)' in mirror_source:
        failures.append("proximal base-bore mirror still uses a full cylinder instead of the stadium prism")
    tool_builder = globals().get("proximal_base_bore_tool")
    if tool_builder is None or "proximal_base_bore_tool(" not in mirror_source:
        failures.append("proximal body does not call the shared proximal_base_bore_tool profile builder")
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
        for y0, y1 in ((3.5, 4.35), (-4.35, -3.5)):
            expected_volume = area * (y1 - y0)
            actual_volume = measure(tool_builder(y0, y1))[0]
            if abs(actual_volume - expected_volume) > 0.000001:
                failures.append(
                    f"mirror stadium pocket {y0}..{y1} volume {actual_volume} "
                    f"!= polygon-prism volume {expected_volume}"
                )
    return failures


def check_bearing_plane_parity():
    failures = []
    with open(FEATURE_SCRIPT, encoding="utf-8") as handle:
        feature_script = handle.read()
    distal_start = feature_script.index("export const orcaIndexDistalBody")
    distal_end = feature_script.index("export const orcaIndexDistalSkin")
    distal_segment = feature_script[distal_start:distal_end]
    if "INDEX_extrudeYZ" in distal_segment:
        failures.append("distal bearing still uses an X-slot extrudeYZ plane")
    pockets = re.findall(
        r"INDEX_extrudeXZ\(context, bearingPocket(?:Positive|Negative)Id, offset,\s*"
        r"(-?[0-9.]+)\s*\*\s*millimeter,\s*(-?[0-9.]+)\s*\*\s*millimeter,\s*"
        r"INDEX_stadium\(\s*0\s*\*\s*millimeter\s*,\s*0\s*\*\s*millimeter\s*,\s*"
        r"2\.9\s*\*\s*millimeter\s*,\s*2\.634\s*\*\s*millimeter\)",
        distal_segment,
        re.DOTALL,
    )
    actual = {(float(y0), float(y1)) for y0, y1 in pockets}
    if len(pockets) != 2 or actual != {(3.5, 4.35), (-4.35, -3.5)}:
        failures.append(f"distal bearing XZ pockets {actual} != side-pocket contract")
    mirror_source = inspect.getsource(distal_body)
    if "prism_yz(stadium" in mirror_source or "prism_xz(stadium" not in mirror_source:
        failures.append("distal bearing mirror is not using XZ stadium side pockets")
    return failures


def check_solid_counts(models):
    failures = []
    for feature in CASES:
        count = solid_count(models[feature])
        if count != 1:
            failures.append(f"{feature}: mirror has {count} solids; every delivered feature must have exactly one")
    return failures


def check_mirror_regressions(models):
    failures = []
    for feature, (expected_volume, expected_bbox) in MIRROR_EXPECTATIONS.items():
        volume, bbox = measure(models[feature])
        volume_delta = volume - expected_volume
        bbox_delta = [bbox[i] - expected_bbox[i] for i in range(6)]
        if abs(volume_delta) > MIRROR_VOLUME_TOLERANCE_MM3:
            failures.append(
                f"{feature}: mirror volume {volume:.12f} differs from intended "
                f"{expected_volume:.12f} by {volume_delta:+.12f} mm^3"
            )
        if max(abs(value) for value in bbox_delta) > MIRROR_BBOX_TOLERANCE_MM:
            failures.append(f"{feature}: mirror bbox differs from intended output: {bbox_delta}")
    return failures


def check_distal_skin_boundary():
    failures = []
    with open(FEATURE_SCRIPT, encoding="utf-8") as handle:
        feature_script = handle.read()
    bounds_match = re.search(
        r"const INDEX_DISTAL_SKIN_WALL_BOUNDS\s*=\s*\{(.*?)\}\s*as LengthBoundSpec",
        feature_script,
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
    if "definition.wallThickness > 4.5 * millimeter" not in feature_script:
        failures.append("FeatureScript distal-skin runtime maximum check is missing")

    section_builder = globals().get("distal_skin_inner_sections")
    if section_builder is None:
        failures.append("parameterized distal_skin_inner_sections builder is missing")
    else:
        sections = section_builder(DISTAL_SKIN_MAX_WALL_MM)
        positions = [section[0] for section in sections]
        if any(positions[i] >= positions[i + 1] for i in range(len(positions) - 1)):
            failures.append(f"distal-skin inner sections are not strictly increasing at 4.5 mm: {positions}")
        expected_last = DISTAL_SKIN_TIP_Z_MM - DISTAL_SKIN_MAX_WALL_MM
        if abs(positions[-1] - expected_last) > 1e-9:
            failures.append(f"distal-skin last inner Z {positions[-1]} != {expected_last}")
        if positions[-1] <= DISTAL_SKIN_PRIOR_INNER_Z_MM:
            failures.append("distal-skin cap ordering is reversed at the advertised 4.5 mm limit")

    try:
        shape = distal_skin(wall_thickness=DISTAL_SKIN_MAX_WALL_MM)
        volume, bbox = measure(shape)
        if not math.isfinite(volume) or volume <= 0 or bbox is None:
            failures.append("distal-skin 4.5 mm boundary model is empty or non-finite")
    except Exception as exc:
        failures.append(f"distal-skin 4.5 mm boundary model failed: {type(exc).__name__}: {exc}")

    try:
        distal_skin(wall_thickness=DISTAL_SKIN_MAX_WALL_MM + 0.000001)
    except ValueError:
        pass
    except Exception as exc:
        failures.append(f"distal-skin beyond-limit rejection used {type(exc).__name__}, expected ValueError")
    else:
        failures.append("distal-skin accepted 4.500001 mm beyond its advertised maximum")
    return failures


def _union_orchestration_failures(text):
    """Every UNION opBoolean must be tools-only, with no targets field."""
    failures = []
    for block in re.findall(
        r"opBoolean\(context[^\n]*\{(.*?)\n\s*\}\s*\);",
        text,
        re.DOTALL,
    ):
        if "BooleanOperationType.UNION" in block and '"targets"' in block:
            failures.append("UNION opBoolean carries targets; the first tool body would not merge")
    return failures


def check_union_orchestration():
    failures = []
    with open(FEATURE_SCRIPT, encoding="utf-8") as handle:
        feature_script = handle.read()
    failures.extend(_union_orchestration_failures(feature_script))

    helper_match = re.search(r"function INDEX_unionBodies.*?\n\}", feature_script, re.DOTALL)
    if not helper_match:
        failures.append("INDEX_unionBodies helper is missing")
    else:
        helper = helper_match.group(0)
        if "for (var i = 0; i < size(bodyIds); i += 1)" not in helper:
            failures.append("INDEX_unionBodies does not iterate all bodyIds from index 0")
        if "for (var i = 1; i < size(bodyIds); i += 1)" in helper:
            failures.append("INDEX_unionBodies still excludes bodyIds[0] from UNION tools")
        if '"targets"' in helper:
            failures.append("INDEX_unionBodies still supplies targets for a UNION")
    if "INDEX_unionBodies(context, loftId + \"spanUnion\", spanIds);" not in feature_script:
        failures.append("INDEX_loft does not union all span bodies")
    if not re.search(r"INDEX_unionBodies\(context, loftId \+ \"spanUnion\", spanIds\);\s*\n\s*return spanIds\[0\];", feature_script):
        failures.append("INDEX_loft does not return the first span body after union")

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
        failures.append("union orchestration regression does not detect targets-on-UNION")

    feature_names = list(CASES)
    starts = [feature_script.index(f"export const {name}") for name in feature_names]
    for index, name in enumerate(feature_names):
        end = starts[index + 1] if index + 1 < len(starts) else len(feature_script)
        segment = feature_script[starts[index]:end]
        actual_arrays = [
            [item.strip() for item in match.split(",")]
            for match in re.findall(
                r"INDEX_unionBodies\(context,\s*[^,]+,\s*\[([^\]]+)\]", segment, re.DOTALL
            )
        ]
        expected_arrays = UNION_PLAN[name]
        if actual_arrays != expected_arrays:
            failures.append(
                f"{name}: UNION plan {actual_arrays} != shared orchestration {expected_arrays}"
            )
        for label, first_id in UNION_DOWNSTREAM_REQUIRED[name].items():
            label_match = re.search(
                r"INDEX_unionBodies\(context,\s*id \+ \"" + re.escape(label) + r"\",\s*\[([^\]]+)\]",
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
            r"INDEX_subtractBodies\(context,\s*[^,]+,\s*([^,]+),", segment
        )
        subtraction_targets = [target.strip() for target in subtraction_targets]
        if subtraction_targets != SUBTRACT_TARGET_CONTRACT[name]:
            failures.append(
                f"{name}: subtraction targets {subtraction_targets} != "
                f"shared downstream contract {SUBTRACT_TARGET_CONTRACT[name]}"
            )

    if "const carrierId = INDEX_loft(" in feature_script:
        carrier_match = re.search(
            r"const carrierId = INDEX_loft\([^\n]+\);\s*\n\s*const tabId",
            feature_script,
            re.DOTALL,
        )
        if not carrier_match:
            failures.append("tip carrier loft return is not wired into the terminal-tab union")
        elif "INDEX_unionBodies(context, id + \"tabUnion\", [carrierId, tabId])" not in feature_script:
            failures.append("tip carrier first span body is not the first tool of tabUnion")
    for name in ("orcaIndexProximalSkin", "orcaIndexDistalSkin"):
        skin_start = feature_script.index(f"export const {name}")
        skin_index = feature_names.index(name)
        skin_end = starts[skin_index + 1] if skin_index + 1 < len(starts) else len(feature_script)
        segment = feature_script[skin_start:skin_end]
        if "const outerId = INDEX_loft(" not in segment or "const innerId = INDEX_loft(" not in segment:
            failures.append(f"{name}: loft return IDs are not retained for orchestration")
        elif "INDEX_subtractBodies(context, id + \"hollow\", outerId, [innerId])" not in segment:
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
        "orcaIndexProximalBody": "proximal_body",
        "orcaIndexProximalSkin": "proximal_skin",
        "orcaIndexIntermediateBody": "intermediate_body",
        "orcaTipCarrier": "tip_carrier",
        "orcaIndexDistalBody": "distal_body",
        "orcaIndexDistalSkin": "distal_skin",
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
        elif isinstance(call.func, ast.Attribute) and call.func.attr == "Shape":
            pass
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
        r"INDEX_unionBodies\(context,\s*[^,]+,\s*\[([^\]]+)\]", segment, re.DOTALL
    ):
        tools = [item.strip() for item in match.group(1).split(",")]
        matches.append((match.start(), ("union", len(tools))))
    for match in re.finditer(
        r"INDEX_subtractBodies\(context,\s*[^,]+,\s*[^,]+,\s*\[([^\]]+)\]",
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
        ("profile parity", check_profile_parity()),
        ("bearing plane parity", check_bearing_plane_parity()),
        ("distal-skin boundary", check_distal_skin_boundary()),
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


def main():
    with open(MEASUREMENTS, encoding="utf-8") as handle:
        references = {record["name"]: record for record in json.load(handle)}
    models = build_models()
    rows = []
    union_failures = check_union_orchestration()
    operation_failures = check_mirror_operation_orchestration()
    parity_failures = check_profile_parity()
    bearing_plane_failures = check_bearing_plane_parity()
    boundary_failures = check_distal_skin_boundary()
    solid_count_failures = check_solid_counts(models)
    failures = (
        union_failures + operation_failures + parity_failures
        + bearing_plane_failures + boundary_failures + solid_count_failures
    )
    for feature, (source, volume_tolerance, bbox_tolerance) in CASES.items():
        reference = references[source]
        if feature not in models:
            failures.append(f"{feature}: missing model for {source}")
            continue
        volume, bbox = measure(models[feature])
        model_solid_count = solid_count(models[feature])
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
            "mirror_volume_tolerance_mm3": MIRROR_VOLUME_TOLERANCE_MM3,
            "mirror_expected_bbox_mm": expected_bbox,
            "mirror_bbox_delta_mm": mirror_bbox_delta,
            "mirror_max_abs_bbox_delta_mm": mirror_max_bbox_delta,
            "mirror_bbox_tolerance_mm": MIRROR_BBOX_TOLERANCE_MM,
            "model_solid_count": model_solid_count,
            "expected_solid_count": 1,
        }
        rows.append(row)
        if not math.isfinite(volume) or volume <= 0:
            failures.append(f"{feature}: non-positive or non-finite volume {volume}")
        if model_solid_count != 1:
            failures.append(f"{feature}: mirror has {model_solid_count} solids; exactly one required")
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
            f"bbox max delta {row['max_abs_bbox_delta_mm']:.6f} mm  solids {row['model_solid_count']}"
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
    if not union_failures:
        print("PASS union orchestration")
    if not operation_failures:
        print("PASS operation parity")
    if not parity_failures:
        print("PASS profile parity")
    if not bearing_plane_failures:
        print("PASS bearing plane parity")
    if not boundary_failures:
        print("PASS distal-skin boundary")
    if not solid_count_failures:
        print("PASS solid count")
    print(f"wrote {OUT}")
    return 0


if __name__ == "__main__":
    if "--review-tests" in sys.argv:
        sys.exit(run_review_tests())
    sys.exit(main())
