"""Target closure checks. The default inventory audit keeps pre-gate decisions intact."""
import hashlib
import json
from pathlib import Path
import re
import shutil
import subprocess

import migration_effects as effects

# Frozen at a84a6db8. Never add new targets. --target always checks these too.
HISTORICAL = frozenset({"module.mariadb", "module.mysql", "module.postgresql",
                        "module.qdrant", "tool.regex-cheatsheet"})
DIRECTORY = Path("docs/v1/acceptance")
# Each key is independently reviewable. Text is plan guidance, never a passing result.
RULES = {
    "core": {
        "entry": "正式入口首次使用，首条业务断言前无代操作，核对默认值与真实结果",
        "failure": "历史失败输入或边界，证明成功和失败可区分，恢复后重试",
        "scope": "对照同类模块完整复用交互，固定原版历史与消费者，冻结产物、独立数据根、真实与模拟边界、公共影响",
    },
    "ui": {
        "frame": "同数据语言主题和缩放，从整窗祖先到详情再返回，800/常宽/宽屏与断点、侧栏折叠，有独立侧栏入口时核对原版图标实际可见范围与宽高比（空侧栏夹具不算对照）",
        "controls": "空/满行、加载/失败，图形与热区、键鼠焦点、工具栏顺序、显隐和禁用",
        "extras": "正反核对全部菜单、页签、右键、页脚，移除入口不换位置",
    },
    "tool": {"home": "正式工具箱搜索、分类、收藏与卡片宽度，稀疏及满行，详情往返"},
    "interaction": {"nested": "结果态展开下一层，改值确认、重开、取消、清空、零值/透明、拖动边界和快捷键"},
    "dynamic": {"reflow": "大小输入跨阈值，加载后量占位，重排滚到底继续操作，清空撤销旧占位"},
    "files": {
        "write": "同目录与异目录另存，验证目标内容可读且源字节受保护",
        "collision": "同名、格式变化、重复执行、授权覆盖、备份冲突、取消与写失败清理",
    },
    "batch": {"mixed": "有效无效混批和多输入同目标，逐项核对输出、源摘要和失败状态"},
    "panels": {"native": "限定进程和临时根，覆盖取消再取消，实际打开/保存、Finder 选中、下次目录分别取证"},
    "service": {
        "direct": "不预登记，从行内或正式主按钮启停，实际程序、工作目录、端点、退出回收与重开",
        "transition": "可控延迟观察操作中、失败恢复、重复点击，检查无关区域、停止和运行时额外底栏",
        "consumers": "侧栏、托盘、启动组、MCP 等逐入口实际目标，指定版本不改页面选择",
    },
    "messages": {
        "error": "真实失败，公共本地化提示位置、数量、旧通知副本、遮挡和点穿",
        "lifetime": "首次与再次、操作失败与意外退出，手动/自动关闭后轮询不重弹，不吞独立消息",
    },
    "database": {
        "empty": "空根接管及首次初始化，不预建库",
        "existing": "已有库直接启动，必要确认先取消再确认，重启后客户端读回既有标记",
        "guard": "配置覆盖、目录替换、占用和同号端口反例，验证不误接管、不删原数据",
    },
    "installations": {
        "first": "多版本首开不点行，空/失效/有效偏好与无可用项，配置日志及重开",
        "coexist": "共存冷扫、刷新及探测，排序、真实二进制、依赖与退出码，区分可用/已装/运行",
        "path": "宿主 PATH、登录首命中、软链、受管标记、别名和实际 PID，展示窗口不继承测试注入",
        "rows": "表头、首末行间距，横滚固定列、警告行、完整有序操作及其实际对象",
    },
    "versions": {
        "catalog": "逐来源验证刷新、空/失败、长列表、后缀及数位排序和目标",
        "change": "真实安装、卸载确认和取消，部分失败保留已装结果，刷新目标行",
    },
    "static": {
        "initial": "总量未知，首帧及仅有已收字节，实窗文字和填充均不能显示已满",
        "partial": "严格 1–99% 的文字及对应部分填充，另测完成，标明可控分块与真实传输",
        "cancel": "离页返回、取消未发布、重试、校验失败与缓存恢复",
    },
    "packages": {
        "partial": "可读、待授权与普通失败混合，逐项恢复，未知不提供安装",
        "trust": "区分 tap、单配方信任和安装，取消零执行，内嵌终端、退出和重读目标行",
    },
    "upgrade": {"preview": "核对 stable 与 revision、未链接同版误报、直接链接冲突、共享登录 PATH 缓存和退出后重采样"},
    "sql": {
        "profiles": "品牌配置节与旧文件兼容，普通默认端点、私有维护隔离，同号假监听与 socket、共存版本依赖",
        "restore": "口令转义、Unicode、多库部分失败，备份原件在新私有实例恢复，区分源实例 GTID 冲突",
    },
    "project": {"runtime": "项目列表和运行时分开检查，别名执行实际解释器，核对虚拟环境、路径空格和项目依赖"},
    "dependency": {"cold": "依赖页从未访问，已装未选、缺失及隐藏；补选和离页刷新，真实连接"},
    "drawer": {"overlay": "抽屉过渡态、关闭重开、顶层消息及关闭不点穿下层，核对实际连接"},
    "config": {
        "persist": "默认、旧模板和手改配置，启用/取消、冲突、恢复、另存、未改跳写与重开",
        "effective": "磁盘与当前/下次启动生效值、专属指令、配置检查、重启重试和下游连接",
    },
    "logs": {"rotate": "普通/错误日志层级、缺失与空、多字节长行、追加截断、轮转、清空和定位"},
    "tasks": {
        "owner": "跨页回连，同资源及别名互斥、独立资源并发，取消、迟到结果及退出回收",
        "partial": "多步结果逐项保留，重试不重复已成功副作用，刷新失败独立报告",
    },
    "terminal": {"session": "不同 owner 同 key 实际 PTY，隐藏重连，结束一条不影响另一条"},
    "cache": {"restart": "同根双进程冷暖对照，区分枚举/命中/执行，单文件或规则变化与不变对照"},
    "wire": {"contract": "真实序列化到消费类型，旧客户端、标准与专属接口、负例、注册移除和旧代排空"},
}


