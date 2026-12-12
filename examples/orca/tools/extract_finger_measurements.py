#!/usr/bin/env python3
"""Extract exact-name ORCA STEP definition measurements with OpenCASCADE XCAF.

Run with the isolated OpenCASCADE environment, from any working directory::

    /tmp/orca-venv/bin/python -I examples/orca/tools/extract_finger_measurements.py \
        --output examples/orca/measurements/index/measurements.json \
        --name 'R-I-PP v44' --name 'I-PP-Skin v3'

``--name`` is required and repeatable; order is preserved in the JSON list.
``--output`` is required and parent directories are created. ``--step`` can
select another STEP file and defaults to ``examples/orca/ORCA_v1.step``. Each
record contains volume, a tight local bounding box built with
``BRepBndLib.AddOptimal_s``, analytic surface details, ordered planar wires, and
three interior sections per principal axis. Every section edge is sampled at
nine evenly spaced parameters, including both endpoints.
"""

import argparse
from collections import Counter
import json
import os
import sys
import tempfile

from OCP.Bnd import Bnd_Box
from OCP.BRep import BRep_Tool
from OCP.BRepAdaptor import BRepAdaptor_Curve, BRepAdaptor_Surface
from OCP.BRepAlgoAPI import BRepAlgoAPI_Section
from OCP.BRepBndLib import BRepBndLib
from OCP.BRepGProp import BRepGProp
from OCP.BRepTools import BRepTools_WireExplorer
from OCP.collections import Sequence_TDF_Label
from OCP.GProp import GProp_GProps
from OCP.gp import gp_Dir, gp_Pln, gp_Pnt
from OCP.GeomAbs import (
    GeomAbs_BSplineSurface,
    GeomAbs_BezierSurface,
    GeomAbs_Cone,
    GeomAbs_Cylinder,
    GeomAbs_OffsetSurface,
    GeomAbs_OtherSurface,
    GeomAbs_Plane,
    GeomAbs_Sphere,
    GeomAbs_SurfaceOfExtrusion,
    GeomAbs_SurfaceOfRevolution,
    GeomAbs_Torus,
)
from OCP.IFSelect import IFSelect_RetDone
from OCP.STEPCAFControl import STEPCAFControl_Reader
from OCP.TCollection import TCollection_ExtendedString
from OCP.TDataStd import TDataStd_Name
from OCP.TDF import TDF_Label
from OCP.TDocStd import TDocStd_Document
from OCP.TopAbs import TopAbs_EDGE, TopAbs_FACE, TopAbs_REVERSED, TopAbs_WIRE
from OCP.TopExp import TopExp_Explorer
from OCP.TopoDS import TopoDS
from OCP.XCAFDoc import XCAFDoc_DocumentTool

REPO = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
DEFAULT_STEP = os.path.join(REPO, "examples", "orca", "ORCA_v1.step")
SURFACE_NAMES = {
    GeomAbs_Plane: "plane",
    GeomAbs_Cylinder: "cylinder",
    GeomAbs_Cone: "cone",
    GeomAbs_Torus: "torus",
    GeomAbs_Sphere: "sphere",
    GeomAbs_BezierSurface: "bezier_surface",
    GeomAbs_BSplineSurface: "bspline_surface",
    GeomAbs_SurfaceOfRevolution: "surface_of_revolution",
    GeomAbs_SurfaceOfExtrusion: "surface_of_extrusion",
    GeomAbs_OffsetSurface: "offset_surface",
    GeomAbs_OtherSurface: "other_surface",
}


class MeasurementError(RuntimeError):
    pass


def point_xyz(point):
    return [point.X(), point.Y(), point.Z()]


def direction_xyz(direction):
    return [direction.X(), direction.Y(), direction.Z()]


def bounding_box(shape):
    box = Bnd_Box()
    # Exact underlying geometry; conservative triangulation boxes can inflate
    # curved thumb parts enough to place quarter cuts outside the solid.
    BRepBndLib.AddOptimal_s(shape, box, True, False)
    if box.IsVoid() or box.IsWhole():
        return None
    return [
        box.GetXMin(), box.GetYMin(), box.GetZMin(),
        box.GetXMax(), box.GetYMax(), box.GetZMax(),
    ]


def face_area(face):
    properties = GProp_GProps()
    BRepGProp.SurfaceProperties_s(face, properties)
    return properties.Mass()


def curve_name(curve):
    return str(curve.GetType()).rsplit(".", 1)[-1]


