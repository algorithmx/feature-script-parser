#!/usr/bin/env python3
"""Zoomed crops of the screenshots, for a viewer: the pictures are 1920 x 920 and the facts that
carry the verdict (OK button colour, dialog title colour, notice text) are 12-28 px tall. This only
crops and enlarges; it reads no text. Needs Pillow. Standard library otherwise.

    python3 -I examples/orca/false-clears/reverification/tools/zoom_crops.py [--all]

Writes into reverification/zoom/:
  ok-buttons-pass1.png   dialog header (title, OK, cancel) of the 12 first-pass failing-dialog shots, 3x
  ok-buttons-pass2.png   the same for the 12 pass-2 notice shots and the control, 3x
  ok-buttons-pass3.png   the same for the third pass (notice, pointer on OK, control), 3x, one column
  dialogs-pass2.png      whole dialogs of the pass-2 notice shots and the control, 2x
  --all: notice-<shot>.png, the notice set of every pass-2 notice shot and of B1-static.png, 2x
         (the box comes from the record stored next to the screenshot)

and prints three pixel tables for every screenshot: the mean colour of the OK button's interior
(where a dialog is open), which pictures carry the red "!" badge on the Features header, and which
carry Onshape's "Poor connection..." badge. Nothing here reads text.
"""
import json
import os
import re
import sys

from PIL import Image, ImageChops, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
EVID = os.path.dirname(HERE)
SHOTS = os.path.join(EVID, "screenshots")
OUT = os.path.join(EVID, "zoom")
FONT = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"

PASS2 = ["A1-pass2-notice.png", "A2-pass2-notice-1.png", "A2-pass2-notice-2.png", "A2-pass2-notice-3.png",
         "A2-pass2-notice-4.png", "A3-pass2-notice.png", "A4-pass2-notice.png", "A5-pass2-notice.png",
         "B2-06-pass2-notice.png", "B2-08-pass2-notice.png", "B2-09-pass2-notice.png", "B2-10-pass2-notice.png"]
PASS1 = ["A1-regeneration.png", "A2-regeneration-1.png", "A2-regeneration-2.png", "A2-regeneration-3.png",
         "A2-regeneration-4.png", "A3-regeneration-1.png", "A4-regeneration-1.png", "A5-regeneration-1.png",
         "B2-06-regeneration.png", "B2-08-regeneration.png", "B2-09-regeneration.png", "B2-10-regeneration.png"]
PASS3 = ["A5-pass3-notice.png", "A5-pass3-ok-hovered.png", "A5-pass3-control-ok-enabled.png"]
HEADER = (240, 76, 470, 110)
DIALOG = (244, 78, 470, 236)
OK_INTERIOR = (412, 81, 436, 105)  # the recorded OK button is [410, 79, 28, 28]
RED_BADGE = (189, 48, 57)  # the "!" circle of the Features header while the regeneration fails
RED_BADGE_BOX = (36, 110, 200, 146)
CONN_BADGE = (187, 81, 87)  # Onshape's "Poor connection..." indicator
CONN_BADGE_BOXES = ((250, 416, 282, 440), (44, 416, 76, 440))  # under a dialog / under the editor
MIN_PIXELS = 20


def shot(name):
    with Image.open(os.path.join(SHOTS, name)) as im:
        return im.convert("RGB")


