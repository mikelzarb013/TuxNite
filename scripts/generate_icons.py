#!/usr/bin/env python3
# Generate PNG icons from SVG for TuxNite
# Requires: pip install cairosvg

import os
import sys

try:
    import cairosvg
except ImportError:
    print("cairosvg not installed. Install with: pip install cairosvg")
    sys.exit(1)

svg_path = "assets/icons/tuxnite.svg"
output_dir = "assets/icons"

sizes = [16, 22, 24, 32, 48, 64, 128, 256, 512]

if not os.path.exists(svg_path):
    print(f"SVG not found: {svg_path}")
    sys.exit(1)

os.makedirs(output_dir, exist_ok=True)

for size in sizes:
    output_path = os.path.join(output_dir, f"tuxnite-{size}.png")
    try:
        cairosvg.svg2png(url=svg_path, write_to=output_path, output_width=size, output_height=size)
        print(f"Generated {output_path}")
    except Exception as e:
        print(f"Failed to generate {size}px: {e}")

print("Icon generation complete!")