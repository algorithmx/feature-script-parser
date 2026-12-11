#!/usr/bin/env python3
"""Shaded offline render of the ORCA features, built from the same OpenCASCADE
models as the comparison report.

Writes one PNG per feature and a combined row layout to
``examples/orca/visual/render/``. Run with the isolated OpenCASCADE environment::

    /tmp/orca-venv/bin/python -I examples/orca/tools/render_parts.py
"""

import math
import os

import numpy as np
from PIL import Image, ImageDraw

from OCP.BRepMesh import BRepMesh_IncrementalMesh
from OCP.BRep import BRep_Tool
from OCP.BRepAlgoAPI import BRepAlgoAPI_Cut
from OCP.BRepBuilderAPI import BRepBuilderAPI_MakeFace, BRepBuilderAPI_MakePolygon
from OCP.BRepFilletAPI import BRepFilletAPI_MakeFillet
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox, BRepPrimAPI_MakeCylinder, BRepPrimAPI_MakePrism
from OCP.gp import gp_Ax2, gp_Dir, gp_Pnt, gp_Vec
from OCP.TopAbs import TopAbs_EDGE, TopAbs_FACE
from OCP.TopLoc import TopLoc_Location
from OCP.TopExp import TopExp_Explorer
from OCP.TopoDS import TopoDS

REPO = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
OUT = os.path.join(REPO, "examples/orca/visual/render")

# ---- models, mirroring the FeatureScript at default parameters --------------
def gear(N, tipDia, rootDia, boreDia, thick):
    pitch = 2 * math.pi / N
    wt, wr = 0.26 * pitch, 0.15 * pitch
    pts = []
    for i in range(N):
        c = i * pitch
        for a, r in [(c, rootDia / 2), (c + wr, rootDia / 2),
                     (c + pitch / 2 - wt / 2, tipDia / 2),
                     (c + pitch / 2 + wt / 2, tipDia / 2),
                     (c + pitch - wr, rootDia / 2)]:
            pts.append((r * math.cos(a), r * math.sin(a)))
    poly = BRepBuilderAPI_MakePolygon()
    for x, y in pts:
        poly.Add(gp_Pnt(x, y, 0))
    poly.Close()
    body = BRepPrimAPI_MakePrism(BRepBuilderAPI_MakeFace(poly.Wire()).Face(), gp_Vec(0, 0, thick)).Shape()
    tool = BRepPrimAPI_MakeCylinder(gp_Ax2(gp_Pnt(0, 0, -1), gp_Dir(0, 0, 1)), boreDia / 2, thick + 2).Shape()
    return BRepAlgoAPI_Cut(body, tool).Shape()


def spacer():
    half = 1.5
    body = BRepPrimAPI_MakeCylinder(gp_Ax2(gp_Pnt(0, 0, -half), gp_Dir(0, 0, 1)), 4, 3).Shape()
    tools = [
        BRepPrimAPI_MakeCylinder(gp_Ax2(gp_Pnt(0, 0, -half - 1), gp_Dir(0, 0, 1)), 2, 5).Shape(),
        BRepPrimAPI_MakeCylinder(gp_Ax2(gp_Pnt(0, 0, half - 0.1), gp_Dir(0, 0, 1)), 3.8, 1.1).Shape(),
        BRepPrimAPI_MakeCylinder(gp_Ax2(gp_Pnt(0, 0, -half - 1), gp_Dir(0, 0, 1)), 3.8, 1.1).Shape(),
    ]
    for t in tools:
        body = BRepAlgoAPI_Cut(body, t).Shape()
    return body