def sample_edge(edge, ordered=False):
    curve = BRepAdaptor_Curve(edge)
    first, last = curve.FirstParameter(), curve.LastParameter()
    if ordered and edge.Orientation() == TopAbs_REVERSED:
        first, last = last, first
    samples = []
    for index in range(9):
        parameter = first + (last - first) * index / 8
        samples.append(point_xyz(curve.Value(parameter)))
    return {"curve": curve_name(curve), "samples": samples}


def label_name(label):
    attribute = TDataStd_Name()
    if label.FindAttribute(TDataStd_Name.GetID_s(), attribute):
        return attribute.Get().ToExtString()
    return ""


def load_definitions(path):
    document = TDocStd_Document(TCollection_ExtendedString("Ocaf"))
    reader = STEPCAFControl_Reader()
    reader.SetNameMode(True)
    if reader.ReadFile(path) != IFSelect_RetDone:
        raise MeasurementError(f"could not read STEP file: {path}")
    if not reader.Transfer(document):
        raise MeasurementError(f"could not transfer STEP file into XCAF: {path}")

    shape_tool = XCAFDoc_DocumentTool.ShapeTool_s(document.Main())
    roots = Sequence_TDF_Label()
    shape_tool.GetFreeShapes(roots)
    definitions = {}

    def base_of(label):
        referred = TDF_Label()
        if shape_tool.GetReferredShape_s(label, referred) and not referred.IsNull():
            return referred
        return label

    def walk(label):
        definition = base_of(label)
        name = label_name(definition)
        if name and name not in definitions:
            definitions[name] = definition
        children = Sequence_TDF_Label()
        shape_tool.GetComponents_s(definition, children)
        for index in range(1, children.Length() + 1):
            walk(children.Value(index))

    for index in range(1, roots.Length() + 1):
        walk(roots.Value(index))
    # TDF labels do not keep their owning document alive in the Python bindings.
    return document, shape_tool, definitions


def surface_details(face, face_index, adaptor):
    details = {
        "face_index": face_index,
        "area_mm2": face_area(face),
        "bbox_mm": bounding_box(face),
    }
    kind = adaptor.GetType()
    if kind == GeomAbs_Plane:
        plane = adaptor.Plane()
        normal = plane.Axis().Direction()
        location = plane.Location()
        details.update({
            "normal": direction_xyz(normal),
            "point_mm": point_xyz(location),
            "offset_mm": normal.X() * location.X() + normal.Y() * location.Y() + normal.Z() * location.Z(),
        })
    elif kind == GeomAbs_Cylinder:
        cylinder = adaptor.Cylinder()
        details.update({
            "radius_mm": cylinder.Radius(),
            "axis_direction": direction_xyz(cylinder.Axis().Direction()),
            "axis_location_mm": point_xyz(cylinder.Axis().Location()),
        })
    elif kind == GeomAbs_Cone:
        cone = adaptor.Cone()
        details.update({
            "reference_radius_mm": cone.RefRadius(),
            "semi_angle_rad": cone.SemiAngle(),
            "axis_direction": direction_xyz(cone.Axis().Direction()),
            "axis_location_mm": point_xyz(cone.Axis().Location()),
            "apex_mm": point_xyz(cone.Apex()),
        })
    elif kind == GeomAbs_Torus:
        torus = adaptor.Torus()
        details.update({
            "major_radius_mm": torus.MajorRadius(),
            "minor_radius_mm": torus.MinorRadius(),
            "axis_direction": direction_xyz(torus.Axis().Direction()),
            "axis_location_mm": point_xyz(torus.Axis().Location()),
        })
    return details


def ordered_planar_wires(face, face_index, plane_details):
    wires = []
    wire_explorer = TopExp_Explorer(face, TopAbs_WIRE)
    wire_index = 0
    while wire_explorer.More():
        wire = TopoDS.Wire(wire_explorer.Current())
        edges = []
        explorer = BRepTools_WireExplorer(wire, face)
        while explorer.More():
            edge = TopoDS.Edge(explorer.Current())
            edge_record = sample_edge(edge, ordered=True)
            edge_record["orientation"] = "reversed" if edge.Orientation() == TopAbs_REVERSED else "forward"
            vertex = explorer.CurrentVertex()
            edge_record["connection_vertex_mm"] = None if vertex.IsNull() else point_xyz(BRep_Tool.Pnt_s(vertex))
            edges.append(edge_record)
            explorer.Next()
        wires.append({
            "plane_face_index": face_index,
            "wire_index": wire_index,
            "normal": plane_details["normal"],
            "offset_mm": plane_details["offset_mm"],
            "edges": edges,
        })
        wire_index += 1
        wire_explorer.Next()
    return wires