def target_entry(catalog, name):
    matches = [e for e in catalog["entries"] if name.casefold() == e["id"].casefold()]
    if not matches:
        matches = [e for e in catalog["entries"] if name.casefold() == e["id"].split(".", 1)[1].casefold()]
    if len(matches) != 1 or not re.fullmatch(r'[\w.-]+', matches[0]["id"]):
        raise ValueError(f"unknown or ambiguous target {name!r}, use the full INVENTORY id")
    return matches[0]


def required_groups(root, entry):
    return declared_groups(root, entry) | effects.infer(root, entry)[0]


def declared_groups(root, entry):
    kind, key = entry["id"].split(".", 1)
    groups = {"core"}
    if kind in {"tool", "module"}:
        groups.add("ui")
    if kind == "tool":
        groups.add("tool")
        groups.update({
            "ImageCompress": {"dynamic", "batch", "interaction", "files", "panels"},
            "base64-file-converter": {"dynamic", "files"},
            "EncryptDecryptText": {"interaction"},
        }.get(key, set()))
    if kind != "module":
        return groups
    # These services use file panels, terminal sessions and a version cache through
    # shared controllers that are not separate manifest capabilities.
    if key in {"mailpit", "apache"}:
        groups.update({"interaction", "files", "panels", "terminal", "cache", "wire"})
    if key in {"mysql", "mariadb", "mongodb", "postgresql"}:
        groups.add("dependency")
    if key in {"mysql", "mariadb"}:
        groups.update({"drawer", "sql"})
    if entry.get("group") == "dataBaseServer":
        groups.add("database")
    if entry.get("isService"):
        groups.add("service")
    # Same literal manifest contract as check-architecture, including family modules.
    for path in (root / "src/modules").glob("*/Module.ts*"):
        source = path.read_text()
        navigation = path.with_name("Navigation.ts")
        if navigation.is_file():
            source += navigation.read_text()
        ids = list(re.finditer(r'typeFlag:\s*"([^"]+)"', source))
        for i, match in enumerate(ids):
            if match[1] != key:
                continue
            end = ids[i+1].start() if i+1 < len(ids) else len(source)
            definition = source if len(ids) == 1 else source[match.end():end]
            caps = re.search(r'capabilities:\s*\[([^\]]*)\]', definition)
            if caps:
                names = set(re.findall(r'"([^"]+)"', caps[1]))
                groups.update(names & {"installations", "service", "versions", "config", "logs", "terminal"})
                if "projectServices" in names:
                    groups.update({"project", "tasks"})
                if "packageCatalog" in names:
                    groups.update({"packages", "versions", "upgrade"})
            if re.search(r'\b(managedArchiveSource|StaticTable|StaticSource|staticSource|archiveHomepage|versions\.static|static:\s*true)\b', source):
                groups.update({"static", "versions"})
    if "service" in groups:
        groups.add("messages")
    if "versions" in groups:
        groups.add("tasks")
    return groups


