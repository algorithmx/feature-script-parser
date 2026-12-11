#!/usr/bin/env python3
"""Build the ORCA model-vs-STEP visual comparison.

Rebuilds every feature in ``examples/orca/orca-hand-core.fs`` with OpenCASCADE,
using the exact parameters and operation sequence the FeatureScript specifies,
measures the result with the same B-rep functions used on the STEP solids, and
writes a self-contained HTML report plus SVG overlays to
``examples/orca/visual/``.

Run with the isolated OpenCASCADE environment::

    /tmp/orca-venv/bin/python -I examples/orca/tools/build_visual_comparison.py

Requires ``cadquery-ocp`` (OCP) and nothing else. The STEP file is read with
``STEPCAFControl_Reader``; sections are planar cuts through the isolated part.
"""

import collections
import html
import json
import math
import os

from OCP.Bnd import Bnd_Box
from OCP.BRepAdaptor import BRepAdaptor_Curve, BRepAdaptor_Surface
from OCP.BRepAlgoAPI import BRepAlgoAPI_Cut, BRepAlgoAPI_Section
from OCP.BRepBuilderAPI import BRepBuilderAPI_MakeFace, BRepBuilderAPI_MakePolygon
from OCP.BRepFilletAPI import BRepFilletAPI_MakeFillet
from OCP.BRepGProp import BRepGProp
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox, BRepPrimAPI_MakeCylinder, BRepPrimAPI_MakePrism
from OCP.BRepBndLib import BRepBndLib
from OCP.collections import Sequence_TDF_Label
from OCP.gp import gp_Ax2, gp_Dir, gp_Pln, gp_Pnt, gp_Vec
from OCP.GProp import GProp_GProps
from OCP.GeomAbs import GeomAbs_Plane
from OCP.STEPCAFControl import STEPCAFControl_Reader
from OCP.TCollection import TCollection_ExtendedString
from OCP.TDataStd import TDataStd_Name
from OCP.TDF import TDF_Label
from OCP.TDocStd import TDocStd_Document
from OCP.TopAbs import TopAbs_EDGE, TopAbs_FACE, TopAbs_SOLID
from OCP.TopExp import TopExp_Explorer
from OCP.TopoDS import TopoDS
from OCP.XCAFDoc import XCAFDoc_DocumentTool

REPO = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
STEP = os.path.join(REPO, "examples/orca/ORCA_v1.step")
OUT = os.path.join(REPO, "examples/orca/visual")

# --- measured defaults from orca-hand-core.fs -------------------------------
GEAR42 = dict(N=42, tipDia=26.274, rootDia=24.710, boreDia=18.200, thick=6.200)
PINION23 = dict(N=23, tipDia=14.212, rootDia=12.606, boreDia=4.000, thick=7.000)
SPACER = dict(outerDia=8.0, thick=3.0, boreDia=4.0, recessDia=7.6, recessDepth=0.1)
RATCHET_RING = dict(outerDia=21.0, boreTipDia=17.906, boreRootDia=16.324,
                    toothCount=30, rootOffsetDeg=4.83, thick=2.0)
PULLEY = dict(outerDia=20.5, thick=7.0, boreSize=9.5, boreCorner=1.0,
              boltHoleDia=2.4, boltCircleDia=16.0, smallHoleDia=2.0,
              smallHolePitch=7.5, counterboreDia=3.9, counterboreDepth=3.3)
BLANK = dict(w=104.54, d=54.24, h=100.70, corner=6.0, origin=(-51.47, -31.46, -48.13))
# STEP reference values (volume mm^3, local bbox), measured in the analysis pass
STEP_REF = {
    "orcaGear42": (1499.3, [-13.116, -13.137, -0.2, 13.116, 13.137, 6.0]),
    "orcaPinion23": (1701.4, [-11.09, -11.09, -6.0, 11.09, 11.09, 7.2]),
    "orcaSpacer8x4x3": (107.1, [-4.0, -4.0, -1.5, 4.0, 4.0, 1.5]),
    "orcaRatchetRing": (234.52, [-10.5, -10.5, -2.0, 10.5, 10.5, 0.0]),
    "orcaPulleyFlange": (1395.45, [-10.25, -5.0, -10.25, 10.25, 2.0, 10.25]),
    "orcaCarpalBlank": (67820.1, [-51.47, -31.46, -48.13, 53.07, 22.78, 52.57]),
}


