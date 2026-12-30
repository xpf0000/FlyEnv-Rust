"""Compare card colors, shadows and layout landmarks on paired Vue and NSH screenshots with ImageMagick."""
import argparse
from collections import Counter
import json
from pathlib import Path
import struct
import subprocess

# The main pages are captured independently of the version and service states.
TABS = {"elasticsearch": 6, "meilisearch": 4, "typesense": 4, "zincsearch": 5}
SIZES = [(1200, "en-light"), (800, "zh-dark"), (1480, "zh-light")]


def states(module):
    yield from ("empty", "service", "running", "static")
    if module in ("meilisearch", "typesense"):
        yield "brew"
    for i in range(2, TABS[module]):
        yield f"tab{i}"
    if module == "meilisearch":
        yield "common"


def landmarks(state, width, height):
    # Use the captured Vue boxes to locate the relevant rules. Measure both
    # images independently. Offsets below are in logical window coordinates.
    if state.startswith("tab"):
        return (height - 98, height - 90, height - 21)
    if state == "common":
        # The first four cards wrap to a second line below 1280.
        return (103, 153, 214, 287, 313 if width >= 1280 else 464, height - 90)
    if state == "static":
        return (137, 196, 255, 314)
    if state == "brew":
        return (137, 190, 239.5)
    return (137, 190) if state == "empty" else (137, 190, 243, 296)


def common_values(data, width):
    """Find the first painted glyphs inside db_path and env, excluding their borders."""
    # Left edges from commonItem.vue's first two cards plus their body inset.
    starts = {800: (105, 447.5), 1200: (340, 623.328125), 1480: (340, 622.5)}
    for start in starts[width]:
        left = round(start * 2) + 6
        marks = []
        for y in range(482, 524):
            offset = y * width * 6
            background = data[offset + left * 3:offset + left * 3 + 3]
            for x in range(left + 1, left + 46):
                pixel = data[offset + x * 3:offset + x * 3 + 3]
                if max(abs(a - b) for a, b in zip(background, pixel)) > 55:
                    marks.append(x / 2)
                    break
        assert marks, f"missing configuration value at {width} near {start}"
        yield min(marks)


def selected_row(data, width):
    # Both isolated windows have just the selected module in the first
    # category. Sample inside the highlight, outside its icon and corners.
    folded = width == 800
    x = 4 if folded else 21
    center = (221 if folded else 165) * 2

    def color(y):
        start = (width * y + x) * 6
        return data[start:start + 3]

    fill = color(center)
    top = bottom = center
    while top > center - 100 and color(top - 1) == fill:
        top -= 1
    while bottom < center + 100 and color(bottom) == fill:
        bottom += 1
    assert 89 <= bottom - top <= 91, f"missing 45pt sidebar row at x={x}, found {top / 2}..{bottom / 2}"
    return top / 2, bottom / 2


def tab_fills(data, width, scale):
    # Above the glyphs, each wide flat run comes from the page, the group,
    # or the selected tab. A stale hover introduces a fourth solid fill.
    left = 79 if width <= 960 else 294
    start = (29 * scale * width + left) * scale * 3
    stop = start + (width - left - 22) * scale * 3
    colors = Counter(data[i:i + 3] for i in range(start, stop, 3))
    return [color for color, count in colors.items() if count >= 24 * scale]


def extra_fill(original, native):
    for color in native:
        if all(max(abs(a - b) for a, b in zip(ref, color)) > 4 for ref in original):
            return f"unexpected tab fill #{color.hex()}"
    return None


def srgb(path):
    # NSH embeds the monitor profile. The Electron reference is already sRGB.
    return subprocess.check_output([
        "magick", path, "-profile", "/System/Library/ColorSync/Profiles/sRGB Profile.icc",
        "-depth", "8", "rgb:-",
    ])


