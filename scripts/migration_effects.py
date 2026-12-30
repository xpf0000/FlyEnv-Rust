"""Select checks from actual entry points independently of capability flags."""
from collections import Counter
import hashlib
import re
import subprocess


# Observations stay inside existing cases, covered by each behavior's parity seal.
GUIDE = {
    "icon": ("ui.frame", "展开侧栏，同语言、主题、状态。提交原版与实窗整图 PNG、摘要、像素框及倍率。核对实际墨迹、留白与裁切，不能只量图框。"),
    "labels": ("ui.controls", "切换条件前后逐项记录可见文字和热区。ID 或无障碍名称不能替代文字。纯图形按钮按原设计核对图形与提示。"),
    "menu": ("ui.extras", "从原版插槽和公共默认项独立列空态及有效行入口。实际点开逐项比顺序，含额外详情、页脚、二级操作和取消。"),
    "install": ("installations.first", "从完整可运行发行首次选版。按原版列所需资源，记录实际命中的资源及下游目标，不能只复制探测文件或预建结果。"),
    "init": ("core.entry", "不代替用户初始化。等待下游完成并回读实际对象，分开记录进入前旧错误和新增后台错误。"),
    "lifecycle": ("service.transition", "实测启动、受控停止失败、重试和回收。核对原进程身份、端点、页面及返回后状态，不能只验按钮。"),
}


def sources(root, entry):
    """Follow local imports, including pages mounted separately by composition."""
    key = entry["id"].split(".", 1)[1]
    composition = root / "src/app/Composition.ts"
    mounted = composition.read_text() if composition.exists() else ""
    for path in (root / "src/modules").glob("*/Module.ts*"):
        source = path.read_text()
        navigation = path.with_name("Navigation.ts")
        if navigation.is_file():
            source += navigation.read_text()
        ids = re.findall(r"""\btypeFlag:\s*["']([^"']+)["']""", source)
        if key not in ids and path.relative_to(root).as_posix() != entry.get("current"):
            continue
        folder = path.parent
        queue = [path, navigation]
        queue.extend(folder / name for name in re.findall(
            rf"""from\s*["']\.\./modules/{re.escape(folder.name)}/([\w./-]+)["']""", mounted))
        seen = set()
        while queue:
            module = queue.pop()
            for candidate in (module, module.with_suffix(".tsx"), module.with_suffix(".ts"),
                              module / "index.tsx", module / "index.ts"):
                if candidate.is_file():
                    break
            else:
                continue
            file = candidate.resolve()
            if file in seen or not file.is_relative_to(folder.resolve()):
                continue
            seen.add(file)
            content = re.sub(r"(?m)^\s*//.*|/\*[\s\S]*?\*/", "", file.read_text())
            yield content
            for name in re.findall(r"""(?:from\s*|import\(\s*)["'](\.[\w./-]+)["']""", content):
                queue.append(file.parent / name)


def infer(root, entry):
    kind, key = entry["id"].split(".", 1)
    groups, effects = set(), set()
    if kind not in {"module", "tool"}:
        return groups, effects
    code = "\n".join(sources(root, entry))
    if kind == "module" and (type(entry.get("asideIndex")) is int or re.search(r"\basideIndex\s*:", code)):
        effects.add("icon")
    # A shared switch (for example SiteForm.Setting) is outside the module
    # import walk. Its checked binding is still visible at the call site.
    if (re.search(r"<(?:Toggle|Switch|Checkbox|CheckBox|Radio)\b", code)
            or re.search(r"<[A-Z][\w.]*\b[^<>]*?\schecked\s*=", code)):
        effects.add("labels")
    if re.search(r"<(?:Sheet|Drawer)\b", code):
        groups.add("drawer")
    # managedServicePages composes the table, service controls, Static tab and
    # row menu outside the module's local import tree. Homebrew is optional.
    managed = re.search(r"\bmanagedServicePages\s*\(", code)
    if managed:
        groups.update({"interaction", "static", "wire"})
    if managed or re.search(r"<(?:ServiceManager|DropdownMenu|ContextMenu)\b|\.rowActions\s*=", code):
        effects.add("menu")
    table = managed or re.search(r"\b(?:serviceInstallationTable|serviceTargets)\s*\(", code)
    if table:
        groups.add("installations")
        effects.update({"install", "init"})
    if re.search(r"\binitialize\s*:\s*async\b", code):
        effects.add("init")
    if table or re.search(r"\bownedServiceControls\s*\(", code):
        effects.add("lifecycle")
        groups.update({"service", "messages"})
    if re.search(r"\bnew\s+CatalogOperations\s*\(", code):
        groups.add("terminal")
    if re.search(r"\b(?:new\s+VersionDocuments|configDialogTools)\s*\(|\.configTools(?:For)?\b|FlyEnv\.(?:chooseConfig\w+|exportConfig)\s*\(", code):
        groups.update({"panels", "files"})
    if re.search(r"\.specific\s*\(", code):
        groups.add("wire")
    if re.search(r"<(?:HoverCard|UrlQr|Sheet|DropdownMenu)\b", code):
        groups.add("interaction")
    if kind == "module" and re.fullmatch(r"[\w-]+", key):
        crate = root / "crates/modules" / key / "src"
        rust = "\n".join(p.read_text().split("#[cfg(test)]")[0] for p in crate.rglob("*.rs"))
        if re.search(r"\b(?:VersionCache|version_cache::Fingerprint)\b", rust):
            groups.add("cache")
        if re.search(r'\.env\(\s*"JAVA_HOME"|\bjava::(?:resolve|discover|select)\w*\(', rust):
            groups.add("dependency")
    return groups, effects