def plan(root, entry, include=()):
    extra, risks = effects.infer(root, entry)
    required = declared_groups(root, entry) | extra | set(include)
    probes = probe_names(required, entry["id"])
    return {"target": entry["id"], "required": sorted(required), "probes": probes,
            "effects": {name: {"case": effects.GUIDE[name][0], "review": effects.GUIDE[name][1],
                               "post": f"EFFECT {name} <assertion> <独立核对结果>"} for name in sorted(risks)},
            "probePlan": probe_plan(root, entry["id"], probes, include) if probes else {},
            "checks": {f"{group}.{key}": text for group, cases in RULES.items() if group in required
                       for key, text in cases.items()},
            "conditional": {g: cases for g, cases in RULES.items() if g not in required}}


OBSERVATIONS = {
    "static.initial": "received fill",
    "static.partial": "percent fill width",
    "messages.error": "visible duplicates localized positionChecked",
    "database.existing": "preparedByApp marker readBack",
    "installations.first": "preselected clickedBeforeCheck",
    "packages.partial": "usableRetained unknownInstallEnabled failedSeparated",
    "dependency.cold": "visitedFirst connected",
    "files.write": "outputReadable protectedUnchanged",
    "dynamic.reflow": "overflowTriggered nextAction staleSpace",
    "ui.frame": "widths fullWindow sameState",
    "ui.extras": "expected actual extraEntrances",
    "batch.mixed": "successes failures outputsChecked protectedUnchanged",
}


def template(planned):
    result = {"target": planned["target"], "excluded": dict.fromkeys(planned["conditional"], ""),
              "checks": {}}
    if planned["probes"]:
        result["probes"] = f"docs/v1/evidence/macos/{planned['target']}-probes.json"
    for key in planned["checks"]:
        case = dict(result="NOT_RUN", behavior="", assertion="", artifact="", revision="", quote="")
        if key in OBSERVATIONS:
            case["observed"] = dict.fromkeys(OBSERVATIONS[key].split())
        result["checks"][key] = case
    for name, spec in planned.get("effects", {}).items():
        result["checks"][spec["case"]].setdefault("effects", {})[name] = effects.draft(name)
    return result


def assertions(item):
    raw = item.get("assertions")
    if isinstance(raw, dict):
        raw = [{"id": k, "result": v} for k, v in raw.items()]
    if not isinstance(raw, list) or not raw:
        raise ValueError(f"{item['id']}: missing assertions")
    seen = set()
    for row in raw:
        key = row["id"]
        states = [row[k] for k in ("result", "status") if k in row]
        if not isinstance(key, str) or not key.strip() or key in seen or set(states) != {"PASSED"}:
            raise ValueError(f"{item['id']}: duplicate or unpassed assertion {key}")
        seen.add(key)
    return seen


