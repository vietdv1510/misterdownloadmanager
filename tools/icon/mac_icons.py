"""Draws the Mac look's icons (crates/app/src/macicons.rs), a sheet to look them over with
(`--sheet out.html`).

The rules, those of the owner's own icon set: a 22-unit canvas (viewBox "1 1 22 22"), lines 1.8
wide with round caps and joins, every corner turned with a curve.
"""
import math, pathlib, sys

W = 1.8
INK, MUTED, BLUE, GREEN, RED = "#000000", "#5c636b", "#0a6be8", "#1b8437", "#d2281e"


def rect(x, y, w, h, r):
    return f"M{x+r} {y}H{x+w-r}A{r} {r} 0 0 1 {x+w} {y+r}V{y+h-r}A{r} {r} 0 0 1 {x+w-r} {y+h}H{x+r}A{r} {r} 0 0 1 {x} {y+h-r}V{y+r}A{r} {r} 0 0 1 {x+r} {y}Z"


def circle(x, y, r):
    return f"M{x-r} {y}A{r} {r} 0 1 1 {x+r} {y}A{r} {r} 0 1 1 {x-r} {y}Z"


def cog(lobes=8, r=8.35, a=0.95):
    n = 160
    pts = []
    for i in range(n):
        t = 2 * math.pi * i / n
        c = math.cos(lobes * t)
        q = r + a * math.copysign(abs(c) ** 0.7, c)
        pts.append(f"{12+q*math.sin(t):.2f} {12-q*math.cos(t):.2f}")
    return "M" + "L".join(pts) + "Z"


MAGNET = "M4 5.4Q4 4.2 5.2 4.2H7.8Q9 4.2 9 5.4V12.4A3 3 0 0 0 15 12.4V5.4Q15 4.2 16.2 4.2H18.8Q20 4.2 20 5.4V12.4A8 8 0 0 1 4 12.4Z"
DOC = "M13.4 2.8H8.2Q4.8 2.8 4.8 6.2V17.8Q4.8 21.2 8.2 21.2H15.8Q19.2 21.2 19.2 17.8V8.6Q19.2 7.6 18.5 6.9L15.1 3.5Q14.4 2.8 13.4 2.8Z"
FOLD = "M13.6 3V6Q13.6 8.4 16 8.4H19"
BIN = "M5.5 6.4 6.3 17.8Q6.5 21.2 9.9 21.2H14.1Q17.5 21.2 17.7 17.8L18.5 6.4"
LID = "M3.6 6.4H20.4M8.5 6.2V5.4Q8.5 2.9 11 2.9H13Q15.5 2.9 15.5 5.4V6.2"
PLAY = "M6.6 6.5C6.6 4.6 8.7 3.5 10.3 4.5L18.9 10Q20.9 12 18.9 14L10.3 19.5C8.7 20.5 6.6 19.4 6.6 17.5Z"
FOLDER = "M2.8 7.6Q2.8 4 6.4 4H8.4Q9.8 4 10.7 5L11.6 6Q12.5 7 13.9 7H17.6Q21.2 7 21.2 10.6V16.4Q21.2 20 17.6 20H6.4Q2.8 20 2.8 16.4Z"
BOX_LID, BOX = rect(2.7, 3.4, 18.6, 5.2, 2), "M4.3 8.6V16.6Q4.3 20.8 8.5 20.8H15.5Q19.7 20.8 19.7 16.6V8.6"
SQUARE, SCREEN, ROUND = rect(3, 3, 18, 18, 5), rect(2.6, 4.2, 18.8, 15.6, 4.6), circle(12, 12, 9.3)
SMALL_PLAY = "M10.3 9.2V14.8L15.1 12Z"
DOWN, TICK, HANDS = "M12 7.3V16M8.3 12.5 12 16.2 15.7 12.5", "M7.9 12.4 10.7 15.2 16.2 9.4", "M12 7V12.2L15.3 14.3"
TILES = [rect(x, y, 7.4, 7.4, 2.3) for x in (3.1, 13.5) for y in (3.1, 13.5)]
NOTE, HEADS = "M9 17.5V6.6Q9 5 10.6 4.7L17.3 3.3Q19.6 2.8 19.6 5.1V15.4", [circle(6.2, 17.5, 2.8), circle(16.8, 15.4, 2.8)]
LINES = "M8.8 6H20.5M8.8 12H20.5M8.8 18H20.5"
DOTS = [circle(4.4, y, 0.55) for y in (6, 12, 18)]