def section_edges(shape, axis, position):
    origins = {
        "x": (position, 0.0, 0.0),
        "y": (0.0, position, 0.0),
        "z": (0.0, 0.0, position),
    }
    normals = {"x": (1.0, 0.0, 0.0), "y": (0.0, 1.0, 0.0), "z": (0.0, 0.0, 1.0)}
    section = BRepAlgoAPI_Section(
        shape,
        gp_Pln(gp_Pnt(*origins[axis]), gp_Dir(*normals[axis])),
        False,
    )
    section.Build()
    if not section.IsDone():
        raise MeasurementError(f"section {axis}={position} failed")
    edges = []
    explorer = TopExp_Explorer(section.Shape(), TopAbs_EDGE)
    while explorer.More():
        edges.append(sample_edge(TopoDS.Edge(explorer.Current())))
        explorer.Next()
    return {"axis": axis, "position": position, "edges": edges}


def measure_shape(shape, name):
    if shape.IsNull():
        raise MeasurementError(f"{name!r}: XCAF definition has no shape")
    properties = GProp_GProps()
    BRepGProp.VolumeProperties_s(shape, properties)
    bbox = bounding_box(shape)
    if bbox is None:
        raise MeasurementError(f"{name!r}: bounding box is void or infinite")

    counts = Counter()
    planes, cylinders, cones, toroids, wires = [], [], [], [], []
    explorer = TopExp_Explorer(shape, TopAbs_FACE)
    face_index = 0
    while explorer.More():
        face = TopoDS.Face(explorer.Current())
        adaptor = BRepAdaptor_Surface(face)
        kind = adaptor.GetType()
        counts[SURFACE_NAMES.get(kind, str(kind).rsplit(".", 1)[-1])] += 1
        details = surface_details(face, face_index, adaptor)
        if kind == GeomAbs_Plane:
            planes.append(details)
            wires.extend(ordered_planar_wires(face, face_index, details))
        elif kind == GeomAbs_Cylinder:
            cylinders.append(details)
        elif kind == GeomAbs_Cone:
            cones.append(details)
        elif kind == GeomAbs_Torus:
            toroids.append(details)
        face_index += 1
        explorer.Next()

    sections = {}
    for axis_index, axis in enumerate(("x", "y", "z")):
        lower, upper = bbox[axis_index], bbox[axis_index + 3]
        positions = [lower + (upper - lower) * fraction / 4 for fraction in (1, 2, 3)]
        sections[axis] = [section_edges(shape, axis, position) for position in positions]

    return {
        "name": name,
        "volume_mm3": properties.Mass(),
        "bbox_mm": bbox,
        "surface_counts": dict(sorted(counts.items())),
        "planes": planes,
        "cylinders": cylinders,
        "cones": cones,
        "toroids": toroids,
        "sections": sections,
        "ordered_planar_wires": wires,
    }


def write_json(path, records):
    destination = os.path.abspath(path)
    parent = os.path.dirname(destination)
    os.makedirs(parent, exist_ok=True)
    descriptor, temporary = tempfile.mkstemp(prefix=".measurements-", suffix=".json", dir=parent, text=True)
    try:
        with os.fdopen(descriptor, "w", encoding="utf-8") as handle:
            json.dump(records, handle, indent=2, allow_nan=False)
            handle.write("\n")
        os.replace(temporary, destination)
    except BaseException:
        try:
            os.unlink(temporary)
        except FileNotFoundError:
            pass
        raise


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--step", default=DEFAULT_STEP, help="source STEP file (default: ORCA_v1.step)")
    parser.add_argument(
        "--name", action="append", required=True, metavar="STEP_DEFINITION",
        help="exact XCAF definition name to extract; repeat for multiple records",
    )
    parser.add_argument("--output", required=True, help="destination measurement JSON file")
    args = parser.parse_args(argv)
    if len(set(args.name)) != len(args.name):
        parser.error("each --name must be unique")

    try:
        document, shape_tool, definitions = load_definitions(args.step)
        missing = [name for name in args.name if name not in definitions]
        if missing:
            raise MeasurementError("STEP definition name(s) not found: " + ", ".join(repr(name) for name in missing))
        records = []
        for name in args.name:
            shape = shape_tool.GetShape_s(definitions[name])
            record = measure_shape(shape, name)
            records.append(record)
            print(f"{name}: volume={record['volume_mm3']:.6f} mm^3, faces={sum(record['surface_counts'].values())}")
        write_json(args.output, records)
    except (MeasurementError, OSError, ValueError) as exc:
        print(f"extract_finger_measurements: {exc}", file=sys.stderr)
        return 1
    print(f"wrote {os.path.abspath(args.output)}: {len(records)} records")
    return 0


if __name__ == "__main__":
    sys.exit(main())