def check_observations(key, data):
    """Typed observations for known false positives. Pixel comparisons use logical widths."""
    def number(v):
        return type(v) in (int, float) and 0 <= v < float("inf")

    if key in OBSERVATIONS and (not isinstance(data, dict) or set(data) != set(OBSERVATIONS[key].split())):
        raise ValueError(f"{key}: expected measurements {OBSERVATIONS[key]}")
    if key == "static.initial":
        valid = all(number(data[k]) and data[k] == 0 for k in ("received", "fill"))
    elif key == "static.partial":
        percent, fill, width = data["percent"], data["fill"], data["width"]
        valid = (all(map(number, [percent, fill, width])) and 1 <= percent <= 99 and 0 < fill < width
                 and abs(fill - width * percent / 100) <= 1 + width / 100)
    elif key == "messages.error":
        valid = (type(data["visible"]) is int and data["visible"] == 1
                 and type(data["duplicates"]) is int and data["duplicates"] == 0
                 and data["localized"] is True and data["positionChecked"] is True)
    elif key == "database.existing":
        valid = (data["preparedByApp"] is False and isinstance(data["marker"], str)
                 and data["marker"].strip() and data["marker"] == data["readBack"])
    elif key == "installations.first":
        valid = data["preselected"] is False and data["clickedBeforeCheck"] is False
    elif key == "packages.partial":
        valid = (data["usableRetained"] is True and data["unknownInstallEnabled"] is False
                 and data["failedSeparated"] is True)
    elif key == "dependency.cold":
        valid = data["visitedFirst"] is False and data["connected"] is True
    elif key == "files.write":
        valid = data["outputReadable"] is True and data["protectedUnchanged"] is True
    elif key == "dynamic.reflow":
        valid = (data["overflowTriggered"] is True and data["nextAction"] is True
                 and data["staleSpace"] is False)
    elif key == "ui.frame":
        widths = data["widths"]
        valid = (isinstance(widths, list) and all(number(v) for v in widths) and len(set(widths)) >= 3
                 and data["fullWindow"] is True and data["sameState"] is True)
    elif key == "ui.extras":
        valid = (isinstance(data["expected"], list) and data["expected"] == data["actual"]
                 and data["extraEntrances"] == [])
    elif key == "batch.mixed":
        valid = (all(type(data[k]) is int and data[k] > 0 for k in ("successes", "failures"))
                 and data["outputsChecked"] is True and data["protectedUnchanged"] is True)
    else:
        return
    if not valid:
        raise ValueError(f"{key}: observations contradict the required outcome")


def read_unique(pairs):
    obj = {}
    for k, v in pairs:
        if k in obj:
            raise ValueError(f"duplicate acceptance key {k}")
        obj[k] = v
    return obj


def related_items(entry, items):
    name = entry["id"]
    # Match the target package, not another application's references to its Vue files.
    kind, slug = name.split(".", 1)
    prefix = str(Path(entry["source"]).parent) + "/"
    related = {}
    for item in items:
        package = Path(item["acceptance"]).stem
        explicit = item.get("acceptanceTarget")
        if explicit is not None:
            if explicit == name:
                related[item["id"]] = item
        elif ((kind == "module" and (package == slug or item["id"].startswith(slug + ".")))
              or (kind == "tool" and any(p.startswith(prefix) for p in item["source"]))
              or entry["source"] in item["source"]):
            related[item["id"]] = item
    return related


def original_receipt(root, path):
    # Only unchanged historical reports in the background inventory audit.
    # Explicit closure, new reports and any resubmission always take today's checks.
    if not (root / ".git").exists():
        return False
    frozen = subprocess.run(["git", "show", f"5afe97e21cf0b9ff7bed0af3c65c1449a0a2e4de:{path}"],
                            cwd=root, capture_output=True)
    return frozen.returncode == 0 and frozen.stdout == (root / path).read_bytes()