# name: outline paths (one colour, the theme's ink)
LINE = {
    "tb-add-url": ["M12 4.2V19.8M4.2 12H19.8"],
    "tb-add-torrent": [MAGNET],
    "tb-resume": [PLAY],
    "tb-stop": [rect(4.9, 4, 5, 16, 1.9), rect(14.1, 4, 5, 16, 1.9)],
    "tb-stop-all": [ROUND, "M9.7 8.9V15.1M14.3 8.9V15.1"],
    "tb-delete": [BIN, LID, "M10 10.8V16.4M14 10.8V16.4"],
    "tb-delete-completed": [BIN, LID, "M9 13.7 11.2 15.9 15 11.6"],
    "tb-delete-missing": [DOC, FOLD, "M9.8 12.6 14.2 17M14.2 12.6 9.8 17"],
    "tb-options": [cog(), circle(12, 12, 3)],
    "tb-scheduler": [rect(3, 4.4, 18, 16.6, 4.6), "M3.2 9.8H20.8M8 2.8V6M16 2.8V6M12 12.7V15.4L13.9 16.6"],
    "tb-start-queue": ["M3.5 6H20.5M3.5 12H11M3.5 18H9.5M17 11.4V20M13.5 16.7 17 20.2 20.5 16.7"],
    "tb-stop-queue": ["M3.5 6H20.5M3.5 12H11M3.5 18H11M15.4 12.2V19.6M19.8 12.2V19.6"],
    "tb-preview": [rect(2.7, 4, 18.6, 16, 4.6), "M14.7 4.2V19.8"],
    "cat-all": [SQUARE, DOWN],
    "cat-compressed": [BOX_LID, BOX, "M10 12.6H14"],
    "cat-documents": [DOC, "M8.7 12.4H15.3M8.7 16.3H12.8"],
    "cat-music": [NOTE, *HEADS],
    "cat-programs": TILES,
    "cat-video": [SCREEN, SMALL_PLAY],
    "cat-torrents": [MAGNET],
    "cat-unfinished": [ROUND, HANDS],
    "cat-finished": [ROUND, TICK],
    "cat-queues": [LINES, *DOTS],
    "cat-folder": [FOLDER],
    "cat-folder-open": [FOLDER, "M3 11.2H21"],
    # Icons of this set's own (maclook::icon).
    "mac-search": [circle(10.8, 10.8, 6.7), "M15.7 15.7 20.2 20.2"],
    "mac-more": ["".join(circle(x, 12, .65) for x in (5.4, 12, 18.6))],
    "mac-queue-main": ["M3.5 6H20.5M3.5 12H11M3.5 18H9.5M17 11.4V20M13.5 16.7 17 20.2 20.5 16.7"],
    "mac-queue-sync": ["M20.6 12A8.6 8.6 0 0 1 5.6 17.7M3.4 12A8.6 8.6 0 0 1 18.4 6.3M18.6 2.8V6.6H14.8M5.4 21.2V17.4H9.2"],
    "mac-folder_delete": ["M5 18.6A9.2 9.2 0 1 1 19 18.6", "M12 13.4 16 9", circle(12, 13.6, 0.5)],
    "mac-folder": [FOLDER],
    "mac-page_white": [DOC, FOLD],
    "mac-computer": [rect(4.2, 4.6, 15.6, 11.2, 2.6), "M2.4 19.4H21.6"],
    "mac-network-workgroup": [rect(9, 3, 6, 5.4, 1.7), rect(2.8, 15.6, 6, 5.4, 1.7), rect(15.2, 15.6, 6, 5.4, 1.7), "M12 8.4V12M5.8 15.6V14.2Q5.8 12 8 12H16Q18.2 12 18.2 14.2V15.6"],
    **{f"mac-queue-own-{i}": [SQUARE, s] for i, s in enumerate([
        circle(12, 12, 2.6), "M12 8.4 16 15H8Z", rect(8.8, 8.8, 6.4, 6.4, 1.4), "M12 8V16M8 12H16", "M8.4 10H15.6M8.4 14H15.6", "M9 9 15 15M15 9 9 15"])},
    "misc-up": ["M12 19.5V4.8M5.8 11 12 4.8 18.2 11"],
    "misc-down": ["M12 4.5V19.2M5.8 13 12 19.2 18.2 13"],
    "misc-remove": ["M6.2 6.2 17.8 17.8M17.8 6.2 6.2 17.8"],
}