def draft(name):
    if name == "icon":
        return {side: dict(path="", sha256="", box=[], density=None) for side in ("reference", "actual")}
    if name in ("menu", "labels"):
        return {side: {"empty": None, "row": None} if name == "menu" else {"state": None}
                for side in ("expected", "actual")}
    fields = {"install": "required found selected resolved preparedByTest",
              "init": "expected readBack settled newErrors",
              "lifecycle": "owner resources started afterFailure stopped"}[name]
    result = dict.fromkeys(fields.split())
    if name == "lifecycle":
        for step in ("started", "afterFailure", "stopped"):
            result[step] = dict(process=None, visibleOwner=None, held=None)
    return result


def require(ok, message):
    if not ok:
        raise ValueError(message)


def text(value):
    return isinstance(value, str) and bool(value.strip())


def measure(root, shot, artifact):
    """Measure a reviewed, text-free icon slot against its dominant background."""
    path = artifact(root, shot["path"], "docs/v1/evidence/macos", ".png")
    data = path.read_bytes()
    require(hashlib.sha256(data).hexdigest() == shot["sha256"], "icon screenshot changed")
    require(data.startswith(b"\x89PNG\r\n\x1a\n") and data[12:16] == b"IHDR", "expected PNG")
    width, height = (int.from_bytes(data[i:i+4], "big") for i in (16, 20))
    box, density = shot["box"], shot["density"]
    require(isinstance(box, list) and len(box) == 4 and all(type(n) is int for n in box)
            and type(density) is int and density in (1, 2, 3), "invalid icon box or density")
    x, y, w, h = box
    require(0 <= x and 0 <= y and 0 < w <= 256 and 0 < h <= 256
            and x+w <= width <= 10000 and y+h <= height <= 10000, "icon outside screenshot")
    raw = subprocess.check_output(["magick", "png:-", "-crop", f"{w}x{h}+{x}+{y}",
                                   "+repage", "-depth", "8", "rgb:-"], input=data)
    require(len(raw) == w*h*3, "incomplete icon crop")
    pixels = list(zip(raw[::3], raw[1::3], raw[2::3]))
    background = Counter(pixels).most_common(1)[0][0]
    points = [(i % w, i // w) for i, color in enumerate(pixels)
              if max(abs(a-b) for a, b in zip(color, background)) > 55]
    require(points, "no visible icon")
    xs, ys = zip(*points)
    return tuple((max(axis) - min(axis) + 1) / density for axis in (xs, ys))


def strings(values):
    return isinstance(values, list) and all(text(v) for v in values)


def validate(root, name, data, artifact):
    require(isinstance(data, dict) and data.keys() == draft(name).keys(), f"missing {name} measurements")
    if name == "icon":
        ref, actual = data["reference"], data["actual"]
        require(all(isinstance(shot, dict) and text(shot.get("path")) for shot in (ref, actual)), "missing icon images")
        require(ref["sha256"] != actual["sha256"], "same image used for reference and actual")
        expected = measure(root, ref, artifact)
        observed = measure(root, actual, artifact)
        require(all(abs(a-b) <= 1 for a, b in zip(expected, observed)),
                f"icon painted bounds {observed} differ from {expected} pt")
    elif name in ("labels", "menu"):
        expected = data["expected"]
        require(isinstance(expected, dict) and expected and all(text(k) and strings(v) for k, v in expected.items()),
                f"missing {name} states")
        if name == "menu":
            require({"empty", "row"} <= expected.keys(), "missing menu coverage")
        if name == "labels":
            require(any(expected.values()), "no visible control labels or graphical alternatives")
        require(data["actual"] == expected, f"{name} differ from reviewed states")
    elif name == "install":
        require(strings(data["required"]) and data["required"] and strings(data["found"])
                and set(data["required"]) <= set(data["found"]), "incomplete distribution")
        require(text(data["selected"]) and data["resolved"] == data["selected"]
                and data["preparedByTest"] is False, "selection did not resolve independently")
    elif name == "init":
        require(data["settled"] is True and text(data["expected"]) and data["readBack"] == data["expected"]
                and data["newErrors"] == [], "initialization failed or missing downstream result")
    elif name == "lifecycle":
        owner = data["owner"]
        resources = data["resources"]
        require(text(owner) and strings(resources) and resources, "missing process identity or resources")
        for phase in ("started", "afterFailure", "stopped"):
            state = data[phase]
            stopped = phase == "stopped"
            identity = None if stopped else owner
            require(isinstance(state, dict) and set(state) == {"process", "visibleOwner", "held"}
                    and state["process"] == identity and state["visibleOwner"] == identity
                    and strings(state["held"]) and sorted(state["held"]) == ([] if stopped else sorted(resources)), f"service mismatch at {phase}")


def check(root, key, case, selected, review, artifact):
    expected = {name for name in selected if GUIDE[name][0] == key}
    block = case.get("effects")
    if not expected and block is None:
        return
    require(isinstance(block, dict) and block.keys() == expected, f"expected effects {sorted(expected)}")
    for name in sorted(expected):
        validate(root, name, block[name], artifact)
        prefix = f"EFFECT {name} {case['assertion']} "
        require(any(line.startswith(prefix) and line[len(prefix):].strip() for line in review.splitlines()),
                f"missing independent review: {prefix}")