def check_target(root, entry, items, artifact, fresh=False):
    name = entry["id"]
    path = DIRECTORY / (name + ".json")
    report = json.loads(artifact(root, str(path), DIRECTORY, ".json").read_text(), object_pairs_hook=read_unique)
    if report["target"] != name:
        raise ValueError(f"wrong target in {path}")
    extra, risks = effects.infer(root, entry)
    if not fresh and original_receipt(root, path):
        extra, risks = set(), set()
    required = declared_groups(root, entry) | extra
    omitted = report["excluded"]
    if not isinstance(omitted, dict) or set(omitted) - (RULES.keys() - required):
        raise ValueError(f"{name}: unknown or mandatory group excluded")
    check_probes(root, entry, RULES.keys() - omitted.keys(), report, artifact, fresh)
    expected = {f"{g}.{k}" for g in RULES.keys() - omitted.keys() for k in RULES[g]}
    checks = report["checks"]
    if not isinstance(checks, dict):
        raise ValueError("expected a checks object")
    if checks.keys() != expected:
        raise ValueError(f"{name}: missing {sorted(expected - checks.keys())}, unexpected {sorted(checks.keys() - expected)}")

    related = related_items(entry, items)
    if not related:
        raise ValueError(f"{name}: no behavior linked to original entry {entry['source']}")
    verified = {}
    reviews = {}
    for bid, item in related.items():
        if item["status"] == "N/A" and item["strategy"] == "NOT_APPLICABLE":
            if not any(isinstance(f.get("resolution"), str) and f["resolution"].strip()
                       for f in item.get("findings", []) if isinstance(f, dict)):
                raise ValueError(f"{bid}: undocumented N/A")
            continue
        if item["status"] != "VERIFIED" or item["platforms"]["macos"] != "OS_VERIFIED":
            raise ValueError(f"{bid}: expected VERIFIED with macOS OS_VERIFIED")
        verified[bid] = assertions(item)
        reviews[bid] = (root / item["reviews"]["post"]).read_text()

    if not verified:
        raise ValueError(f"{name}: no verifiable behaviors")
    for group, reason in omitted.items():
        if (not isinstance(reason, str) or not reason.strip()
                or not any(f"{group} N/A {reason}" in body.splitlines() for body in reviews.values())):
            raise ValueError(f"{name}: missing reviewed reason for {group}")
    check_cases(root, name, checks, verified, related, reviews, risks, artifact)


def check_cases(root, name, checks, verified, related, reviews, risks, artifact):
    used = set()
    for key, case in checks.items():
        try:
            bid = case["behavior"]
            if case["assertion"] not in verified.get(bid, set()):
                raise ValueError("missing verified target assertion")
            marker = f"{key} {case['assertion']} "
            if not any(line.startswith(marker) and line[len(marker):].strip() for line in reviews[bid].splitlines()):
                raise ValueError("missing case-specific post review")
            evidence = case["artifact"]
            if evidence not in related[bid]["evidence"]:
                raise ValueError("unlinked evidence")
            proof = artifact(root, evidence, "docs/v1/evidence/macos").read_text()
            # Reuse specific historical observations, not a generic PASSED label.
            quote = case["quote"]
            if (not isinstance(quote, str) or len(quote.strip()) < 8 or quote not in proof
                    or (evidence, quote) in used):
                raise ValueError("missing or repeated observation")
            used.add((evidence, quote))
            if not re.fullmatch(r"[0-9a-f]{8,40}", case["revision"]) or case["revision"] not in proof:
                raise ValueError("missing evidence revision")
            if case["result"] == "CLOSED":
                if (not isinstance(case.get("impact"), str) or not case["impact"].strip()
                        or not any(line.startswith(marker) and case["impact"] in line for line in reviews[bid].splitlines())):
                    raise ValueError("unreviewed reuse")
            elif case["result"] != "PASSED":
                raise ValueError("unpassed result")
            check_observations(key, case.get("observed", {}))
            effects.check(root, key, case, risks, reviews[bid], artifact)
        except (KeyError, ValueError, TypeError, OSError) as error:
            raise ValueError(f"{name}/{key}: {error}") from error