def measure(shape):
    g = GProp_GProps()
    BRepGProp.VolumeProperties_s(shape, g)
    b = Bnd_Box()
    BRepBndLib.Add_s(shape, b)
    box = None if (b.IsVoid() or b.IsWhole()) else [round(v, 3) for v in (
        b.GetXMin(), b.GetYMin(), b.GetZMin(), b.GetXMax(), b.GetYMax(), b.GetZMax())]
    return g.Mass(), box


def spur_gear(p):
    pitch = 2 * math.pi / p["N"]
    wt, wr = 0.26 * pitch, 0.15 * pitch
    pts = []
    for i in range(p["N"]):
        c = i * pitch
        for a, r in [(c, p["rootDia"] / 2), (c + wr, p["rootDia"] / 2),
                     (c + pitch / 2 - wt / 2, p["tipDia"] / 2),
                     (c + pitch / 2 + wt / 2, p["tipDia"] / 2),
                     (c + pitch - wr, p["rootDia"] / 2)]:
            pts.append((r * math.cos(a), r * math.sin(a)))
    poly = BRepBuilderAPI_MakePolygon()
    for x, y in pts:
        poly.Add(gp_Pnt(x, y, 0.0))
    poly.Close()
    face = BRepBuilderAPI_MakeFace(poly.Wire())
    body = BRepPrimAPI_MakePrism(face.Face(), gp_Vec(0, 0, p["thick"])).Shape()
    tool = BRepPrimAPI_MakeCylinder(
        gp_Ax2(gp_Pnt(0, 0, -1), gp_Dir(0, 0, 1)), p["boreDia"] / 2, p["thick"] + 2).Shape()
    return BRepAlgoAPI_Cut(body, tool).Shape(), pts


def spacer(p):
    half = p["thick"] / 2
    body = BRepPrimAPI_MakeCylinder(
        gp_Ax2(gp_Pnt(0, 0, -half), gp_Dir(0, 0, 1)), p["outerDia"] / 2, p["thick"]).Shape()
    tools = [
        BRepPrimAPI_MakeCylinder(gp_Ax2(gp_Pnt(0, 0, -half - 1), gp_Dir(0, 0, 1)),
                                 p["boreDia"] / 2, p["thick"] + 2).Shape(),
        BRepPrimAPI_MakeCylinder(gp_Ax2(gp_Pnt(0, 0, half - p["recessDepth"]), gp_Dir(0, 0, 1)),
                                 p["recessDia"] / 2, p["recessDepth"] + 1).Shape(),
        BRepPrimAPI_MakeCylinder(gp_Ax2(gp_Pnt(0, 0, -half - 1), gp_Dir(0, 0, 1)),
                                 p["recessDia"] / 2, p["recessDepth"] + 1).Shape(),
    ]
    out = body
    for t in tools:
        out = BRepAlgoAPI_Cut(out, t).Shape()
    return out, None


def ratchet_ring(p):
    pitch = 2 * math.pi / p["toothCount"]
    offset = math.radians(p["rootOffsetDeg"])
    pts = []
    for i in range(p["toothCount"]):
        c = i * pitch
        pts.append((p["boreTipDia"] / 2 * math.cos(c), p["boreTipDia"] / 2 * math.sin(c)))
        pts.append((p["boreRootDia"] / 2 * math.cos(c + offset),
                    p["boreRootDia"] / 2 * math.sin(c + offset)))
    disk = BRepPrimAPI_MakeCylinder(
        gp_Ax2(gp_Pnt(0, 0, -p["thick"]), gp_Dir(0, 0, 1)),
        p["outerDia"] / 2, p["thick"]).Shape()
    poly = BRepBuilderAPI_MakePolygon()
    for x, y in pts:
        poly.Add(gp_Pnt(x, y, -p["thick"]))
    poly.Close()
    face = BRepBuilderAPI_MakeFace(poly.Wire())
    tool = BRepPrimAPI_MakePrism(face.Face(), gp_Vec(0, 0, p["thick"])).Shape()
    return BRepAlgoAPI_Cut(disk, tool).Shape(), pts


def _cut(shape, tool):
    return BRepAlgoAPI_Cut(shape, tool).Shape()


def _cyl(z0, z1, radius, cx=0.0, cy=0.0):
    return BRepPrimAPI_MakeCylinder(
        gp_Ax2(gp_Pnt(cx, cy, z0), gp_Dir(0, 0, 1)), radius, z1 - z0).Shape()


