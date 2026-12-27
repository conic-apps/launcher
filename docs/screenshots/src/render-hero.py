# Conic Launcher
# Copyright 2022-2026 ConicMC developers. All rights reserved.
# SPDX-License-Identifier: GPL-3.0-only

# Re-render hero.png from hero-layout.svg.
#
# rsvg-convert refuses external file references and ignores unregistered local
# fonts on macOS, so this script:
#   1. Generates the website-style conic hyperbola geometry and Comfortaa Nunito
#      glyph paths (from app/src/assets/fonts/ComfortaaNunito.ttf) into
#      hero-layout.svg, and
#   2. Inlines the theme screenshots as base64 data URIs before handing the SVG
#      to librsvg.
#
# Usage: python3 render-hero.py   (run inside docs/screenshots/src)

import base64
import math
import re
import subprocess
from pathlib import Path

from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.ttLib import TTFont

HERE = Path(__file__).parent
ROOT = HERE.parent.parent.parent
FONT_PATH = ROOT / "app" / "src" / "assets" / "fonts" / "ComfortaaNunito.ttf"
OUT = HERE.parent / "hero.png"
LAYOUT = HERE / "hero-layout.svg"

CONIC_CURVES = [
    (40, "#b4befe", 0.18),
    (110, "#89b4fa", 0.15),
    (180, "#89dceb", 0.12),
    (280, "#94e2d5", 0.09),
    (420, "#a6e3a1", 0.07),
    (640, "#f9e2af", 0.05),
]


def build_conic_svg() -> str:
    b = 200.0
    max_x = 900.0
    step = 8.0
    cx, cy = 540.0, 135.0
    rot = math.radians(-40.0)
    cos_r, sin_r = math.cos(rot), math.sin(rot)

    lines = []
    for a, color, opacity in CONIC_CURVES:
        paths = []
        for sx in (1, -1):
            for sy in (1, -1):
                pts = []
                x = float(a)
                while x <= max_x:
                    y = b * math.sqrt((x * x) / (a * a) - 1.0)
                    ux, uy = sx * x, sy * y
                    px = ux * cos_r - uy * sin_r
                    py = ux * sin_r + uy * cos_r
                    pts.append(f"{cx + px:.1f} {cy - py:.1f}")
                    x += step
                if pts:
                    d = "M" + " L".join(pts)
                    paths.append(f'<path d="{d}"/>')
        lines.append(
            f'    <g fill="none" stroke="{color}" stroke-width="1" opacity="{opacity}">\n'
            f'      {"".join(paths)}\n'
            f"    </g>"
        )
    return "\n".join(lines)


def text_to_svg_path(
    font: TTFont, wght: int, text: str, x: float, y: float, font_size: float, fill: str
) -> str:
    upem = font["head"].unitsPerEm
    scale = font_size / upem
    cmap = font.getBestCmap()
    glyph_set = font.getGlyphSet(location={"wght": wght})
    hmtx = font["hmtx"]

    cursor_x = x
    parts = []
    for ch in text:
        gname = cmap.get(ord(ch))
        if gname is None:
            continue
        pen = SVGPathPen(glyph_set)
        glyph_set[gname].draw(pen)
        d = pen.getCommands()
        if d:
            parts.append(
                f'<path d="{d}" transform="translate({cursor_x:.2f} {y:.2f}) scale({scale:.6f} {-scale:.6f})" fill="{fill}"/>'
            )
        advance, _ = hmtx[gname]
        cursor_x += advance * scale
    return "\n    ".join(parts)


