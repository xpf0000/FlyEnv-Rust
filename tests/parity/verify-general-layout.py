"""Compare the two production renderers' layout logs in logical points."""
import argparse
from collections import Counter
import json
import math
from pathlib import Path
import struct
import subprocess
import sys
import tempfile

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--original", required=True, type=Path, help="Directory with settings-base-renderer.log and the Electron PNGs")
parser.add_argument("--native", required=True, type=Path, help="Native PNG directory")
parser.add_argument("--log", required=True, type=Path, help="Capture stdout from tests/ui/verify-settings-base.py")
parser.add_argument("--srgb-profile", type=Path, help="Also compare solid fills with ImageMagick and this sRGB ICC profile")
parser.add_argument("--self-test", action="store_true", help="Replay known regressions on temporary copies of the native log")
options = parser.parse_args()
sizes = {800: 600, 959: 720, 960: 720, 1200: 800, 1519: 934}
columns = ("settings-language", "settings-theme", "settings-brew", "settings-macports")
toggles = ("settings-use-proxy", "settings-force-start", "settings-show-ai", "settings-show-tool",
           "settings-auto-check", "auto-launch", "auto-start-service", "settings-auto-hide")
panels = tuple(key + "-panel" for key in (
    *columns[:2], "settings-proxy", *columns[2:], *toggles[1:], "settings-tray-style", "helper-fix"))
proxy_fields = ("settings-fast-proxy", "settings-proxy")
proxy_read = ("settings-fast-proxy-edit", "settings-proxy-copy", "settings-proxy-edit")
proxy_edit = tuple(key + "-" + action for key in proxy_fields for action in ("cancel", "confirm"))
fix_button = ".setup-common > .row-2:last-child .main > button"


def records(log, kind="general"):
    items = {}
    for line in log.read_text().splitlines():
        if line.startswith(kind + " "):
            _, width, state, payload = line.split(" ", 3)
            key = int(width), state
            assert key not in items, f"Duplicate {key} in {log}"
            items[key] = json.loads(payload)
    return items


def dimensions(file):
    with file.open("rb") as image:
        header = image.read(24)
    assert header.startswith(b"\x89PNG\r\n\x1a\n") and header[12:16] == b"IHDR", file
    return struct.unpack(">II", header[16:24])


def verify_images(width, state):
    height = sizes[width]
    for root, name in ((options.original, "original"), (options.native, "native")):
        path = root / f"{name}-general-{width}-{state}.png"
        pixels = dimensions(path)
        assert pixels in ((width, height), (width * 2, height * 2)), (path, pixels)


def reader(file, width):
    # AppKit embeds the monitor's ICC profile. Electron captures untagged
    # sRGB. Compare display-independent samples without rewriting either PNG.
    pixels, height = dimensions(file)
    scale = pixels / width
    rgb = subprocess.check_output(["magick", file, "-profile", options.srgb_profile, "-depth", "8", "rgb:-"])
    assert len(rgb) == pixels * height * 3

    def sample(x, y):
        left, top = int(x * scale), int(y * scale)
        offsets = [3 * (row * pixels + col) for row in range(top - 1, top + 2) for col in range(left - 1, left + 2)]
        return Counter(rgb[i:i + 3] for i in offsets).most_common(1)[0][0]
    return sample


def compare_colors(width, state, layout):
    bounds = sizes[width]
    original = reader(options.original / f"original-general-{width}-{state}.png", width)
    native = reader(options.native / f"native-general-{width}-{state}.png", width)
    points = [("background", width - 14, 102)]
    for selector, offsets in [(".main", [11]), (".el-select__wrapper", [5]), (".el-input__wrapper", [5]),
                              (".el-switch__core", [10, 30]), (".el-radio-button__inner", [6]),
                              (".el-input-group__append button", [6]), (".brew-src button", [6]), (fix_button, [6])]:
        for x, y, _, height, *_ in layout[selector]:
            points.extend((selector, x + offset, y + height / 2) for offset in offsets)
    deltas = []
    for selector, x, y in points:
        # Avoid the scroll boundary and the floating buttons.
        if not 84 < y < bounds - 24 or (x > width - 64 and y > bounds - 121):
            continue
        a, b = original(x, y), native(x, y)
        delta = max(abs(u - v) for u, v in zip(a, b, strict=True))
        assert delta <= 2, (width, state, selector, x, y, a.hex(), b.hex())
        deltas.append(delta)
    return deltas


