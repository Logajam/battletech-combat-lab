#!/usr/bin/env python3
"""Makes BattleROM's hex logo and its app icons (the owner, 2026-12-15).

    python tools/make_brand_icons.py            # writes the SVGs and, with resvg-py installed, the PNGs
    python tools/make_brand_icons.py --preview DIR   # also writes large preview PNGs into DIR

The owner's spec: the BattleROM logo (the orange BRM-5 box, reference_art/battlerom_ui/brm5_viewer/brm5_logo.svg) placed over a
chamfered hexagon shaped like the top of a level hex on the map (tabletop.js: flat-top hexes, the top face set in by 0.17 of
the hex's radius where a bevel drops toward a lower neighbour), flat edges up and down, the box standing on the hex's bottom edge with the hex 7.5% taller,
in a light metallic gray. The LOGO has no background. The APP ICON (home screen / desktop button) puts the same over black
with the holotable's grid running through it (tabletop.js's holotable floor: cyan lines, a stronger line every few cells).

Writes into engine/lab/web/:
  logo.svg                 the logo, transparent (also the page's favicon)
  icon-192.png, icon-512.png                     the app icon (purpose "any")
  icon-maskable-192.png, icon-maskable-512.png   the app icon with the hex inside the maskable safe circle (Android shapes)
  apple-touch-icon.png     180 px, for an iPhone / iPad home screen (iOS rounds the corners itself)
  favicon-32.png           the logo at 32 px, for browsers that take no SVG icon
and puts the logo into lab.css as the title bar's data URI (.logo), so the page needs no file for it.

PNGs need the resvg renderer: pip install resvg-py (only on the machine that makes them; the site uses the files).
"""
import math
import os
import re
import sys
import urllib.parse

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BOX_SVG = os.path.join(ROOT, "reference_art", "battlerom_ui", "brm5_viewer", "brm5_logo.svg")
WEB = os.path.join(ROOT, "engine", "lab", "web")

# ---- the box: its paths, as drawn (viewBox 0 0 565 760)
src = open(BOX_SVG, encoding="utf-8").read()
BW, BH = [float(v) for v in re.search(r'viewBox="0 0 ([\d.]+) ([\d.]+)"', src).groups()[:2]]
PATHS = re.findall(r"<path [^>]*/>", src)
SILHOUETTE = re.search(r'd="([^"]+)"', PATHS[0]).group(1)       # the first (orange) layer is the box's whole outline

# ---- the hex: flat-top. The owner first asked for it about 15% taller than the box, centred; then for the box to stand on the hex's bottom edge
# "as if both are sitting on the same surface", keeping the margin above the box as it was (7.5% of the box's height): so the hex is 7.5%
# taller than the box, flat edge to flat edge (2026-12-15)
TOP_MARGIN = 0.075 * BH
HEX_H = BH + TOP_MARGIN
APO = HEX_H / 2                     # apothem: centre to a flat edge
RAD = APO * 2 / math.sqrt(3)        # radius: centre to a corner
INSET = 0.17 * RAD                  # the top face is set in this far from each edge (tabletop.js DI)
PAD = 14                            # room for the outline and the box's shadow
LW, LH = 2 * RAD + 2 * PAD, HEX_H + 2 * PAD
CX, CY = LW / 2, LH / 2

# the metal: light gray, lit from the upper left like the rest of the interface
METAL_LO, METAL_HI = (0x7b, 0x85, 0x90), (0xf6, 0xf8, 0xfa)
LIGHT = (-0.45, -0.89)


def hexpts(r, cx=CX, cy=CY):
    return [(cx + r * math.cos(math.radians(60 * k)), cy + r * math.sin(math.radians(60 * k))) for k in range(6)]


def pts(p):
    return " ".join(f"{x:.1f},{y:.1f}" for x, y in p)