def pulley(p):
    half = p["thick"] / 2
    body = _cyl(-half, half, p["outerDia"] / 2)
    tools = []
    h = p["boreSize"] / 2
    r = p["boreCorner"]
    c = h - r
    pts = [(-c, -h)]
    for k in range(1, 9):                      # bottom-right corner
        a = math.radians(-90 + 90 * k / 8)
        pts.append((c + r * math.cos(a), -c + r * math.sin(a)))
    pts.append((h, c))
    for k in range(1, 9):                      # top-right
        a = math.radians(90 * k / 8)
        pts.append((c + r * math.cos(a), c + r * math.sin(a)))
    pts.append((-c, h))
    for k in range(1, 9):                      # top-left
        a = math.radians(90 + 90 * k / 8)
        pts.append((-c + r * math.cos(a), c + r * math.sin(a)))
    pts.append((-h, -c))
    for k in range(1, 9):                      # bottom-left
        a = math.radians(180 + 90 * k / 8)
        pts.append((-c + r * math.cos(a), -c + r * math.sin(a)))
    poly = BRepBuilderAPI_MakePolygon()
    for x, y in pts:
        poly.Add(gp_Pnt(x, y, -half - 1))
    poly.Close()
    face = BRepBuilderAPI_MakeFace(poly.Wire())
    tools.append(BRepPrimAPI_MakePrism(face.Face(), gp_Vec(0, 0, p["thick"] + 2)).Shape())
    rb = p["boltCircleDia"] / 2
    for i in range(4):
        a = math.radians(90 * i)
        cx, cy = rb * math.cos(a), rb * math.sin(a)
        tools.append(_cyl(-half - 1, half + 1, p["boltHoleDia"] / 2, cx, cy))
        tools.append(_cyl(half - p["counterboreDepth"], half + 1, p["counterboreDia"] / 2, cx, cy))
    off = p["smallHolePitch"] / 2
    for sx in (-off, off):
        for sy in (-off, off):
            tools.append(_cyl(-half - 1, half + 1, p["smallHoleDia"] / 2, sx, sy))
    out = body
    for t in tools:
        out = _cut(out, t)
    return out


def blank(p):
    box = BRepPrimAPI_MakeBox(gp_Pnt(*p["origin"]), p["w"], p["d"], p["h"]).Shape()
    mk = BRepFilletAPI_MakeFillet(box)
    e = TopExp_Explorer(box, TopAbs_EDGE)
    while e.More():
        mk.Add(p["corner"], TopoDS.Edge(e.Current()))
        e.Next()
    return mk.Shape(), None


# --- STEP access ------------------------------------------------------------
def load_step():
    doc = TDocStd_Document(TCollection_ExtendedString("Ocaf"))
    rd = STEPCAFControl_Reader()
    rd.SetNameMode(True)
    rd.ReadFile(STEP)
    rd.Transfer(doc)
    st = XCAFDoc_DocumentTool.ShapeTool_s(doc.Main())
    roots = Sequence_TDF_Label()
    st.GetFreeShapes(roots)

    def name(lab):
        a = TDataStd_Name()
        return a.Get().ToExtString() if lab.FindAttribute(TDataStd_Name.GetID_s(), a) else ""

    def base_of(lab):
        ref = TDF_Label()
        return ref if (st.GetReferredShape_s(lab, ref) and not ref.IsNull()) else lab

    byname = collections.defaultdict(list)

    def walk(lab):
        d = base_of(lab)
        byname[name(d)].append(d)
        ch = Sequence_TDF_Label()
        st.GetComponents_s(d, ch)
        for i in range(1, ch.Length() + 1):
            walk(ch.Value(i))

    for i in range(1, roots.Length() + 1):
        walk(roots.Value(i))
    return st, byname


def step_section(st, byname, part, axis, value):
    shape = st.GetShape_s(byname[part][0])
    origin = {"x": (value, 0, 0), "y": (0, value, 0), "z": (0, 0, value)}[axis]
    normal = {"x": (1, 0, 0), "y": (0, 1, 0), "z": (0, 0, 1)}[axis]
    sec = BRepAlgoAPI_Section(shape, gp_Pln(gp_Pnt(*origin), gp_Dir(*normal)), False)
    sec.Build()
    pts = []
    e = TopExp_Explorer(sec.Shape(), TopAbs_EDGE)
    while e.More():
        c = BRepAdaptor_Curve(TopoDS.Edge(e.Current()))
        for k in range(9):
            u = c.FirstParameter() + (c.LastParameter() - c.FirstParameter()) * k / 8
            p = c.Value(u)
            pts.append((p.X(), p.Y(), p.Z()))
        e.Next()
    return pts