def check_labels(width, state, layout, texts):
    # Only the settings page follows the tab strip. The sidebar comes first.
    tabs = layout["[role=tablist]"][0][4].splitlines()
    starts = [i for i in range(len(texts)) if texts[i:i + len(tabs)] == tabs]
    assert len(starts) == 1, (width, state, "tab labels", tabs)
    body = texts[starts[0] + len(tabs):]

    # Reconstruct the reading order from the measured Vue cards. Captions and
    # buttons share a row, so compare their horizontal order within that card.
    controls = [rect for selector in (".el-form-item__label", ".el-input-group__append button",
                ".el-select__wrapper", ".brew-src button", ".el-radio-button__inner", fix_button)
                for rect in layout[selector]]
    rows = []
    for title, card in zip(layout[".plant-title"], layout[".main"], strict=True):
        x, y, w, h = card[:4]
        rows.append(title)
        inside = [r for r in controls if x <= r[0] + r[2] / 2 < x + w and y <= r[1] + r[3] / 2 < y + h]
        rows.extend(sorted(inside, key=lambda r: (r[1], r[0])))
    assert len(rows) == len(controls) + len(layout[".main"])
    ordered = layout[".setup-common"][0][4].splitlines()
    assert [rect[4] for rect in rows] == ordered, (width, state, "original card order")
    # Virtualization may omit the prefix or suffix entirely outside the scroll
    # area. A partially clipped title can still have fully readable text.
    top, bottom = 78, sizes[width] - 20
    visible = [i for i, (_, y, _, h, *_) in enumerate(rows) if y + h > top and y < bottom]
    clipped = sum(y < top or y + h > bottom for _, y, _, h, *_ in (rows[i] for i in visible))
    assert visible and any(ordered[i:i + len(body)] == body and i + len(body) > visible[-1]
                           for i in range(visible[0] + 1)), (width, state, "label order", ordered, body)
    return len(tabs) + len(visible), clipped


reference = records(options.original / "settings-base-renderer.log")
actual = records(options.log)
labels = records(options.log, "labels")
cases = {(width, phase) for width in sizes for phase in ("top", "bottom")}
cases.update((width, phase) for width in (800, 1200) for phase in ("middle", "both", "quick"))
assert cases == set(reference), set(reference) ^ cases
assert not cases - set(actual), cases - set(actual)
assert cases == set(labels), cases ^ set(labels)
count, checked = 0, set()
label_count = clipped_count = 0
colors = []
maxima = dict(x=0, y=0, width=0, height=0)