def build_layout_svg() -> str:
    font = TTFont(FONT_PATH)

    conics = build_conic_svg()
    title_paths = text_to_svg_path(
        font, 700, "Conic Launcher", 186, 124, 60, "#ffffff"
    )
    sub_paths = text_to_svg_path(
        font,
        500,
        "A small, fast, and nimble Minecraft launcher",
        188,
        168,
        20,
        "#a6adc8",
    )

    return f"""<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink"
     width="1200" height="260" viewBox="0 0 1200 260">
  <defs>
    <clipPath id="frame">
      <rect width="1200" height="260" rx="18"/>
    </clipPath>

    <pattern id="grid" width="56" height="56" patternUnits="userSpaceOnUse">
      <path d="M 56 0 L 0 0 0 56" fill="none" stroke="#9399b2" stroke-opacity="0.11" stroke-width="1"/>
    </pattern>

    <clipPath id="shot-clip">
      <rect x="-165" y="-104.5" width="330" height="209" rx="10"/>
    </clipPath>

    <filter id="shadow" x="-20%" y="-20%" width="140%" height="160%">
      <feGaussianBlur in="SourceAlpha" stdDeviation="8"/>
      <feOffset dy="6" result="blur"/>
      <feComponentTransfer><feFuncA type="linear" slope="0.55"/></feComponentTransfer>
      <feMerge>
        <feMergeNode/>
        <feMergeNode in="SourceGraphic"/>
      </feMerge>
    </filter>
  </defs>

  <g clip-path="url(#frame)">
    <!-- Flat Catppuccin Crust background matching conic.app -->
    <rect width="1200" height="260" fill="#11111b"/>
    <rect width="1200" height="260" fill="url(#grid)"/>

    <!-- Conic-section hyperbolas (matching website WindowBackground geometry) -->
{conics}

    <!-- Fanned theme screenshots matching the original hero layout -->
    <g id="screenshot-fan">
      <g transform="translate(895 120) rotate(-10)">
        <g filter="url(#shadow)">
          <image xlink:href="../themes/mocha.png" x="-165" y="-104.5" width="330" height="209" clip-path="url(#shot-clip)"/>
        </g>
        <rect x="-165" y="-104.5" width="330" height="209" rx="10" fill="none" stroke="#585b70" stroke-opacity="0.7" stroke-width="1"/>
      </g>
      <g transform="translate(935 136) rotate(-3.5)">
        <g filter="url(#shadow)">
          <image xlink:href="../themes/macchiato.png" x="-165" y="-104.5" width="330" height="209" clip-path="url(#shot-clip)"/>
        </g>
        <rect x="-165" y="-104.5" width="330" height="209" rx="10" fill="none" stroke="#585b70" stroke-opacity="0.7" stroke-width="1"/>
      </g>
      <g transform="translate(975 152) rotate(3.5)">
        <g filter="url(#shadow)">
          <image xlink:href="../themes/frappe.png" x="-165" y="-104.5" width="330" height="209" clip-path="url(#shot-clip)"/>
        </g>
        <rect x="-165" y="-104.5" width="330" height="209" rx="10" fill="none" stroke="#585b70" stroke-opacity="0.7" stroke-width="1"/>
      </g>
      <g transform="translate(1015 168) rotate(10)">
        <g filter="url(#shadow)">
          <image xlink:href="../themes/latte.png" x="-165" y="-104.5" width="330" height="209" clip-path="url(#shot-clip)"/>
        </g>
        <rect x="-165" y="-104.5" width="330" height="209" rx="10" fill="none" stroke="#585b70" stroke-opacity="0.7" stroke-width="1"/>
      </g>
    </g>

    <rect x="0.5" y="0.5" width="1199" height="259" rx="17.5" fill="none"
          stroke="#9399b2" stroke-opacity="0.22"/>
  </g>

  <!-- Pure white logo-flat.svg -->
  <g transform="translate(46 70) scale(0.135)" fill="#ffffff">
    <path d="M268.528,872.284c76.345-17.011,286.141-67.728,469.425-303.455,152.996-211.249,89.986-365.471,89.986-365.471,0,0-62.719-265.855-429.162-189.618C50.4,91.095,0,348.307,0,348.307c0,0,64.789-195.439,322.099-278.197,257.309-82.758,372.231,31.441,372.231,31.441,0,0,150.087,110.334,63.353,322.831-115.158,280.677-489.155,447.902-489.155,447.902Z"/>
    <circle cx="526.968" cy="337.312" r="48.264"/>
    <circle cx="268.055" cy="310.623" r="48.264"/>
    <path d="M43.911,772.574c1.057-12.2,14.586-168.306,17.281-200.694,2.4-28.84,25.339-67.28,70.933-67.173,58.794.138,68.05,55.942,68.05,71.943s-.587,31.423-.587,31.423l185.016-65.436s-150.979-67.083-155.772-69.2c-4.798-2.119-11.144-9.841-8.508-20.802,2.339-9.728,15.391-18.219,25.591-13.69,10.2,4.529,210.033,92.289,219.081,96.282s39.127,22.404,39.478,64.16c.272,32.421-13.075,52.452-33.232,61.403-15.201,6.75-73.553,32.366-93.016,40.908-4.054,1.779-7.157,5.19-8.552,9.391l-24.446,73.603c-10.708,37.918-31.552,48.843-50.38,58.777-18.828,9.934-84.685,33.129-101.339,39.088-8.132,2.91-68.621,15.056-110.894-27.796s-38.886-79.987-38.703-82.187ZM101.514,573.417c-.464,5.446-15.946,190.053-15.946,190.053,0,0-3.984,37.72,26.302,62.422,24.924,20.328,61.015,20.517,77.833,14.849,11.872-4.002,57.166-21.691,77.24-29.271,18.563-7.009,33.483-22.54,43.339-54.027,15.422-49.271,23.125-72.15,23.125-72.15,0,0,1.387-10.637,16.65-16.65,15.262-6.012,86.393-37.352,95.012-41.235,13.397-6.036,23.77-20.953,15.026-38.528-4.201-8.444-14.66-24.605-37.85-16.289-16.047,5.754-232.579,83.595-240.914,86.644-13.956,5.107-24.865-1.802-24.652-10.368s1.5-60.409,1.841-72.974c.341-12.565-4.492-29.976-28.208-31.043-19.392-.872-27.746,16.233-28.798,28.566Z"/>
    <path d="M170.513,192.267c4.225-6.063,36.203-36.656,106.2-33.273s114.836,50.914,123.359,59.49c4.206,4.232,9.438,17.014.288,29.458-10.435,14.192-28.696,11.053-35.168,4.631-6.802-6.75-39.529-44.108-86.632-45.992-47.103-1.884-74.533,17.62-81.331,21.353-3.905,2.144-17.229,3.868-24.18-3.768-9.865-10.838-9.961-21.878-2.537-31.9Z"/>
  </g>

  <!-- Comfortaa Nunito (project UI font) -->
  <g>
    {title_paths}
    {sub_paths}
  </g>
</svg>
"""


def main() -> None:
    svg = build_layout_svg()
    LAYOUT.write_text(svg)

    def embed(match: re.Match) -> str:
        path = HERE / match.group(1)
        data = base64.b64encode(path.read_bytes()).decode()
        return f'xlink:href="data:image/png;base64,{data}"'

    rendered_svg = re.sub(r'xlink:href="(\.\./themes/[^"]+)"', embed, svg)
    tmp = Path("/tmp/conic-hero-render.svg")
    tmp.write_text(rendered_svg)
    subprocess.run(
        ["rsvg-convert", "-w", "2400", str(tmp), "-o", str(OUT)],
        check=True,
    )
    print(f"rendered {OUT}")


if __name__ == "__main__":
    main()