def audit(root, catalog, items, artifact, target=None):
    entries = {entry["id"]: entry for entry in catalog["entries"]}
    for item in items:
        if "acceptanceTarget" in item and item["acceptanceTarget"] not in entries:
            raise ValueError(f"{item['id']}: unknown acceptanceTarget")
    selected = target_entry(catalog, target)["id"] if target is not None else None
    if selected:
        names = {selected}
    else:
        names = {k for k, e in entries.items() if e.get("status") == "VERIFIED" and k not in HISTORICAL}
        names.update(p.stem for p in (root / DIRECTORY).glob("*.json"))
    for name in sorted(names):
        check_target(root, entries[name], items, artifact, fresh=name == selected)

# Only isolated component probes here. No user data, package installation or external services.
PROBES = {
    "installations": ["ServiceTable", "InstalledRows", "InstalledAlias"],
    "static": ["StaticVersions"],
    "config": ["ConfigActionsReview", "ConfigScrollbar"],
    "versions": ["SegmentCorners"],
    "logs": ["LogReader"],
    "packages": ["PackageCatalog"],
    "terminal": ["TerminalProviders"],
}


# Fixed shared controls, independent of the target's own business assertions.
# Pin the visual driver, fixture and the code responsible for the geometry.
VISUAL_PROBES = {
    "FrankenPHPFiles": ("tests/ui/verify-franken-files.py", "tests/ui/verify-franken-native.py",
                        "tests/ui/verify-caddy-actions.py", "tests/ui/node_window.py", "tests/ui/migration_probes.py",
                        "src/modules/FrankenPHP/Module.tsx", "src/components/Conf/index.tsx",
                        "src/components/Log/index.tsx", "src/components/UI/EditorFindPanel.tsx",
                        "crates/modules/caddy/src/document.rs", "crates/modules/caddy/src/frankenphp.Caddyfile",
                        "crates/modules/caddy/src/frankenphp.zh.Caddyfile"),
    "NginxUpgrade": ("tests/ui/verify-nginx-legacy.py", "tests/ui/node_window.py",
                     "tests/ui/migration_probes.py", "crates/platform/src/paths.rs",
                     "crates/modules/nginx/src/files.rs", "crates/modules/nginx/src/module.rs",
                     "src/modules/Nginx/Files.tsx", "src/components/Conf/index.tsx",
                     "src/components/Log/index.tsx", "src/components/UI/MessageLayer.tsx"),
    "ApacheDefaults": ("tests/ui/verify-apache-delta.py", "tests/parity/apache-default.cjs",
                       "tests/ui/mailpit_window.py", "tests/ui/node_window.py", "tests/ui/migration_probes.py",
                       "src/modules/Apache/Module.tsx", "src/modules/Apache/Directives.ts",
                       "src/modules/Apache/Common.tsx", "src/components/Conf/index.tsx",
                       "src/components/ModulePage/VersionDocuments.tsx", "src/core/Module/DocumentController.ts",
                       "crates/modules/apache/src/discovery.rs", "crates/modules/apache/src/document.rs",
                       "crates/modules/apache/src/template.rs", "crates/modules/apache/src/service.rs",
                       "crates/modules/apache/src/runtime.rs"),
    "RustFSControls": ("tests/ui/verify-rustfs-delta.py", "tests/ui/RustFSControlsProbe.tsx",
                       "tests/ui/verify-rustfs.py", "tests/ui/mailpit_window.py", "tests/ui/node_window.py",
                       "src/modules/RustFS/Module.tsx", "src/components/VersionManager/Index.tsx",
                       "src/components/ServiceManager/Index.tsx", "src/components/UI/Buttons.tsx",
                       "src/components/UI/styles.ts", "assets/icons/http.svg"),
    "MinioWordmark": ("tests/ui/verify-minio-wordmark.py", "tests/ui/mailpit_window.py",
                      "tests/ui/node_window.py", "src/modules/Minio/Module.tsx",
                      "src/app/layout/Aside.tsx", "assets/icons/minio.svg"),
    "Neo4jControls": ("tests/ui/verify-neo4j-delta.py", "tests/ui/Neo4jArrowProbe.tsx",
                      "tests/ui/verify-neo4j.py", "src/modules/Neo4j/JavaColumn.tsx",
                      "src/modules/Neo4j/Module.tsx", "src/components/ServiceManager/Index.tsx",
                      "src/components/ServiceManager/CommandMenu.tsx", "assets/icons/element-plus/ArrowDown.svg"),
    "SegmentCorners": ("tests/ui/verify-segment-corners.py", "tests/ui/SegmentCornersProbe.tsx",
                       "src/components/UI/Fields.tsx"),
    "ConfigScrollbar": ("tests/ui/verify-clickhouse-scrollbar.py", "tests/ui/verify-clickhouse.py",
                        "src/components/Conf/index.tsx", "src/components/Conf/Overview.tsx"),
}