for width, state in sorted(cases):
    height = sizes[width]
    original, native = reference[width, state], actual[width, state]
    verify_images(width, state)
    if options.srgb_profile:
        colors.extend(compare_colors(width, state, original))

    total, clipped = check_labels(width, state, original, labels[width, state])
    label_count += total
    clipped_count += clipped

    def check(key, expected, text_width=False):
        global count
        node = native.get(key)
        if not node:
            # NSH virtualizes children far outside the viewport.
            assert expected[1] >= height or expected[1] + expected[3] <= 0, (width, state, key)
            return
        for field, target in zip(maxima, expected[:4]):
            difference = abs(node[field] - target)
            tolerance = 2 if field == "width" and text_width else 0.5
            assert difference <= tolerance, (width, state, key, field, target, node[field])
            maxima[field] = max(maxima[field], difference)
        count += 1
        checked.add((width, key))

    check("setup-tabs", original["[role=tablist]"][0], True)
    left, _, content_width, _ = original[".setup-common"][0][:4]
    check("setup-base-scroll", [left, 78, content_width, height - 98])
    for key, rect in zip(columns, original[".el-select__wrapper"], strict=True):
        check(key, rect, key in columns[2:])
    for key, rect in zip(panels, original[".main"], strict=True):
        check(key, rect)
    for key, rect in zip(("settings-language-refresh", "settings-language-folder"), original[".plant-title button"], strict=True):
        check(key, rect)
    for key, rect in zip(("settings-brew-switch", "settings-macports-switch"), original[".brew-src button"], strict=True):
        check(key, rect, True)
    for key, rect in zip(("settings-use-proxy", *proxy_fields), original[".el-form-item__label"], strict=True):
        check(key + "-caption", rect)
    for key, rect in zip(proxy_fields, original[".el-input__wrapper"], strict=True):
        check(key, rect, True)
    for key, rect in zip(proxy_fields, original[".el-input-group__append"], strict=True):
        check(key + "-actions", rect, True)
    actions, absent = (proxy_edit, proxy_read) if state == "both" else (proxy_read, proxy_edit)
    for key, rect in zip(actions, original[".el-input-group__append button"], strict=True):
        check(key, rect, True)
    assert all(not native.get(key) for key in absent), (width, state, absent)
    for key, rect in zip(toggles, original[".el-switch__core"], strict=True):
        check(key, rect)
    for key, rect in zip(("float-tool", "float-ai"), original[".app-ai-btn"], strict=True):
        check(key, rect)
    if state == "bottom":
        classic, modern = original[".el-radio-button__inner"]
        check("settings-tray-classic", classic, True)
        check("settings-tray-modern", modern, True)
        check("settings-tray-style", [classic[0], classic[1], classic[2] + modern[2], max(classic[3], modern[3])], True)
        [fix] = original[fix_button]
        check("helper-fix", fix, True)
        button = native["helper-fix"]
        assert not button["clipped"]
        assert abs(button["y"] + 62 - (height - 20)) <= .5
    elif state == "both":
        assert not native["settings-fast-proxy-edit"]
    elif state == "middle":
        for key in columns[2:] + toggles[1:5]:
            assert not native[key]["clipped"] and not native[key]["hidden"], (width, key)
    else:
        assert native["settings-fast-proxy-edit"]

assert all((width, key) in checked for width in sizes for key in columns + toggles + panels + proxy_read)
print("PASS", len(cases), "pairs,", count, "control boxes, largest absolute differences in points", maxima)
print("PASS", label_count, "ordered labels including", clipped_count, "partially clipped boxes")

reference_help = records(options.original / "settings-base-renderer.log", "help")
actual_help = records(options.log, "help")
help_cases = {(width, name) for width in (800, 1200)
              for name in ("settings-language-refresh", "settings-language-folder", "settings-use-proxy-label",
                           "settings-fast-proxy-label", "settings-proxy-label", "force-start-help",
                           "auto-launch-help", "auto-start-help", "auto-hide-help", "tray-style-help")}
assert help_cases == set(reference_help) == set(actual_help), (set(reference_help), set(actual_help))
help_maxima = dict(x=0, y=0, width=0, height=0)
for width, state in sorted(help_cases):
    original, native = reference_help[width, state], actual_help[width, state]
    verify_images(width, state)
    for field in help_maxima:
        difference = abs(original[field] - native[field])
        assert difference <= 2, (width, state, field, original[field], native[field])
        help_maxima[field] = max(help_maxima[field], difference)
for key, expected in reference_help.items():
    assert actual_help[key]["text"] == expected["text"], (key, expected["text"], actual_help[key]["text"])
print("PASS", len(help_cases), "help popovers and their text, largest absolute differences in points", help_maxima)

