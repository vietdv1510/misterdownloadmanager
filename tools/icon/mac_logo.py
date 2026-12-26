"""This build's logo for macOS: a download arrow going into a tray, on a blue squircle.

    python3 tools/icon/mac_logo.py <Chrome> <AppIcon.icns to write>

Writes crates/app/assets/icons/app/mdm-*.png and mdm-symbolic.svg (drawn by a headless Chrome,
which must be there) and the app bundle's .icns (iconutil, macOS's).
"""
import math, pathlib, subprocess, sys, tempfile

ROOT = pathlib.Path(__file__).resolve().parents[2]
APP = ROOT / "crates/app/assets/icons/app"


def squircle(a, n=5.0, k=360):
    points = []
    for i in range(k):
        t = 2 * math.pi * i / k
        c, s = math.cos(t), math.sin(t)
        points.append(f"{512+a*math.copysign(abs(c)**(2/n), c):.1f} {512+a*math.copysign(abs(s)**(2/n), s):.1f}")
    return "M" + "L".join(points) + "Z"


def mark(ink, stroke):
    return (f'<path d="M512 268V574M390 456 512 578 634 456M276 584V654A92 92 0 0 0 368 746H656A92 92 0 0 0 748 654V584" '
            f'fill="none" stroke="{ink}" stroke-width="{stroke}" stroke-linecap="round" stroke-linejoin="round"/>')


def logo(px, bundle):
    # The Dock's icons fill 824 of 1024 with their shadow round them; the app's own have no margin.
    box = "0 0 1024 1024" if bundle else "96 96 832 832"
    shadow = '<filter id="s" x="-20%" y="-20%" width="140%" height="140%"><feDropShadow dx="0" dy="10" stdDeviation="12" flood-color="#001a40" flood-opacity=".28"/></filter>' if bundle else ""
    # Heavier where it is small.
    stroke = 80 if px >= 64 else 90
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{px}" height="{px}" viewBox="{box}"><defs>'
            f'<linearGradient id="g" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#3a93ff"/><stop offset="1" stop-color="#0758d6"/></linearGradient>{shadow}</defs>'
            f'<path d="{squircle(412)}" fill="url(#g)"{" filter=" + chr(34) + "url(#s)" + chr(34) if bundle else ""}/>{mark("#fff", stroke)}</svg>')


# The mark's 562 of height is 14 of 22 points: 883 across, the mark in its middle.
MENU_BOX = "70.5 65.5 883 883"


def menu(px):
    """The menu bar's: the mark alone, black, for macOS to colour (a template image), 14 points
    high in the menu bar's 22."""
    return f'<svg xmlns="http://www.w3.org/2000/svg" width="{px}" height="{px}" viewBox="{MENU_BOX}">{mark("#000", 84)}</svg>'


def png(chrome, svg, px, out):
    with tempfile.TemporaryDirectory() as d:
        page = pathlib.Path(d) / "p.html"
        # Chrome's window is never narrower than some hundred points: the picture in the middle of
        # a larger one, cut out of it after (sips, macOS's).
        side = px if px > 600 else 600 + px % 2
        page.write_text(f'<body style="margin:0;overflow:hidden">{svg.replace("<svg ", f"<svg style=position:absolute;left:{(side-px)//2}px;top:{(side-px)//2}px ", 1)}', encoding="utf-8")
        subprocess.run([chrome, "--headless=new", f"--user-data-dir={d}/c", "--hide-scrollbars", "--default-background-color=00000000",
                        "--force-device-scale-factor=1", f"--window-size={side},{side}", f"--screenshot={out}", page.as_uri()], check=True, capture_output=True)
        subprocess.run(["sips", "-c", str(px), str(px), str(out)], check=True, capture_output=True)


if __name__ == "__main__":
    chrome, icns = sys.argv[1], pathlib.Path(sys.argv[2])
    for px in (16, 20, 24, 32, 48, 64, 128, 256):
        png(chrome, logo(px, False), px, APP / f"mdm-{px}.png")
    png(chrome, menu(48), 48, APP / "mdm-menu-48.png")
    (APP / "mdm-symbolic.svg").write_text(menu(16) + "\n", encoding="utf-8")
    with tempfile.TemporaryDirectory(suffix=".iconset") as d:
        for size in (16, 32, 128, 256, 512):
            for scale in (1, 2):
                name = f"icon_{size}x{size}{'@2x' if scale == 2 else ''}.png"
                png(chrome, logo(size * scale, True), size * scale, pathlib.Path(d) / name)
        subprocess.run(["iconutil", "-c", "icns", d, "-o", str(icns)], check=True)