def probe_command(test):
    if test in VISUAL_PROBES:
        args = {"ApacheDefaults": ["defaults"], "Neo4jControls": ["frames"],
                "NginxUpgrade": ["--upgrade"], "RustFSControls": ["controls"]}.get(test, [])
        return ["python3", "-E", "-B", VISUAL_PROBES[test][0], *args]
    return ["nsh", "test", f"tests/ui/{test}.test.tsx", "--target", "macos"]


def probe_names(groups, target=None):
    names = {test for group in groups for test in PROBES.get(group, [])}
    if target == "module.frankenphp":
        names.add("FrankenPHPFiles")
    if target == "module.apache":
        names.add("ApacheDefaults")
    if target == "module.nginx":
        names.add("NginxUpgrade")
    if target == "module.rustfs":
        names.add("RustFSControls")
    if target == "module.neo4j":
        names.add("Neo4jControls")
    if target == "module.minio":
        names.add("MinioWordmark")
    return sorted(names)


# Search assertions are shared by the two existing suites and their focused runner.
FILE_SEARCH_INPUTS = ("tests/ui/FileSearchChecks.ts", "src/components/UI/EditorFindPanel.tsx",
                      "src/components/UI/FileSearchRefresh.tsx")


def probe_digest(root, test):
    if test in VISUAL_PROBES:
        digest = hashlib.sha256()
        for file in (*VISUAL_PROBES[test], "tests/ui/native_window.py"):
            digest.update(file.encode() + b"\0" + (root / file).read_bytes())
        return digest.hexdigest()
    # Include every NSH entry actually opened, including multiple fixtures in one suite.
    path = root / f"tests/ui/{test}.test.tsx"
    digest = hashlib.sha256(path.read_bytes())
    if test in ("ConfigActionsReview", "LogReader"):
        owner = "Conf" if test == "ConfigActionsReview" else "Log"
        for file in (*FILE_SEARCH_INPUTS, f"src/components/{owner}/index.tsx"):
            digest.update(file.encode() + b"\0" + (root / file).read_bytes())
    for file in sorted(set(re.findall(r'open\(\s*["\']\./([\w.-]+\.tsx)["\']', path.read_text()))):
        digest.update(file.encode() + b"\0" + (path.parent / file).read_bytes())
    return digest.hexdigest()