reference_menus = records(options.original / "settings-base-renderer.log", "menu")
actual_menus = records(options.log, "menu")
menus = {"language-menu": 34, "theme-menu": 3, "brew-menu": 6, "macports-menu": 14}
menu_cases = {(width, name) for width in (800, 1200) for name in menus}
assert menu_cases == set(reference_menus) == set(actual_menus), (set(reference_menus), set(actual_menus))
menu_maxima = dict(x=0, center_y=0, width=0)
for width, state in sorted(menu_cases):
    verify_images(width, state)
    original, native = reference_menus[width, state], actual_menus[width, state]
    assert len(original["options"]) == menus[state]
    assert native["options"] == original["options"], (width, state, native["options"], original["options"])
    arrow, trigger = native["arrow"], native["trigger"]
    assert arrow and not arrow["hidden"] and not arrow["clipped"], (width, state, arrow)
    # NSH reports a rotated square's bounding origin and unrotated dimensions.
    inset = arrow["width"] / math.sqrt(2)
    assert abs(arrow["x"] + inset - trigger["x"] - trigger["width"] / 2) <= .5, (width, state, arrow)
    edge = original["y"] if original["y"] > trigger["y"] else original["y"] + original["height"]
    assert abs(arrow["y"] + inset - edge) <= .5, (width, state, arrow)
    # NSH exposes each option's text frame inside 20 pt row insets. Check
    # the selected row against Vue and all laid-out rows against its pitch.
    selected = original["selected"]
    assert native.get("selected") == [selected], (width, state, "selected", selected, native.get("selected"))
    item = native["rows"][selected]
    assert item and not item["clipped"] and not item["hidden"], (width, state, selected)
    x, y, row_width, row_height = original["row"]
    for index, box in enumerate(native["rows"]):
        if not box:
            continue
        expected_center = y + row_height * (index - selected + .5)
        delta = dict(x=abs(box["x"] - 20 - x), center_y=abs(box["y"] + box["height"] / 2 - expected_center),
                     width=abs(box["width"] + 40 - row_width))
        for key, difference in delta.items():
            assert difference <= (2 if key == "width" else .5), (width, state, index, key, difference)
            menu_maxima[key] = max(menu_maxima[key], difference)
    visible = sum(1 for row in native["rows"] if row and not row["clipped"] and not row["hidden"])
    assert visible == min(menus[state], 8), (width, state, visible)
print("PASS", len(menu_cases), "menus,", 2 * sum(menus.values()), "ordered options, selected rows and pitch", menu_maxima)

reference_previews = records(options.original / "settings-base-renderer.log", "preview")
actual_previews = records(options.log, "preview")
reference_sizes = records(options.original / "settings-base-renderer.log", "resize")
actual_sizes = records(options.log, "resize")
preview_cases = {(800, "preview"), (1200, "preview")}
assert preview_cases == set(reference_previews) == set(actual_previews), "MacPorts previews expected at both widths"
assert preview_cases == set(reference_sizes) == set(actual_sizes)
preview_maxima = dict(x=0, y=0, width=0, height=0)
for width, state in sorted(preview_cases):
    verify_images(width, state)
    original, native = reference_previews[width, state], actual_previews[width, state]
    assert len(original) == len(native) == 7
    for index in (2, 4):
        assert original[index]["resize"] == "vertical" and original[index]["minHeight"] == "31px"
    heights = reference_sizes[width, state]
    assert heights == [[168, 136], [168, 31]] == actual_sizes[width, state], (width, heights, actual_sizes[width, state])
    for index, (target, node) in enumerate(zip(original, native, strict=True)):
        assert node and not node["hidden"] and (index == 6 or not node["clipped"]), (width, index, node)
        for field in preview_maxima:
            difference = abs(node[field] - target[field])
            tolerance = 2 if index == 5 and field == "width" else 1 if field == "y" else .5
            assert difference <= tolerance, (width, state, index, field, target[field], node[field])
            preview_maxima[field] = max(preview_maxima[field], difference)
    if options.srgb_profile:
        before = reader(options.original / f"original-general-{width}-{state}.png", width)
        after = reader(options.native / f"native-general-{width}-{state}.png", width)
        # The two textareas and button use solid fills. The reserved area must
        # still match the page background before Open In Terminal is pressed.
        for index in (2, 4, 5, 6):
            box = original[index]
            point = box["x"] + 5, box["y"] + 16
            delta = max(abs(a - b) for a, b in zip(before(*point), after(*point), strict=True))
            assert delta <= 2, (width, state, index, delta)
            colors.append(delta)