def ratchet_ring():
    pts = []
    for i in range(30):
        c = math.radians(12 * i)
        pts.append((8.953 * math.cos(c), 8.953 * math.sin(c)))
        a = c + math.radians(4.83)
        pts.append((8.162 * math.cos(a), 8.162 * math.sin(a)))
    disk = BRepPrimAPI_MakeCylinder(gp_Ax2(gp_Pnt(0, 0, -2), gp_Dir(0, 0, 1)), 10.5, 2).Shape()
    poly = BRepBuilderAPI_MakePolygon()
    for x, y in pts:
        poly.Add(gp_Pnt(x, y, -2))
    poly.Close()
    tool = BRepPrimAPI_MakePrism(BRepBuilderAPI_MakeFace(poly.Wire()).Face(), gp_Vec(0, 0, 2)).Shape()
    return BRepAlgoAPI_Cut(disk, tool).Shape()


def pulley():
    half = 3.5
    body = BRepPrimAPI_MakeCylinder(gp_Ax2(gp_Pnt(0, 0, -half), gp_Dir(0, 0, 1)), 10.25, 7).Shape()
    h, r, c = 4.75, 1.0, 3.75
    poly = BRepBuilderAPI_MakePolygon()
    corners = [(-c, -h), (c, -h)]
    for k in range(1, 9):
        a = math.radians(-90 + 90 * k / 8); corners.append((c + r * math.cos(a), -c + r * math.sin(a)))
    corners += [(h, c)]
    for k in range(1, 9):
        a = math.radians(90 * k / 8); corners.append((c + r * math.cos(a), c + r * math.sin(a)))
    corners += [(-c, h)]
    for k in range(1, 9):
        a = math.radians(90 + 90 * k / 8); corners.append((-c + r * math.cos(a), c + r * math.sin(a)))
    corners += [(-h, -c)]
    for k in range(1, 9):
        a = math.radians(180 + 90 * k / 8); corners.append((-c + r * math.cos(a), -c + r * math.sin(a)))
    for x, y in corners:
        poly.Add(gp_Pnt(x, y, -half - 1))
    poly.Close()
    tools = [BRepPrimAPI_MakePrism(BRepBuilderAPI_MakeFace(poly.Wire()).Face(), gp_Vec(0, 0, 9)).Shape()]
    for i in range(4):
        a = math.radians(90 * i); cx, cy = 8 * math.cos(a), 8 * math.sin(a)
        tools.append(BRepPrimAPI_MakeCylinder(gp_Ax2(gp_Pnt(cx, cy, -half - 1), gp_Dir(0, 0, 1)), 1.2, 9).Shape())
        tools.append(BRepPrimAPI_MakeCylinder(gp_Ax2(gp_Pnt(cx, cy, half - 3.3), gp_Dir(0, 0, 1)), 1.95, 4.3).Shape())
    for sx in (-3.75, 3.75):
        for sy in (-3.75, 3.75):
            tools.append(BRepPrimAPI_MakeCylinder(gp_Ax2(gp_Pnt(sx, sy, -half - 1), gp_Dir(0, 0, 1)), 1.0, 9).Shape())
    for t in tools:
        body = BRepAlgoAPI_Cut(body, t).Shape()
    return body


PARTS = [
    ("gear42", gear(42, 26.274, 24.710, 18.200, 6.2)),
    ("pinion23", gear(23, 14.212, 12.606, 4.000, 7.0)),
    ("spacer", spacer()),
    ("ratchet_ring", ratchet_ring()),
    ("pulley", pulley()),
]


# ---- tiny software renderer -------------------------------------------------
def triangles(shape, deflection=0.05):
    BRepMesh_IncrementalMesh(shape, deflection, False, 0.3, True)
    tris = []
    exp = TopExp_Explorer(shape, TopAbs_FACE)
    while exp.More():
        face = TopoDS.Face(exp.Current())
        loc = TopLoc_Location()
        tri = BRep_Tool.Triangulation_s(face, loc)
        if tri is not None:
            rev = face.Orientation().name == "TopAbs_REVERSED"
            for i in range(1, tri.NbTriangles() + 1):
                t = tri.Triangle(i)
                a, b, c = t.Get()
                pts = []
                for n in (a, b, c):
                    p = tri.Node(n)
                    if not loc.IsIdentity():
                        p = p.Transformed(loc.Transformation())
                    pts.append((p.X(), p.Y(), p.Z()))
                if rev:
                    pts = [pts[0], pts[2], pts[1]]
                tris.append(pts)
        exp.Next()
    return tris


