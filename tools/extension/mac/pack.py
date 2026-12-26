"""This build's extension for Chrome: the source in extension/ with the app's logo, the
Mac look and Vietnamese only (Chrome shows an extension in the browser's language, here English).

    python3 tools/extension/mac/pack.py <folder to write>

Load that folder in chrome://extensions ("Load unpacked"); after packing again, its reload button.
The source files stay the author's, so that their fixes merge: what differs is put in here, and
packing stops when a place it changes is no longer there. `node tools/extension/test.mjs` checks
the source.
"""
import base64, json, pathlib, re, shutil, subprocess, sys

ROOT = pathlib.Path(__file__).resolve().parents[3]
SRC, HERE, ICONS = ROOT / "extension", pathlib.Path(__file__).parent, ROOT / "crates/app/assets/icons/app"
FILES = ["background.js", "video.js", "page.js", "popup.html", "popup.css", "popup.js", "popup-ui.js", "popup-downloads.js"]
# The logo's mark alone (tools/icon/mac_logo.py), white on the button's blue.
MARK = ('<svg class="logo" viewBox="236 228 552 558" fill="none" stroke="#fff" stroke-width="88" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">'
        '<path d="M512 268V574M390 456 512 578 634 456M276 584V654A92 92 0 0 0 368 746H656A92 92 0 0 0 748 654V584"/></svg>')


def change(text, old, new, times=1):
    if text.count(old) != times:
        sys.exit(f"pack.py: {text.count(old)} times, not {times}: {old[:90]}")
    return text.replace(old, new)


def main(out):
    version = json.loads(subprocess.run([sys.executable, ROOT / "tools/release/version.py", "json"], check=True, capture_output=True, text=True).stdout)["addon"]
    new = out.with_name(out.name + ".moi")
    shutil.rmtree(new, ignore_errors=True)
    (new / "icons").mkdir(parents=True)
    text = {f: (SRC / f).read_text(encoding="utf-8") for f in FILES}

    for px in (16, 32, 48, 128):
        shutil.copy(ICONS / f"mdm-{px}.png", new / f"icons/icon-{px}.png")
    logo = "data:image/png;base64," + base64.b64encode((ICONS / "mdm-48.png").read_bytes()).decode()
    text["video.js"], n = re.subn(r'const LOGO = "data:image/png;base64,[^"]+"', f'const LOGO = "{logo}"', text["video.js"])
    if n != 1:
        sys.exit("pack.py: video.js's LOGO")
    text["video.js"] = change(text["video.js"], '<img class="logo" alt="" draggable="false">', MARK)
    end = "  .spin, .menu .skrow { animation: none; }\n}\n`;"
    text["video.js"] = change(text["video.js"], end, end[:-2] + (HERE / "video.css").read_text(encoding="utf-8") + "`;")
    text["popup.css"] += (HERE / "popup.css").read_text(encoding="utf-8")

    # Vietnamese, numbers and dates too.
    shutil.copytree(SRC / "_locales/vi", new / "_locales/vi")
    words = new / "_locales/vi/messages.json"
    said = words.read_text(encoding="utf-8")
    # The video button's words are short; "Hỗ trợ MDM" stays, it is the author's own page.
    for old, own in (("Đã gửi đến Mister Download Manager", "Đã gửi đến ứng dụng"), ("Đang gửi đến MDM", "Đang gửi đến ứng dụng"), ("Đã thêm vào MDM", "Đã thêm vào ứng dụng"), ("MDM không phản hồi", "Ứng dụng không phản hồi"), ("Tải MDM", "Tải ứng dụng")):
        said = change(said, f'"{old}', f'"{own}')
    words.write_text(said, encoding="utf-8")
    text["popup.js"] = change(text["popup.js"], "ext.i18n.getUILanguage()", '"vi"')
    text["popup-ui.js"] = change(text["popup-ui.js"], "popupExt.i18n.getUILanguage()", '"vi"')
    text["video.js"] = change(text["video.js"], "ext.i18n.getUILanguage?.() || undefined", '"vi"')
    for f in ("popup.js", "popup-ui.js", "video.js"):
        text[f] = text[f].replace('.join(" · ")', '.join(", ")').replace("} · ${", "}, ${")
    for small in ('t("video_cant_save")', "status.sub"):
        text["video.js"] = change(text["video.js"], f"`· ${{{small}}}`", small)
    # It was loaded by hand on purpose: no way to the store's copy.
    text["popup-ui.js"] = change(text["popup-ui.js"], 'if (!self || self.installType !== "development") return null;', "return null;")

    for f, t in text.items():
        (new / f).write_text(t, encoding="utf-8")
    manifest = json.loads((SRC / "manifest.json").read_text(encoding="utf-8"))
    manifest |= {"version": version, "default_locale": "vi"}
    (new / "manifest.json").write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    # In place: Chrome keeps the folder it was given.
    out.mkdir(parents=True, exist_ok=True)
    for old in out.iterdir():
        shutil.rmtree(old) if old.is_dir() else old.unlink()
    for f in new.iterdir():
        shutil.move(f, out / f.name)
    new.rmdir()
    print(f"{out}: {version}")


if __name__ == "__main__":
    main(pathlib.Path(sys.argv[1]).resolve())