# The status of a download: in its own colour.
STATUS = {
    "st-complete": (GREEN, [ROUND, TICK]),
    "st-downloading": (BLUE, [ROUND, DOWN]),
    "st-paused": (MUTED, [ROUND, "M9.7 8.9V15.1M14.3 8.9V15.1"]),
    "st-queued": (MUTED, [ROUND, HANDS]),
    "st-error": (RED, [ROUND, "M12 7.2V12.6", circle(12, 16.2, 0.3)]),
    "st-seeding": (GREEN, [ROUND, "M12 16.7V8M8.3 11.5 12 7.8 15.7 11.5"]),
    "st-checking": (BLUE, ["M20.6 12A8.6 8.6 0 0 1 5.6 17.7M3.4 12A8.6 8.6 0 0 1 18.4 6.3M18.6 2.8V6.6H14.8M5.4 21.2V17.4H9.2"]),
}
HEAD = '<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22"'
ROUNDS = 'stroke-linecap="round" stroke-linejoin="round"'


def line(paths, ink, width=W):
    return f'{HEAD} fill="none" stroke="{ink}" stroke-width="{width}" {ROUNDS}><path d="{"".join(paths)}"/></svg>'


def icons():
    out = {f"{n}-symbolic.svg": line(p, INK) for n, p in LINE.items()}
    out |= {f"{n}.svg": line(p, c, 1.9) for n, (c, p) in STATUS.items()}
    out["misc-emblem-ok.svg"] = f'{HEAD}><circle cx="12" cy="12" r="11" fill="{GREEN}"/><path d="M7 12.4 10.6 16 17 8.8" fill="none" stroke="#ffffff" stroke-width="3" {ROUNDS}/></svg>'
    return out


if __name__ == "__main__":
    got = icons()
    if "--sheet" in sys.argv:
        cells = "".join(f'<div>{s.replace("width=" + chr(34) + "22" + chr(34), "width=44", 1).replace("height=" + chr(34) + "22" + chr(34), "height=44", 1)}{s}<p>{n.replace("-symbolic", "")[:-4]}</p></div>' for n, s in got.items())
        cells = "".join(c if i == 0 else f'<div>{c}' for i, c in enumerate(cells.replace('id="m"', 'id="mXX"').replace("#m)", "#mXX)").split("<div>")))
        parts = cells.split("<div>")
        cells = "<div>".join(p.replace("mXX", f"m{i}") for i, p in enumerate(parts))
        pathlib.Path(sys.argv[sys.argv.index("--sheet") + 1]).write_text(
            f'<meta charset=utf-8><style>body{{font:12px -apple-system;color:#0c1014;display:grid;grid-template-columns:repeat(9,1fr);gap:18px 6px;padding:20px}}div{{text-align:center}}svg{{margin:0 5px;vertical-align:middle}}</style>{cells}', encoding="utf-8")
    else:
        rows = "".join(f'    (\n        "{n}",\n        r##"{s}"##,\n    ),\n' for n, s in got.items())
        root = pathlib.Path(__file__).resolve().parents[2]
        (root / "crates/app/src/macicons.rs").write_text(
            "//! The Mac look's icons, written by tools/icon/mac_icons.py (which has their rules); edit that.\n\n"
            f"pub const SET: &[(&str, &str)] = &[\n{rows}];\n", encoding="utf-8")
        print(len(got), "icon")