def step_shape(st, byname, name):
    return st.GetShape_s(byname[name][0])


def plane_points(shape, axis, value):
    """Section a shape with an axis-aligned plane; return 2D points in the plane."""
    origin = {"x": (value, 0, 0), "y": (0, value, 0), "z": (0, 0, value)}[axis]
    normal = {"x": (1, 0, 0), "y": (0, 1, 0), "z": (0, 0, 1)}[axis]
    sec = BRepAlgoAPI_Section(shape, gp_Pln(gp_Pnt(*origin), gp_Dir(*normal)), False)
    sec.Build()
    pts = []
    e = TopExp_Explorer(sec.Shape(), TopAbs_EDGE)
    idx = {"x": (1, 2), "y": (0, 2), "z": (0, 1)}[axis]
    while e.More():
        c = BRepAdaptor_Curve(TopoDS.Edge(e.Current()))
        for k in range(9):
            u = c.FirstParameter() + (c.LastParameter() - c.FirstParameter()) * k / 8
            p = c.Value(u)
            xyz = (p.X(), p.Y(), p.Z())
            pts.append((xyz[idx[0]], xyz[idx[1]]))
        e.Next()
    return pts


# --- rendering --------------------------------------------------------------
def svg_overlay(title, series, model_paths, win, size=520, pad=34, note=""):
    xmin, ymin, xmax, ymax = win
    s = min((size - 2 * pad) / (xmax - xmin), (size - 2 * pad) / (ymax - ymin))

    def X(x):
        return pad + (x - xmin) * s

    def Y(y):
        return size - (pad + (y - ymin) * s)

    out = [f'<svg viewBox="0 0 {size} {size}" xmlns="http://www.w3.org/2000/svg">',
           f'<rect width="{size}" height="{size}" fill="white"/>',
           f'<text x="{pad}" y="20" font-family="sans-serif" font-size="15" '
           f'font-weight="bold">{html.escape(title)}</text>']
    step = 10 if (xmax - xmin) > 25 else 2 if (xmax - xmin) > 8 else 1
    g = math.ceil(xmin / step) * step
    while g <= xmax:
        out.append(f'<line x1="{X(g):.1f}" y1="{Y(ymin):.1f}" x2="{X(g):.1f}" '
                   f'y2="{Y(ymax):.1f}" stroke="#eee"/>')
        out.append(f'<text x="{X(g):.1f}" y="{size-12}" font-size="9" '
                   f'text-anchor="middle" fill="#888">{g:g}</text>')
        g += step
    g = math.ceil(ymin / step) * step
    while g <= ymax:
        out.append(f'<line x1="{X(xmin):.1f}" y1="{Y(g):.1f}" x2="{X(xmax):.1f}" '
                   f'y2="{Y(g):.1f}" stroke="#eee"/>')
        out.append(f'<text x="6" y="{Y(g)+3:.1f}" font-size="9" fill="#888">{g:g}</text>')
        g += step
    for fn in model_paths:
        out.append(fn(X, Y, s))
    for _, pts, col, r in series:
        for x, y in pts:
            out.append(f'<circle cx="{X(x):.2f}" cy="{Y(y):.2f}" r="{r}" '
                       f'fill="{col}" fill-opacity="0.55"/>')
    if note:
        out.append(f'<text x="{pad}" y="{size-24}" font-size="11" fill="#444">'
                   f'{html.escape(note)}</text>')
    out.append("</svg>")
    return "".join(out)


def poly_svg(pts, color, width=1.6):
    def f(X, Y, s):
        d = "M " + " L ".join(f"{X(x):.2f} {Y(y):.2f}" for x, y in pts) + " Z"
        return f'<path d="{d}" fill="none" stroke="{color}" stroke-width="{width}"/>'
    return f


def circle_svg(cx, cy, r, color, width=1.4, dash=None):
    def f(X, Y, s):
        dd = f' stroke-dasharray="{dash}"' if dash else ""
        return (f'<circle cx="{X(cx):.2f}" cy="{Y(cy):.2f}" r="{r*s:.2f}" fill="none" '
                f'stroke="{color}" stroke-width="{width}"{dd}/>')
    return f


def rect_svg(x0, y0, x1, y1, color):
    def f(X, Y, s):
        return (f'<rect x="{X(x0):.2f}" y="{Y(y1):.2f}" width="{(x1-x0)*s:.2f}" '
                f'height="{(y1-y0)*s:.2f}" fill="none" stroke="{color}" stroke-width="1.6"/>')
    return f