def render(shapes, path, W=900, H=420, pad=24):
    # shapes: list of (tris, color)
    allp = [p for tris, _ in shapes for t in tris for p in t]
    f = np.array([-1.0, -1.15, 0.75]); f /= np.linalg.norm(f)
    up0 = np.array([0.0, 0.0, 1.0])
    r = np.cross(up0, f); r /= np.linalg.norm(r)
    u = np.cross(f, r)
    P = np.array(allp)
    sx = P @ r; sy = P @ u; sz = P @ f
    span = max(sx.max() - sx.min(), sy.max() - sy.min())
    scale = 0.72 * min((W - 2 * pad) / (sx.max() - sx.min()), (H - 2 * pad) / (sy.max() - sy.min()))
    ox = (W - (sx.max() - sx.min()) * scale) / 2
    oy = (H - (sy.max() - sy.min()) * scale) / 2
    img = np.full((H, W, 3), 247, dtype=np.uint8)
    depth = np.full((H, W), 1e9, dtype=np.float64)
    light = np.array([-0.35, -0.45, 0.82]); light /= np.linalg.norm(light)
    for tris, color in shapes:
        for i in range(len(tris)):
            t = np.array(tris[i])
            n = np.cross(t[1] - t[0], t[2] - t[0])
            ln = np.linalg.norm(n)
            if ln < 1e-12:
                continue
            n /= ln
            shade = 0.30 + 0.70 * max(0.0, float(np.dot(n, light)))
            col = tuple(min(255, int(c * shade)) for c in color)
            px = (t @ r) * scale + ox
            py = (t @ u) * scale + oy
            pz = (t @ f)
            x0, x1 = int(px.min()), int(px.max()) + 1
            y0, y1 = int(py.min()), int(py.max()) + 1
            if x1 <= 0 or y1 <= 0 or x0 >= W or y0 >= H:
                continue
            den = (px[1]-px[0])*(py[2]-py[0]) - (px[2]-px[0])*(py[1]-py[0])
            if abs(den) < 1e-9:
                continue
            for yy in range(max(0,y0), min(H,y1)):
                for xx in range(max(0,x0), min(W,x1)):
                    w0 = ((px[1]-xx)*(py[2]-yy) - (px[2]-xx)*(py[1]-yy)) / den
                    w1 = ((px[2]-xx)*(py[0]-yy) - (px[0]-xx)*(py[2]-yy)) / den
                    w2 = 1 - w0 - w1
                    if w0 < -0.001 or w1 < -0.001 or w2 < -0.001:
                        continue
                    z = w0*pz[0] + w1*pz[1] + w2*pz[2]
                    if z < depth[yy, xx]:
                        depth[yy, xx] = z
                        img[yy, xx] = col
    Image.fromarray(img).save(path)


def main():
    os.makedirs(OUT, exist_ok=True)
    colors = {"gear42": (96, 144, 200), "pinion23": (96, 180, 180), "spacer": (200, 170, 90),
              "ratchet_ring": (150, 120, 200), "pulley": (120, 180, 120)}
    tris = {}
    for name, shape in PARTS:
        tris[name] = triangles(shape)
        render([(tris[name], colors[name])], os.path.join(OUT, f"{name}.png"), W=520, H=420)
    row = []
    xoff = 0.0
    for name, shape in PARTS:
        t = [[(p[0] + xoff, p[1], p[2]) for p in tri] for tri in tris[name]]
        row.append((t, colors[name]))
        xoff += 60.0
    render(row, os.path.join(OUT, "row.png"), W=1100, H=420)
    print("wrote", OUT)


if __name__ == "__main__":
    main()
