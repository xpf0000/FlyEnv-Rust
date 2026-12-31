"""Measure full-window FlyEnv and NSH pairs including every governance subpage at 2x."""
import argparse
from collections import Counter
from pathlib import Path
import runpy

layout = runpy.run_path(str(Path(__file__).with_name("check-search-layouts.py")))
VIEWS = {
    "consul": ("brew", "port", "tab2", "tab3"),
    "etcd": ("brew", "tab2", "tab3", "tab4"),
    "rnacos": ("brew", "tab2", "tab3", "tab3-1"),
    "temporal": ("tab2", "tab2-1", "tab3", "tab3-1", "tab3-2", "tab3-3"),
    "temporal-cli": ("tab2", "tab3"),
}


def pairs():
    for module, views in VIEWS.items():
        for width, theme in layout["SIZES"]:
            for state in ("service", "empty", "running", "static", *views):
                yield module, width, theme, state
            if width == 1200:
                yield module, width, theme, "menu"
        for width in [960, 961]:
            yield module, width, "en-light", "service"


def compare(original, native):
    errors = []
    passed = Counter()
    maximum = [0, 0]
    for module, width, theme, state in pairs():
        name = f"{module}-{width}-{theme}-{state}.png"
        height = 600 if width == 800 else 800
        kind = {"menu": "service", "port": "brew"}.get(state, state)
        rules = layout["landmarks"](kind, width, height)
        if kind.startswith("tab") and (module == "temporal" or module == "rnacos" and kind.startswith("tab3")):
            rules = (139, 148.5, *rules)
        parameters = (width, height, rules, kind, False)
        try:
            ref, colors, tabs = layout["measure"](original / ("original-" + name), *parameters)
            actual, painted, other = layout["measure"](native / ("native-" + name), *parameters)
            points = max(abs(a-b) for a, b in zip(ref, actual, strict=True))
            delta, sample = max((max(abs(a-b) for a, b in zip(color, painted[key])), key)
                                for key, color in colors.items())
            assert points <= .5, (ref, actual)
            assert delta <= 4, (sample, colors[sample].hex(), painted[sample].hex())
            unexpected = layout["extra_fill"](tabs, other)
            assert not unexpected, unexpected
            maximum = [max(maximum[0], points), max(maximum[1], delta)]
            passed[module] += 1
        except (AssertionError, FileNotFoundError) as error:
            errors.append(f"{name} {error}")
    print(sum(passed.values()), "matched pairs", dict(passed), "max pt and sRGB channel differences", maximum)
    if errors:
        raise SystemExit("\n".join(errors))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--original", required=True, type=Path)
    parser.add_argument("--native", required=True, type=Path)
    args = parser.parse_args()
    compare(args.original, args.native)