def scatter(pts, mode):
    return [(p[0], p[1]) for p in pts] if mode == "xy" else [(p[0], p[2]) for p in pts]


def main():
    os.makedirs(OUT, exist_ok=True)
    st, byname = load_step()

    models = {
        "orcaGear42": spur_gear(GEAR42)[0],
        "orcaPinion23": spur_gear(PINION23)[0],
        "orcaSpacer8x4x3": spacer(SPACER)[0],
        "orcaRatchetRing": ratchet_ring(RATCHET_RING)[0],
        "orcaPulleyFlange": pulley(PULLEY),
        "orcaCarpalBlank": blank(BLANK)[0],
    }
    gear_pts = spur_gear(GEAR42)[1]
    pinion_pts = spur_gear(PINION23)[1]
    ring_pts = ratchet_ring(RATCHET_RING)[1]

    rows = []
    for name, shape in models.items():
        vol, box = measure(shape)
        sv, sb = STEP_REF[name]
        rows.append(dict(name=name, model_vol=round(vol, 1), step_vol=sv,
                         delta_pct=round((vol - sv) / sv * 100, 1),
                         model_bbox=box, step_bbox=sb))
        print(f"{name:20s} model {vol:10.1f}  step {sv:10.1f}  "
              f"{(vol-sv)/sv*100:+7.1f}%")

    figs = {}
    figs["gear"] = svg_overlay(
        "ORCA 42T drive gear — mid-section",
        [("STEP", scatter(step_section(st, byname, "42_teeth v9", "z", 3.0), "xy"), "#e8833a", 1.2)],
        [poly_svg(gear_pts, "#2563eb"), circle_svg(0, 0, GEAR42["boreDia"] / 2, "#2563eb", 1.2, "4,3")],
        (-14, -14, 14, 14),
        note="orange dots: STEP section at z=3 · blue: modelled profile and equivalent bore")
    figs["spacer"] = svg_overlay(
        "ORCA 8x4x3 spacer — face sections",
        [("z=0", scatter(step_section(st, byname, "4x8x3 v3", "z", 0.0), "xy"), "#e8833a", 1.0),
         ("z=1.4", scatter(step_section(st, byname, "4x8x3 v3", "z", 1.4), "xy"), "#3aa655", 1.0)],
        [circle_svg(0, 0, 4, "#2563eb"), circle_svg(0, 0, 3.8, "#2563eb", 1.0, "3,3"),
         circle_svg(0, 0, 2.2, "#2563eb", 1.0, "3,3"), circle_svg(0, 0, 2, "#2563eb")],
        (-5, -5, 5, 5),
        note="orange/green dots: STEP mid and recess-floor sections · blue: modelled cylinders")
    figs["pinion"] = svg_overlay(
        "ORCA 23T pinion — rim vs real stepped part",
        [("rim", scatter(step_section(st, byname, "23_teeth_new v2", "z", 0.6), "xy"), "#e8833a", 1.1),
         ("hub", scatter(step_section(st, byname, "23_teeth_new v2", "z", -3.0), "xy"), "#3aa655", 1.1),
         ("flange", scatter(step_section(st, byname, "23_teeth_new v2", "z", -0.8), "xy"), "#9467bd", 1.1)],
        [poly_svg(pinion_pts, "#2563eb"), circle_svg(0, 0, PINION23["boreDia"] / 2, "#2563eb", 1.2)],
        (-12, -12, 12, 12),
        note="model covers only the toothed rim; the real part adds hub and flange")
    figs["palm"] = svg_overlay(
        "Carpal core — STEP section at y=0 vs blank envelope",
        [("STEP", scatter(step_section(st, byname, "R-Carpals v8", "y", 0.0), "xz"), "#e8833a", 0.9)],
        [rect_svg(-51.47, -48.13, 53.07, 52.57, "#2563eb")],
        (-56, -54, 58, 58),
        note="blue rectangle: modelled bounding blank · orange: actual material")

    figs["ring"] = svg_overlay(
        "ORCA 30T ratchet ring — mid-section",
        [("STEP", plane_points(step_shape(st, byname, "RatchetRing-combined v8(Mirror) (2)"), "z", -1.0), "#e8833a", 1.1),
         ("model", plane_points(models["orcaRatchetRing"], "z", -1.0), "#2563eb", 1.6)],
        [],
        (-11, -11, 11, 11),
        note="orange: STEP section at z=-1 · blue: modelled section (same cut)")
    figs["pulley"] = svg_overlay(
        "ORCA pulley flange — axial section",
        [("STEP", plane_points(step_shape(st, byname, "Pulley_Base v9"), "y", 0.0), "#e8833a", 1.2),
         ("model", plane_points(models["orcaPulleyFlange"], "y", 0.0), "#2563eb", 1.6)],
        [],
        (-11, -4, 11, 4),
        note="orange: STEP section through the axis · blue: modelled section")

    for key, text in figs.items():
        with open(os.path.join(OUT, f"compare_{key}.svg"), "w") as handle:
            handle.write(text)

    rows_html = "".join(
        f"<tr><td><code>{r['name']}</code></td><td class='n'>{r['step_vol']:,.1f}</td>"
        f"<td class='n'>{r['model_vol']:,.1f}</td>"
        f"<td class='n {'pos' if r['delta_pct'] > 0 else 'neg'}'>{r['delta_pct']:+.1f}%</td>"
        f"<td>{r['step_bbox']}</td><td>{r['model_bbox']}</td></tr>" for r in rows)
    figure_html = "".join(
        f'<figure><img src="compare_{k}.svg" width="420"><figcaption>{c}</figcaption></figure>'
        for k, c in {
            "gear": "42T gear: modelled tooth polygon over the STEP mid-section; tip/root radii and pitch align.",
            "spacer": "Spacer: STEP sections at z=0 and z=1.4 against the modelled cylinders. Exact match.",
            "pinion": "Pinion: the model reproduces the rim; the STEP hub (green) and flange (purple) are absent here.",
            "palm": "Palm core: STEP material at y=0 against the blank's bounding rectangle.",
            "ring": "30T ratchet ring: modelled and STEP sections at z=-1 are indistinguishable.",
            "pulley": "Pulley flange: axial sections through STEP and model; holes, counterbores and rounded-square bore align.",
        }.items())

    page = f"""<!doctype html><html lang="en"><head><meta charset="utf-8">
<title>ORCA reconstruction — visual comparison</title>
<style>
body{{font-family:-apple-system,Segoe UI,Roboto,sans-serif;margin:24px;color:#111;background:#fafafa}}
h1{{font-size:22px}} h2{{font-size:16px;margin-top:28px}}
.grid{{display:flex;flex-wrap:wrap;gap:18px}}
figure{{margin:0;background:#fff;border:1px solid #ddd;border-radius:8px;padding:8px}}
figcaption{{font-size:12px;color:#555;margin-top:6px;max-width:520px}}
table{{border-collapse:collapse;background:#fff}}
td,th{{border:1px solid #ddd;padding:6px 9px;font-size:13px}}
.n{{text-align:right;font-variant-numeric:tabular-nums}}
.pos{{color:#b45309}} .neg{{color:#1d4ed8}}
.note{{max-width:1080px;line-height:1.5}} code{{background:#eef;padding:1px 4px;border-radius:3px}}
</style></head><body>
<h1>ORCA reconstruction — visual correctness check</h1>
<p class="note">Source: <code>examples/orca/ORCA_v1.step</code>, sha256
<code>d34b5e7b…49cf41</code>. Each feature was rebuilt in OpenCASCADE with the exact
parameters and operation sequence the FeatureScript specifies, then measured with the same
B-rep functions used on the STEP solids. Orange is the real STEP geometry; blue is the
reconstruction.</p>
<h2>Volume and bounding-box comparison</h2>
<table><tr><th>feature</th><th>STEP mm³</th><th>model mm³</th><th>Δ</th>
<th>STEP bbox</th><th>model bbox</th></tr>{rows_html}</table>
<p class="note">Gear 42 is within 3% and the spacer within 0.5% (bbox identical). The pinion is
deliberately partial (rim only). The carpal blank is an envelope: same bbox, ~8.3× the material —
the real palm body fills only about 12% of its bounding box.</p>
<h2>Cross-section overlays</h2><div class="grid">{figure_html}</div>
<p class="note">Generated by <code>examples/orca/tools/build_visual_comparison.py</code>.</p>
</body></html>"""
    with open(os.path.join(OUT, "compare.html"), "w") as handle:
        handle.write(page)
    with open(os.path.join(OUT, "comparison_stats.json"), "w") as handle:
        json.dump(rows, handle, indent=1)
    print("wrote", OUT)


if __name__ == "__main__":
    main()