def mix(t):
    t = max(0.0, min(1.0, t))
    return "#%02x%02x%02x" % tuple(round(a + (b - a) * t) for a, b in zip(METAL_LO, METAL_HI))


def hex_group():
    """The chamfered metal hex with the box on it, in the logo's own coordinates (0 0 LW LH)."""
    outer, inner = hexpts(RAD), hexpts((APO - INSET) * 2 / math.sqrt(3))
    facets = []
    for k in range(6):                       # edge k runs from corner k to corner k+1; its outward normal points at 30 + 60k degrees
        a = math.radians(30 + 60 * k)
        lit = math.cos(a) * LIGHT[0] + math.sin(a) * LIGHT[1]
        quad = [outer[k], outer[(k + 1) % 6], inner[(k + 1) % 6], inner[k]]
        facets.append(f'<polygon points="{pts(quad)}" fill="{mix((lit + 1) / 2 * 0.95 + 0.02)}"/>')
    seams = "".join(f'<line x1="{outer[k][0]:.1f}" y1="{outer[k][1]:.1f}" x2="{inner[k][0]:.1f}" y2="{inner[k][1]:.1f}"/>' for k in range(6))
    # the box stands on the same surface as the hex: its bottom on the hex's bottom edge (the owner, 2026-12-15: "Align the bottom of the hex
    # with the bottom of the box, as if both are sitting on the same surface")
    bx, by = CX - BW / 2, CY + APO - BH
    box = "".join(PATHS)
    return f"""<defs>
<linearGradient id="brTop" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#eef1f4"/><stop offset=".55" stop-color="#d3d9df"/><stop offset="1" stop-color="#b9c1ca"/></linearGradient>
<linearGradient id="brSheen" x1="0" y1="0" x2="1" y2="0.35"><stop offset=".3" stop-color="#fff" stop-opacity="0"/><stop offset=".46" stop-color="#fff" stop-opacity=".45"/><stop offset=".6" stop-color="#fff" stop-opacity="0"/></linearGradient>
<filter id="brShadow" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="11"/></filter>
</defs>
<g>{"".join(facets)}</g>
<g stroke="#5d6772" stroke-opacity=".55" stroke-width="2.5">{seams}</g>
<polygon points="{pts(inner)}" fill="url(#brTop)"/>
<polygon points="{pts(inner)}" fill="url(#brSheen)"/>
<polygon points="{pts(inner)}" fill="none" stroke="#ffffff" stroke-opacity=".75" stroke-width="3"/>
<polygon points="{pts(outer)}" fill="none" stroke="#3f4952" stroke-width="6" stroke-linejoin="round"/>
<path d="{SILHOUETTE}" transform="translate({bx + 14:.1f} {by + 2:.1f})" fill="#10161f" fill-opacity=".34" filter="url(#brShadow)"/>
<g transform="translate({bx:.1f} {by:.1f})">{box}</g>"""


def logo_svg():
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {LW:.0f} {LH:.0f}" role="img" aria-label="BattleROM logo">'
            f"{hex_group()}</svg>")