def card_colors(data, width, height, state, edges):
    """Sample plain surfaces away from labels, editor carets and floating tools."""
    def rgb(x, y):
        start = int(2 * y * width + x) * 6
        return data[start:start + 3]

    narrow = width == 800
    left, right = (59 if narrow else 294), width - 22
    x = right - 114
    result = {
        "tabs": rgb(left + (20 if narrow else 0) + 36, 18),
        "tab border": rgb(left + (20 if narrow else 0) + 36, 20),
        "top shadow": rgb(x, 76),
        "border": rgb(x, 78),
        "body": rgb(x, 80),
        "bottom shadow": rgb(x, height - 20),
        "left clip": rgb(left - 1, 233),
        "right shadow": rgb(right, 233),
        "last shadow pixel": rgb(right + 7, 233),
        "right clip": rgb(right + 8, 233),
    }
    if state in {"service", "running", "empty", "static", "brew"}:
        result["header rule"] = rgb(x, edges[0])
        result["table rule"] = rgb(x, edges[1])
    return result


def measure(path, width, height, rules, state, directory):
    with path.open("rb") as stream:
        header = stream.read(24)
    assert header[:8] == b"\x89PNG\r\n\x1a\n"
    assert struct.unpack(">II", header[16:]) == (2 * width, 2 * height), path
    data = srgb(path)
    assert len(data) == width * height * 12, path
    # In the content area, ignore floating app tools. The dominant color along each
    # sampled line distinguishes wide rules from glyphs and caret positions.
    columns = range((59 if width == 800 else 294) + 18, width - 82, 14)

    def band(y):
        offset = y * width * 6
        colors = [data[offset + 6*x:offset + 6*x+3] for x in columns]
        return Counter(colors).most_common(1)[0]

    def edge(near):
        center = int(near * 2)
        previous = band(center - 9)[0]
        for row in range(center - 8, center + 9):
            color, count = band(row)
            if count > len(columns) / 2 and max(abs(a-b) for a, b in zip(color, previous)) > 4:
                return row / 2
            previous = color
        raise AssertionError(f"{path.name} has no visible rule near {near}")

    edges = tuple(edge(y) for y in rules)
    result = selected_row(data, width) + edges
    if state == "common":
        result += tuple(common_values(data, width))
    if directory:
        # The folder button is followed by 16 pt of space, or a 48 pt web
        # action and then the space. Use the leading edge of the label, since
        # the selected working directory is unique to each running process.
        expected = (192 if width == 800 else 427) + (48 if state == "running" else 0)
        left = 2 * (expected - 10)
        marks = []
        for y in range(198, 230):
            offset = y * width * 6
            background = data[offset + 3*left:offset + 3*left+3]
            for x in range(left, left + 56):
                pixel = data[offset + 3*x:offset + 3*x+3]
                if max(abs(a-b) for a, b in zip(pixel, background)) > 52:
                    marks.append(x / 2)
                    break
        if not marks:
            raise AssertionError(f"{path.name} has no working directory label near {expected}")
        result += (min(marks),)
    return result, card_colors(data, width, height, state, edges), tab_fills(data, width, 2)


def invalid_path_color(path, top):
    """Use the solid red pixels inside a clipped path, away from the popovers."""
    data = srgb(path)
    assert len(data) == 2400 * 1600 * 3, path
    counts = Counter()
    for y in range(top, top + 55):
        for x in range(888, 1194):
            i = 3 * (y * 2400 + x)
            red, green, blue = data[i:i + 3]
            if red - max(green, blue) > 50:
                counts[data[i:i + 3]] += 1
    assert counts, f"{path.name} has no error-colored path"
    color, pixels = counts.most_common(1)[0]
    assert pixels > 50, (path, pixels)
    return color


def check_invalid_path(original, native, top):
    expected = invalid_path_color(original, top)
    actual = invalid_path_color(native, top)
    assert max(abs(a - b) for a, b in zip(expected, actual)) <= 4, (native.name, expected.hex(), actual.hex())


def compare_issues(reference, native):
    # Row 3 opens down, row 4 opens up. Both stay red during hover, even
    # when the message happens to be a localized fallback.
    for module in (*TABS, "opensearch"):
        for row, top in [(3, 620), (4, 726)]:
            check_invalid_path(reference / f"original-{module}-row-{row}.png",
                               native / f"{module}-unavailable-zh-dark-row-{row}.png", top)
    print("10 hovered error paths matched across five search engines")