def sheet(names, box, scale, out, cols):
    """The same box of several screenshots, enlarged, tiled with the file name above each."""
    font = ImageFont.truetype(FONT, 16)
    w, h = (box[2] - box[0]) * scale, (box[3] - box[1]) * scale
    rows = (len(names) + cols - 1) // cols
    canvas = Image.new("RGB", ((w + 16) * cols, (h + 36) * rows), (60, 60, 70))
    draw = ImageDraw.Draw(canvas)
    for i, name in enumerate(names):
        x, y = (i % cols) * (w + 16) + 8, (i // cols) * (h + 36) + 30
        draw.text((x, y - 22), name, fill=(255, 255, 120), font=font)
        canvas.paste(shot(name).crop(box).resize((w, h), Image.LANCZOS), (x, y))
    canvas.save(os.path.join(OUT, out))
    print("%s  %d pictures  %dx%d" % (out, len(names), canvas.width, canvas.height))


def ok_colour(name):
    px = list(shot(name).crop(OK_INTERIOR).getdata())
    mean = [sum(p[k] for p in px) / len(px) for k in range(3)]
    green = sum(1 for p in px if p[1] - (p[0] + p[2]) / 2 > 80) / len(px)
    return mean, green


def near(p, q, tol=28):
    return all(abs(p[k] - q[k]) <= tol for k in range(3))


def pixel_scans(present):
    """Which pictures carry the red error badge of the Features header, which the connection badge."""
    for label, colour, boxes in (("red \"!\" badge on the Features header", RED_BADGE, [RED_BADGE_BOX]),
                                 ("\"Poor connection...\" badge", CONN_BADGE, list(CONN_BADGE_BOXES))):
        hits = {}
        for name in sorted(present):
            im = shot(name)
            hits[name] = max(sum(1 for p in im.crop(b).getdata() if near(p, colour)) for b in boxes)
        found = [n for n, k in hits.items() if k >= MIN_PIXELS]
        print("\nPictures with the %s (rgb(%d, %d, %d), at least %d pixels in %s): %d of %d" % (
            label, *colour, MIN_PIXELS, " or ".join(str(b) for b in boxes), len(found), len(hits)))
        for n in found:
            print("  %-36s %d" % (n, hits[n]))


def pass2_twin(name):
    """The pass-2 picture of the same failing dialog as a first-pass picture (only A2 has several)."""
    case, rest = name.split("-regeneration", 1)
    return case + "-pass2-notice" + (rest if case == "A2" else ".png")


def pair_diffs():
    """Where a first-pass dialog differs from its pass-2 twin above the notices panel."""
    print("\nFirst-pass dialog against its pass-2 counterpart: pixels above the notices panel "
          "(y < 442) that differ in a channel by more than 6, as (x0, y0, x1, y1, count) per band of rows")
    for a, b in [(n, pass2_twin(n)) for n in PASS1] + [("A5-pass3-notice.png", "A5-pass3-ok-hovered.png")]:
        px = ImageChops.difference(shot(a).crop((0, 0, 1920, 442)), shot(b).crop((0, 0, 1920, 442))).load()
        pts = [(x, y) for y in range(442) for x in range(1920) if max(px[x, y]) > 6]
        runs = []  # [y0, y1, x0, x1, count] per band of rows
        for x, y in pts:
            if runs and y - runs[-1][1] <= 2:
                r = runs[-1]
                r[1], r[2], r[3], r[4] = y, min(r[2], x), max(r[3], x), r[4] + 1
            else:
                runs.append([y, y, x, x, 1])
        print("  %-23s vs %-23s %5d px  %s" % (a, b, len(pts), [(r[2], r[0], r[3], r[1], r[4]) for r in runs]))


def notice_zooms():
    font = ImageFont.truetype(FONT, 22)
    for name in PASS2 + ["B1-static.png"]:
        if name == "B1-static.png":
            box = (40, 520, 900, 722)
        else:
            rec = json.load(open(os.path.join(EVID, re.sub(r"-notice(-\d+)?\.png$", "", name) + "-onshape-regeneration.json"), encoding="utf-8"))
            info = [n for n in rec["noticeScreenshots"] if n["screenshot"] == "screenshots/" + name][0]
            g = info["setRect"]
            box = (40, int(g["top"]) - 14, 900, int(g["bottom"]) + 36)
        im = shot(name).crop(box)
        im = im.resize((im.width * 2, im.height * 2), Image.LANCZOS)
        canvas = Image.new("RGB", (im.width, im.height + 34), (60, 60, 70))
        ImageDraw.Draw(canvas).text((8, 4), name, fill=(255, 255, 120), font=font)
        canvas.paste(im, (0, 34))
        canvas.save(os.path.join(OUT, "notice-" + name))
    print("notice-*.png  %d pictures" % (len(PASS2) + 1))


def main():
    os.makedirs(OUT, exist_ok=True)
    present = {n for n in os.listdir(SHOTS) if n.endswith(".png")}
    missing = [n for n in PASS1 + PASS2 + PASS3 if n not in present]
    if missing:
        sys.exit("screenshots named in this tool are missing: %s" % missing)
    sheet(PASS1, HEADER, 3, "ok-buttons-pass1.png", 2)
    sheet(PASS2 + ["A3-pass2-control-ok-enabled.png"], HEADER, 3, "ok-buttons-pass2.png", 2)
    sheet(PASS3, HEADER, 3, "ok-buttons-pass3.png", 1)
    sheet(PASS2 + ["A3-pass2-control-ok-enabled.png"], DIALOG, 2, "dialogs-pass2.png", 3)
    if "--all" in sys.argv:
        notice_zooms()
    x0, y0, x1, y1 = OK_INTERIOR
    print("\nOK button interior (x %d-%d, y %d-%d): mean rgb, share of saturated-green pixels; white = no dialog" % (x0, x1, y0, y1))
    for name in sorted(present):
        if not any(key in name for key in ("notice", "regeneration", "control", "ok-hovered")):
            continue
        mean, green = ok_colour(name)
        print("  %-34s rgb(%5.1f, %5.1f, %5.1f)  %.0f %%" % (name, mean[0], mean[1], mean[2], green * 100))
    pixel_scans(present)
    pair_diffs()


if __name__ == "__main__":
    main()