def icon_svg(size, frac):
    """The app icon: black, the holotable grid, the hex logo; the hex's corners reach `frac` of the icon's size from its centre."""
    S = 1024.0
    scale = frac * S / RAD
    g = []
    step = S / 12                          # a cell; every third line is a stronger one, as the holotable's tile edges are
    for i in range(-6, 7):
        v = S / 2 + i * step
        major = i % 3 == 0
        op, w = (".42", 3.2) if major else (".17", 1.8)
        g.append(f'<line x1="{v:.1f}" y1="0" x2="{v:.1f}" y2="{S:.0f}" stroke-opacity="{op}" stroke-width="{w}"/>')
        g.append(f'<line x1="0" y1="{v:.1f}" x2="{S:.0f}" y2="{v:.1f}" stroke-opacity="{op}" stroke-width="{w}"/>')
    tx, ty = S / 2 - CX * scale, S / 2 - CY * scale
    return f"""<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" viewBox="0 0 {S:.0f} {S:.0f}">
<defs>
<radialGradient id="glow" cx=".5" cy=".5" r=".5"><stop offset="0" stop-color="#78c8e6" stop-opacity=".22"/><stop offset="1" stop-color="#78c8e6" stop-opacity="0"/></radialGradient>
<radialGradient id="fade" cx=".5" cy=".5" r=".72"><stop offset=".45" stop-color="#000" stop-opacity="0"/><stop offset="1" stop-color="#000" stop-opacity=".75"/></radialGradient>
</defs>
<rect width="{S:.0f}" height="{S:.0f}" fill="#000"/>
<g stroke="#78c8e6">{"".join(g)}</g>
<rect width="{S:.0f}" height="{S:.0f}" fill="url(#glow)"/>
<rect width="{S:.0f}" height="{S:.0f}" fill="url(#fade)"/>
<g transform="translate({tx:.1f} {ty:.1f}) scale({scale:.4f})">{hex_group()}</g>
</svg>"""


def sized(svg, w, h=None):
    h = h or w
    return re.sub(r"<svg ", f'<svg width="{w}" height="{h}" ', svg, count=1)


def main(argv):
    logo = logo_svg()
    open(os.path.join(WEB, "logo.svg"), "w", encoding="utf-8").write(logo + "\n")
    print("wrote logo.svg")
    # the title bar's copy: the same logo as a data URI in lab.css (a vector that is sharp at every size and needs no request of its
    # own, as the box alone was; the owner, 2026-12-04)
    flat = logo.replace("\n", "").replace('"', "'")
    uri = "data:image/svg+xml," + flat.replace("%", "%25").replace("<", "%3C").replace(">", "%3E").replace("#", "%23")
    css_path = os.path.join(WEB, "lab.css")
    css = open(css_path, encoding="utf-8").read()
    css, n = re.subn(r'(\.logo \{[^\n]*\n\s*background: url\(")data:image/svg\+xml,[^"]*("\))', lambda m: m.group(1) + uri + m.group(2), css, count=1)
    if n != 1:
        raise SystemExit("lab.css: the .logo background was not found")
    open(css_path, "w", encoding="utf-8").write(css)
    print("wrote the title bar logo into lab.css")
    try:
        from resvg_py import svg_to_bytes
    except ImportError:
        print("resvg-py is not installed: the PNGs were not made (pip install resvg-py)")
        return

    def png(svg, name, folder=WEB):
        data = svg_to_bytes(svg_string=svg)
        open(os.path.join(folder, name), "wb").write(bytes(data))
        print("wrote", os.path.relpath(os.path.join(folder, name), ROOT))

    # the hex fills the button (the owner, 2026-12-15: "The hex should fill the button, but its the box that gives the visual highlights for
    # identification"): corners at 0.49 of the size from the centre. The maskable copy, which a phone may cut to a circle or another shape,
    # keeps the whole HEX inside the safe circle (radius 0.4 of the size; the owner: "keep the hex inside the non cropped area too"): corners at
    # 0.39, leaving room for the outline
    for n in (192, 512):
        png(icon_svg(n, 0.49), f"icon-{n}.png")
        png(icon_svg(n, 0.39), f"icon-maskable-{n}.png")
    png(icon_svg(180, 0.49), "apple-touch-icon.png")
    png(sized(logo, 32, round(32 * LH / LW)), "favicon-32.png")
    if "--preview" in argv:
        out = argv[argv.index("--preview") + 1]
        os.makedirs(out, exist_ok=True)
        png(sized(logo, 900, round(900 * LH / LW)), "preview-logo.png", out)
        png(icon_svg(512, 0.49), "preview-icon.png", out)
        png(icon_svg(512, 0.39), "preview-icon-maskable.png", out)


if __name__ == "__main__":
    main(sys.argv[1:])