def path_hints(path):
    """Measure the painted path and version popovers on the second row."""
    data = subprocess.check_output(["magick", path, "-depth", "8", "rgb:-"])
    assert len(data) == 2400 * 1600 * 3, path

    def rgb(x, y):
        offset = 3 * (y * 2400 + x)
        return data[offset:offset + 3]

    # On the upper padding line a continuous dark band belongs to the full
    # path. Buttons and glyphs on the same line only produce short runs.
    runs, start = [], None
    for x in range(240, 2200):
        if max(rgb(x, 432)) < 120:
            if start is None:
                start = x
        elif start is not None:
            runs.append((x - start, start))
            start = None
    assert runs and max(runs)[0] > 600, f"{path.name} missing immediate path tip"
    width, left = max(runs)
    label_center = (left + width / 2) / 2

    # The lower panel has a pale border on both sides over its full height.
    # Ignore the app sidebar and floating controls. Check the drawn horizontal
    # position rather than the untransformed box the UI test driver reports.
    def border(color):
        red, green, blue = color
        return 150 < red < 240 and green < 245 and blue > red

    edges = [x for x in range(600, 2320)
             if all(border(rgb(x, y)) for y in range(612, 770, 2))]
    assert edges and 570 < (edges[-1] - edges[0]) / 2 <= 602, f"{path.name} missing version popover"
    panel_center = (edges[0] + edges[-1] + 1) / 4
    # The real temporary directory differs between apps. Both anchor the
    # popover to the full inline span (14pt), not to the visible cell. The
    # 16pt path tip has 12pt padding on either side. Allow font rounding.
    expected = 447 + (width / 2 - 24) * 14 / 16 / 2
    assert abs(panel_center - expected) < 6, (path.name, panel_center, expected)
    return label_center


def compare(reference, native, modules, issues=False):
    checked = Counter()
    failures = []
    max_delta = 0
    for module in modules:
        if issues:
            name = f"{module}-1200-en-light-unmatched.png"
            check_invalid_path(reference / ("original-" + name), native / ("native-" + name), 511)
            original_tip = path_hints(reference / ("original-" + name))
            native_tip = path_hints(native / ("native-" + name))
            assert abs(original_tip - native_tip) <= .5, (name, original_tip, native_tip)
            print(module, "clipped path and version popovers matched", original_tip, native_tip)
        for width, mode in SIZES:
            height = 600 if width == 800 else 800
            for state in states(module):
                name = f"{module}-{width}-{mode}-{state}.png"
                rules = landmarks(state, width, height)
                directory = module == "meilisearch" and state in {"empty", "service", "running"}
                try:
                    params = (width, height, rules, state, directory)
                    vue, original_colors, original_tabs = measure(reference / ("original-" + name), *params)
                    nsh, native_colors, native_tabs = measure(native / ("native-" + name), *params)
                except (AssertionError, FileNotFoundError) as error:
                    failures.append(f"{name} {error}")
                    continue
                # Element Plus uses fractional CSS pixels. Allow one physical
                # pixel on a 2x surface, including the 49.2 pt Homebrew row.
                if any(abs(a - b) > .5 for a, b in zip(vue, nsh)):
                    failures.append(f"{name} Vue {vue} NSH {nsh}")
                    continue
                if unexpected := extra_fill(original_tabs, native_tabs):
                    failures.append(f"{name} {unexpected}")
                    continue
                # Core Graphics and Chromium use different shadow kernels.
                # Keep the allowance below the difference for an omitted shadow.
                for region, expected in original_colors.items():
                    actual = native_colors[region]
                    delta = max(abs(a - b) for a, b in zip(expected, actual))
                    max_delta = max(max_delta, delta)
                    if delta > 4:
                        failures.append(f"{name} {region} Vue #{expected.hex()} NSH #{actual.hex()}")
                        break
                else:
                    checked[module] += 1
    print(sum(checked.values()), "paired windows matched", dict(checked), "max sRGB difference", max_delta)
    if failures:
        raise SystemExit("\n".join(failures))