print("PASS", len(preview_cases), "MacPorts previews, independent resizes and 14 boxes including terminal space", preview_maxima)
if options.srgb_profile:
    print("PASS", len(colors), "sRGB samples, maximum channel difference", max(colors))

if options.self_test:
    # Start with the successful run above. Change only one item per copy
    # and require the assertion for that particular control to catch it.
    regressions = [
        ("general 800 top", ("settings-language", "x"), 81, "settings-language"),
        ("general 800 bottom", ("settings-tray-style-panel", "height"), 92, "settings-tray-style-panel"),
        ("general 1200 bottom", ("settings-tray-style", "height"), 32, "settings-tray-style"),
        ("general 1200 top", ("settings-proxy-copy", "height"), 30, "settings-proxy-copy"),
        ("general 800 both", ("settings-fast-proxy-confirm", "height"), 30, "settings-fast-proxy-confirm"),
        ("general 800 bottom", ("helper-fix", "width"), 80, "helper-fix"),
        ("labels 1200 both", ("Cancel",), [], "label order"),
        ("labels 1200 top", ("Copy", "Edit"), ["Edit", "Copy"], "label order"),
        ("labels 800 both", ("取消",), ["取消", "取消"], "label order"),
        ("labels 800 top", ("复制",), ["额外", "复制"], "label order"),
        ("labels 1200 both", ("Cancel", "OK", "Current Proxy", "Cancel"),
         ["OK", "Current Proxy", "Cancel", "Cancel"], "label order"),
        ("labels 800 top", ("Brew源切换",), None, "label order"),
        ("menu 1200 language-menu", ("selected",), [], "language-menu"),
        ("menu 800 macports-menu", ("selected",), [1, 4], "macports-menu"),
        ("menu 1200 brew-menu", ("arrow",), None, "brew-menu"),
        ("help 800 tray-style-help", ("text",), "changed", "tray-style-help"),
        ("preview 1200 preview", (5, "y"), 474, "preview"),
        ("resize 800 preview", (0, 0), 136, "[168, 136]"),
    ]
    source = options.log.read_text().splitlines()
    with tempfile.TemporaryDirectory(prefix="flyenv-general-check-") as directory:
        modified = Path(directory) / "changed.log"
        for prefix, keys, value, expected in regressions:
            [index] = [i for i, line in enumerate(source) if line.startswith(prefix + " ")]
            record = json.loads(source[index][len(prefix) + 1:])
            if prefix.startswith("labels "):
                start = record.index(keys[0])
                assert tuple(record[start:start + len(keys)]) == keys
                if value is None:
                    del record[start:]
                else:
                    record[start:start + len(keys)] = value
            else:
                item = record
                for key in keys[:-1]:
                    item = item[key]
                assert item[keys[-1]] != value, (prefix, keys)
                item[keys[-1]] = value
            lines = source.copy()
            lines[index] = prefix + " " + json.dumps(record)
            modified.write_text("\n".join(lines) + "\n")
            result = subprocess.run([sys.executable, "-B", __file__, "--original", options.original,
                                     "--native", options.native, "--log", modified], capture_output=True, text=True)
            error = result.stderr.splitlines()[-1] if result.stderr else ""
            assert result.returncode and "AssertionError" in error and expected in error, (prefix, keys, error)
    print("PASS rejected", len(regressions), "individual layout, selection, text and resize regressions")