def probe_plan(root, target, tests, include):
    """Avoid repeating successful work by surfacing evidence before building."""
    path = root / "docs/v1/evidence/macos" / (target + "-probes.json")
    saved = json.loads(path.read_text(), object_pairs_hook=read_unique) if path.is_file() else {}
    eligible = []
    pending = []
    for name in tests:
        run = saved.get("runs", {}).get(name, {})
        if (saved.get("target") == target and saved.get("platform") == "macos-arm64"
                and type(run.get("exitCode")) is int and run["exitCode"] == 0
                and run.get("command") == probe_command(name) and run.get("sha256") == probe_digest(root, name)):
            eligible.append(name)
        else:
            pending.append(name)
    command = ["python3", "scripts/check-migration.py", "--probe", target, "--output", str(path.relative_to(root))]
    for group in include:
        command.extend(["--include", group])
    if eligible:
        for name in pending:
            command.extend(["--only", name])
    return {"reviewForReuse": eligible, "missingOrStale": pending,
            "supplementAfterReview": command if pending else [],
            "freeGiB": shutil.disk_usage(root).free // (1024 ** 3),
            "build": "先确认间接依赖、生产实现和环境。保留构建缓存，冻结宿主，串行复用。同一回执用 --only 补缺失、失效或受影响项。无缺项不重跑。冷构建超时先检查活跃构建和磁盘。"}


def run_probes(root, entry, output, only, include=()):
    import os
    import platform
    import subprocess
    import tempfile
    if (platform.system(), platform.machine()) != ("Darwin", "arm64"):
        raise ValueError("native acceptance probes require macOS arm64")
    available = probe_names(required_groups(root, entry) | set(include), entry["id"])
    if not available or not set(only) <= set(available):
        raise ValueError(f"applicable shared probes: {available}")
    output.parent.mkdir(parents=True, exist_ok=True)
    report = {"target": entry["id"], "platform": "macos-arm64", "runs": {}}
    if output.is_symlink():
        raise ValueError("refuse indirect output")
    if output.exists():
        previous = json.loads(output.read_text(), object_pairs_hook=read_unique)
        if not isinstance(previous, dict) or previous.get("target") != report["target"] or previous.get("platform") != report["platform"]:
            raise ValueError("refuse to replace unrelated file")
        report["runs"] = previous["runs"]
    failed = []
    for test in sorted(set(only or available)):
        cmd = probe_command(test)
        record = {"command": cmd, "sha256": probe_digest(root, test), "exitCode": None}
        report["runs"][test] = record
        output.write_text(json.dumps(report, indent=2) + "\n")
        with tempfile.TemporaryDirectory(prefix="migration-test-") as home:
            env = dict(os.environ, FLYENV_POC_HOME=home, FLYENV_DATA_ROOT=home + "/legacy")
            print(" ".join(cmd), flush=True)
            record["exitCode"] = subprocess.run(cmd, cwd=root, env=env).returncode
        if probe_digest(root, test) != record["sha256"]:
            record["exitCode"] = None
        output.write_text(json.dumps(report, indent=2) + "\n")
        if record["exitCode"] != 0:
            failed.append(test)
    if failed:
        raise ValueError(f"failed shared probes: {failed}")


def check_probes(root, entry, groups, report, artifact, fresh):
    tests = probe_names(groups, entry["id"])
    if not tests:
        return
    path = artifact(root, report["probes"], "docs/v1/evidence/macos", ".json")
    data = json.loads(path.read_text(), object_pairs_hook=read_unique)
    if data["target"] != entry["id"] or data["platform"] != "macos-arm64":
        raise ValueError(f"{path}: wrong target or platform")
    for test in tests:
        run = data["runs"].get(test)
        if not isinstance(run, dict):
            raise ValueError(f"{test}: missing probe; rerun with --only {test}")
        if fresh and run["sha256"] != probe_digest(root, test):
            raise ValueError(f"{test}: probe changed; rerun with --only {test}")
        if (type(run["exitCode"]) is not int or run["exitCode"] != 0
                or run["command"] != probe_command(test)
                or not re.fullmatch("[0-9a-f]{64}", run["sha256"])):
            raise ValueError(f"{test}: missing or unsuccessful component run")