def compare_plugin(reference, native):
    """The plugin captures are downsampled to 1x by both window drivers."""
    states = ("service-stopped", "service-busy", "service-running", "initial-no-brew",
              "config-yaml", "config-jvm", "config-log4j", "config-common", "config-running",
              "config-updated", "tls-incomplete", "tls-rejected", "tls-success", "tls-result",
              "log-service", "log-empty")
    failures, count = [], 0
    layouts = {item["name"]: item["boxes"]
               for item in map(json.loads, (reference / "layout.jsonl").read_text().splitlines())
               if item["name"].endswith("-opensearch-config-common")}
    for line in (reference / "receipts.jsonl").read_text().splitlines():
        ref = json.loads(line)
        width = ref["width"]
        height = 600 if width == 800 else 800
        right, bottom = width - 22, height - 20
        left = 59 if width <= 960 else 294
        for state in states:
            name = f"{ref['lang']}-{width}-{ref['theme']}-opensearch-{state}.png"
            # Config.vue clips the outer card on all four sides. The nested
            # document casts a shadow inside the 8pt body padding. Other tabs
            # permit the outer shadow above, below and 8pt to the right.
            locations = [(right - 92, 74), (right + 3, 363), (right - 92, bottom + 4), (left - 4, 363)]
            if state.startswith(("config-", "tls-")):
                locations.extend([(left + 7, 363), (right - 8, 363)])
            if state == "config-common":
                # Use the actual Vue boxes to sample the unchecked track and
                # both CA input groups. Avoid the thumb, glyphs and edges.
                boxes = layouts["original-" + name[:-4]]
                switch, = (b for b in boxes if b["name"] == "el-switch" and b["y"] > 150)
                locations.append((int(switch["x"] + 30), int(switch["y"] + 16)))
                slots = [b for b in boxes if b["name"] in ("el-input-group__prepend", "el-button")
                         and b["y"] > 300 and b["height"] == 32]
                assert len(slots) == 4, (name, slots)
                for b in slots:
                    locations.append((int(b["x"] + 10), int(b["y"] + 16)))
            vue = srgb(reference / ("original-" + name))
            nsh = srgb(native / name)
            assert len(vue) == len(nsh) == width * height * 3, name
            if unexpected := extra_fill(tab_fills(vue, width, 1), tab_fills(nsh, width, 1)):
                failures.append(f"{name} {unexpected}")
                continue
            for x, y in locations:
                start = (y * width + x) * 3
                expected, actual = vue[start:start + 3], nsh[start:start + 3]
                if max(abs(a - b) for a, b in zip(expected, actual)) > 4:
                    failures.append(f"{name} ({x}, {y}) Vue #{expected.hex()} NSH #{actual.hex()}")
                    break
            else:
                count += 1
    print(count, "OpenSearch card, shadow and form comparisons matched")
    if not count or failures:
        raise SystemExit("\n".join(failures) or "No OpenSearch reference windows")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reference", type=Path, required=True)
    parser.add_argument("--native", type=Path, required=True)
    parser.add_argument("--module", choices=list(TABS), action="append")
    parser.add_argument("--issues", action="store_true", help="Also check the built-in unmatched-version captures")
    parser.add_argument("--overlays", action="store_true", help="Compare all five version-error overlays in dark mode")
    parser.add_argument("--plugin", action="store_true", help="Compare the 1x verify-opensearch-plugin.py states")
    args = parser.parse_args()
    if args.overlays:
        if args.plugin or args.module or args.issues:
            parser.error("--overlays uses the separate search-probe.py --overlays reference directory")
        compare_issues(args.reference, args.native)
    elif args.plugin:
        if args.module or args.issues:
            parser.error("--plugin uses the OpenSearch receipts instead of the built-in modules")
        compare_plugin(args.reference, args.native)
    else:
        compare(args.reference, args.native, args.module or TABS, args.issues)
