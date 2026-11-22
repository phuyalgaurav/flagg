"""Export print vectors and platform raster formats from the generated SVGs."""
from io import BytesIO
from pathlib import Path
import shutil
import struct
import subprocess
import sys
import tempfile
from xml.etree import ElementTree

from PIL import Image
from reportlab.graphics import renderPDF, renderPS
from reportlab.graphics.shapes import Drawing, Group, Rect
from reportlab.graphics.svgpath import SvgPath
from reportlab.lib.colors import HexColor

output = Path(sys.argv[1])

for source in sorted((output / "vector").glob("*.svg")):
    root = ElementTree.parse(source).getroot()
    _, _, width, height = map(float, root.attrib["viewBox"].split())
    drawing = Drawing(width, height)
    drawing.translate(0, height)
    drawing.scale(1, -1)
    for node in root:
        attrs = node.attrib
        fill = HexColor(attrs["fill"])
        if node.tag.endswith("rect"):
            radius = float(attrs.get("rx", 0))
            drawing.add(Rect(0, 0, float(attrs["width"]), float(attrs["height"]),
                             rx=radius, ry=radius, fillColor=fill, strokeColor=None))
        if node.tag.endswith("path"):
            path = SvgPath(attrs["d"], fillColor=fill, strokeColor=None)
            if "transform" in attrs:
                x, y = map(float, attrs["transform"].removeprefix("translate(").removesuffix(")").split())
                group = Group(path)
                group.translate(x, y)
                drawing.add(group)
            else:
                drawing.add(path)
    renderPDF.drawToFile(drawing, str(source.with_suffix(".pdf")))
    renderPS.drawToFile(drawing, str(source.with_suffix(".eps")))

for source in sorted((output / "raster").glob("*.png")):
    with Image.open(source) as image:
        image.save(source.with_suffix(".webp"), "WEBP", lossless=True)
        background = "#101113" if source.stem.endswith(("-dark", "-white")) else "#EEF0F3"
        jpeg = Image.new("RGB", image.size, background)
        rgba = image.convert("RGBA")
        jpeg.paste(rgba, mask=rgba.getchannel("A"))
        jpeg.save(source.with_suffix(".jpg"), quality=95, subsampling=0)

social = output / "social" / "flagg-social-1200x630.png"
with Image.open(social) as image:
    image.convert("RGB").save(social.with_suffix(".jpg"), quality=95, subsampling=0)
    image.save(social.with_suffix(".webp"), "WEBP", lossless=True)

for name in ("flagg-app-store-1024", "flagg-apple-touch-180"):
    source = output / "icons" / (name + ".png")
    with Image.open(source) as image:
        opaque = image.convert("RGB")
    opaque.save(source)

sizes = [16, 24, 32, 48, 64, 128, 256]
pngs = [(size, (output / "icons" / f"flagg-{size}.png").read_bytes()) for size in sizes]
# Embed each separately rendered size so the smallest icon uses its own pixel grid.
header = struct.pack("<3H", 0, 1, len(pngs))
directory = BytesIO()
offset = len(header) + 16 * len(pngs)
for size, png in pngs:
    edge = size % 256
    directory.write(struct.pack("<4B2H2I", edge, edge, 0, 0, 1, 32, len(png), offset))
    offset += len(png)
(output / "icons" / "flagg.ico").write_bytes(header + directory.getvalue() + b"".join(png for _, png in pngs))

if shutil.which("iconutil"):
    with tempfile.TemporaryDirectory() as tmp:
        iconset = Path(tmp) / "Flagg.iconset"
        iconset.mkdir()
        for size in (16, 32, 128, 256, 512):
            for scale in (1, 2):
                suffix = "@2x" if scale == 2 else ""
                pixels = size * scale
                source = output / "icons" / f"flagg-{pixels}.png"
                shutil.copyfile(source, iconset / f"icon_{size}x{size}{suffix}.png")
        subprocess.run(["iconutil", "-c", "icns", str(iconset), "-o", str(output / "icons" / "flagg.icns")], check=True)
