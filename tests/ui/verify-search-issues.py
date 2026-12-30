"""Use real --version failures in the five registered services and an isolated desktop."""
import argparse
from contextlib import ExitStack
import json
from pathlib import Path
import runpy
import select
import subprocess
import tempfile
from urllib.parse import quote

from native_window import foreground_host, live_window

NAV = runpy.run_path(str(Path(__file__).with_name("verify-search-navigation.py")))
ORDER = NAV["ORDER"]
press, wait, absent = (NAV[key] for key in ("press", "wait", "absent"))


def unmatched(program, status):
    # A nonzero Typesense invocation is still allowed to report a valid banner.
    # All other commands are deliberately unusable, including service starts.
    arg = "version" if program.name == "zincsearch" else "--version"
    program.write_text(f"""#!/bin/sh
test "$1" = "{arg}" || exit 90
echo 'Missing version dependency' >&2
exit {status}
""")
    assert program.is_file() and program.stat().st_mode & 0o100


def failed_probe(name, program):
    target = json.dumps("id:open-invalid-" + quote(str(program), safe=""))
    details = f"app.accessibility({target}).description"
    if name == "typesense":
        return f'expect({details}.includes("版本已安装")).toBe(true)\n'
    # Version.ts includes the command, non-empty output and the error text
    # returned by the original execPromise. stderr is present in both places.
    command = f'"{program}" ' + ("version" if name == "zincsearch" else "--version")
    error = "Missing version dependency\n"
    expected = f"{command}\n{error}\nError: Command failed: {command}\n{error}"
    return f"expect({details}).toBe({json.dumps(expected)})\n"


def last_two_tips(module, programs, output):
    # Position in the table, including any preceding valid rows, decides
    # placement. Do not assume a particular order for equal-version results.
    ids = ["id:open-invalid-" + quote(str(binary), safe="") for binary in programs]
    prefix = json.dumps(str(output / (module + "-unavailable-zh-dark-row-")))
    return f"""
const ids = {json.dumps(ids)}
for (const id of ids) await app.waitFor(id)
const rows = ids.map(id => ({{id, ...app.layout(id)}})).sort((a,b) => a.y-b.y)
for (const i of [2,3]) {{
  const row = rows[i]
  await app.hover("id:tab-service")
  await app.wait(500)
  const raw = app.accessibility(row.id).description
  const visible = raw.replace(/[ \\r\\n\\t\\f]+/g, " ").replace(/^ | $/g, "")
  const text = "text:" + visible
  await app.hover(row.id)
  await app.wait(160)
  expect(app.shows(text)).toBe(false)
  await app.waitFor(text)
  await app.wait(320)
  const tip = app.layout(text)
  expect(app.accessibility(row.id).description).toBe(raw)
  if (raw !== visible) expect(app.texts().includes(raw)).toBe(false)
  console.log("error placement", i+1, row.y, tip.y, tip.height)
  expect(i === 2 ? tip.y > row.y + row.height : tip.y + tip.height < row.y).toBe(true)
  await app.screenshot({prefix}+(i+1)+".png")
}}
"""


def finder(base, fixtures):
    home, env, bins = NAV["two_installations"](base, False)
    helper = base / "finder"
    subprocess.run(["/usr/bin/swiftc", Path(__file__).with_name("packaged-application.swift"), "-o", helper],
                   check=True, timeout=120)
    targets = {}
    for name, (valid, bad) in bins.items():
        root = Path(fixtures.enter_context(tempfile.TemporaryDirectory(
            prefix="flyenv-search-issues-", dir="/tmp"))).resolve()
        folder = root / ("FlyEnv-Positive-replacement-" + root.name)
        dist = bad.parent.parent if bad.parent.name == "bin" else bad.parent
        dist.rename(folder)
        (folder / ("FlyEnv-Finder-Witness-" + root.name)).touch()
        program = folder / bad.relative_to(dist)
        unmatched(program, 7)
        targets[name] = folder, program
        NAV["ENGINES"]["put"](home / name / "preferences.json", dict(
            dirs=[str(valid.parent), str(program.parent)], selected=str(valid), notes={}))
    with live_window("App.tsx", home, env=env, startup_timeout=1200, background=False) as step:
        driver = [helper, *foreground_host(), "watch-finder-installation"]
        for name, (folder, program) in targets.items():
            control = "open-invalid-" + quote(str(program), safe="")
            step(press("nav-" + name) + press("tab-service") + wait(control))
            with subprocess.Popen([*driver, folder], stdout=subprocess.PIPE, text=True) as observer:
                try:
                    assert select.select([observer.stdout], [], [], 15)[0]
                    assert observer.stdout.readline().strip() == "Ready to observe Finder"
                    step(press(control))
                    result, _ = observer.communicate(timeout=25)
                    assert observer.returncode == 0 and "exact private installation directory" in result, result
                    print(name, result.strip(), flush=True)
                finally:
                    if observer.poll() is None:
                        observer.terminate()
            profile = json.loads((home / name / "preferences.json").read_text())
            assert profile["selected"] == str(bins[name][0])


def groups(step, bins, home, output):
    # In the original only ZincSearch sets enable=false when probing fails.
    step(press("nav-startup-group") + press("group-add") + wait("group-name")
         + 'await app.type("id:group-name","Probe failures")\n' + press("group-next") + wait("group-editor-body")
         + 'await app.wait(900)\n'
         + 'for(let i=0;i<5 && !app.count("id:group-module-elasticsearch");i++){\n'
         + '  await app.scroll("id:group-editor-body",420)\n  await app.wait(700)\n}\n')
    expected = {}
    for name in ORDER:
        valid, bad = bins[name]
        prefix = "group-candidate-" + name + "-"
        missing = prefix + quote(str(bad), safe="")
        choice = absent(missing) if name == "zincsearch" else (
            wait(missing) + f'expect(app.accessibility("id:{missing}").label.includes({json.dumps(str(bad))})).toBe(true)\n'
            + press(missing))
        step(press("group-module-" + name) + wait(prefix + quote(str(valid), safe=""))
             + choice + press("group-module-" + name))
        if name != "zincsearch":
            expected[name] = str(bad)
    step(press("group-next") + press("group-save") + absent("group-editor-body") + 'await app.wait(600)\n')
    storage = home / "startup-group/flyenv-startup-groups.json"
    [saved] = json.loads(storage.read_text())["groups"]
    assert {item["module"]: item["versionBin"] for item in saved["items"]} == expected
    assert not saved.get("continueOnFailure")
    counts = ('const failed=()=>app.texts().filter(s=>s==="Failed · Failed to get software version, operation failed.").length\n'
              'const skipped=()=>app.texts().filter(s=>s==="Not run").length\n')
    step("".join(wait("member-run-" + item["id"])
                 + f'await app.waitUntil(()=>app.enabled("id:member-run-{item["id"]}"))\n'
                 for item in saved["items"])
         + 'expect(app.texts().includes("Configuration invalid")).toBe(false)\n'
         + counts + press("group-run-" + saved["id"])
         + 'await app.waitUntil(()=>failed()===1 && skipped()===3)\n'
         + 'await app.screenshot(' + json.dumps(str(output / "invalid-startup-group.png")) + ')\n')
    step(press("group-edit-" + saved["id"]) + wait("group-name")
         + 'await app.press("label:Continue starting remaining members if one fails")\n'
         + press("group-next") + 'await app.wait(500)\n' + press("group-next") + wait("group-item-order-3")
         + press("group-save") + absent("group-editor-body") + 'await app.wait(600)\n')
    [updated] = json.loads(storage.read_text())["groups"]
    assert updated["continueOnFailure"] and updated["items"] == saved["items"]
    step(counts + press("group-run-" + saved["id"])
         + 'await app.waitUntil(()=>failed()===4 && skipped()===0)\n')
    for name, (valid, _) in bins.items():
        assert json.loads((home / name / "preferences.json").read_text())["selected"] == str(valid)
    print("Startup editor retained four enabled paths, failed targets never took over a valid selection", flush=True)
    print("Startup policy verified with one failure and three not run, then four failures", flush=True)


def check(base, output):
    home, env, bins = NAV["two_installations"](base, False)
    for name, (valid, bad) in bins.items():
        unmatched(bad, 0)
        NAV["ENGINES"]["put"](home / name / "preferences.json", dict(
            dirs=[str(valid.parent), str(bad.parent)], selected="", notes={}))

    def preferences():
        return json.loads((home / name / "preferences.json").read_text())

    def shot(label):
        path = output / f"native-{name}-1200-en-light-{label}.png"
        return 'await app.wait(420)\n' + f'await app.screenshot({json.dumps(str(path))})\n'

    with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
        step('await app.setViewport(1200,800)\n')
        for name in ORDER:
            valid, bad = bins[name]
            a, b = (quote(str(path), safe="") for path in (valid, bad))
            title = "open-invalid-" + b
            editor = "edit-note-" + b
            step(press("nav-" + name) + press("tab-service") + wait(title) + wait("service-start-" + a)
                 + wait("note-" + b) + wait("details-" + b) + wait("environment-" + b)
                 + absent("select-" + b) + absent("service-start-" + b)
                 + f'expect(app.enabled("id:environment-{b}")).toBe(false)\n'
                 + f'expect(app.enabled("id:{title}")).toBe(true)\n'
                 + f'expect(app.accessibility("id:{title}").description.includes("The version has been installed")).toBe(true)\n'
                 + f'await app.hover("id:{title}")\nawait app.wait(180)\n'
                 + f'const full="id:installation-overflow-{b}"\n'
                 + f'const hint="text:"+app.accessibility("id:{title}").description\n'
                 + 'expect(app.shows(full)).toBe(true)\nexpect(app.shows(hint)).toBe(false)\n'
                 + 'await app.waitFor(hint)\nexpect(app.shows(full)).toBe(true)\n'
                 + f'const row=app.layout("id:{title}")\n'
                 + 'const before=app.layout(full), after=app.layout(hint)\n'
                 + 'console.log("installation path",row,before,after)\n'
                 + 'expect(before.y+before.height<=row.y && after.y>row.y+row.height).toBe(true)\n'
                 + shot("unmatched"))
            step(f'await app.hover("id:details-{b}")\n' + wait("command-path-" + b) + wait("command-alias-" + b)
                 + 'await app.waitFor("text:Add To PATH")\nawait app.waitFor("text:Set Alias")\n'
                 + f'expect(app.enabled("id:command-path-{b}")).toBe(false)\n'
                 + f'expect(app.enabled("id:command-alias-{b}")).toBe(false)\n'
                 + f'const frames=["details-","command-path-","command-alias-"].map(p=>app.layout("id:"+p+"{b}"))\n'
                 + 'expect(frames[1].y < frames[2].y).toBe(true)\nconsole.log("invalid menu", frames)\n'
                 + 'const [trigger,first,last]=frames\n'
                 + 'const observed=[trigger.x,trigger.y,trigger.width,trigger.height,first.x,first.y,first.width,last.y+last.height-first.y]\n'
                 + 'const reference=[1112,257.40625,28,28,950,257.5,150,71.1875]\n'
                 + 'expect(observed.every((n,i)=>Math.abs(n-reference[i])<=0.5)).toBe(true)\n'
                 + shot("unmatched-menu") + 'await app.hover("id:tab-service")\n' + absent("command-path-" + b))
            step(press("note-" + b) + wait(editor) + f'await app.paste("id:{editor}",{{text:"  version note  "}})\n'
                 + f'await app.submit("id:{editor}")\nawait app.waitFor("text:version note")\n'
                 + press("service-refresh") + 'await app.waitUntil(()=>app.enabled("id:service-refresh"))\n'
                 + wait("note-" + b) + 'await app.waitFor("text:version note")\n')
            profile = preferences()
            assert profile["selected"] == str(valid), name
            notes = [(json.loads(key), value) for key, value in profile["notes"].items()]
            directory = bad.parent.parent if bad.parent.name == "bin" else bad.parent
            assert notes == [([name, "", str(bad), str(directory)], "version note")], (name, notes)
            step(press("note-" + b) + press("clear-note-" + b) + f'await app.submit("id:{editor}")\n'
                 + wait("note-" + b) + 'await app.waitUntil(()=>!app.texts().includes("version note"))\n')
            assert preferences()["notes"] == {}
            print(name, "mixed results, error tip, read-only menu and independent empty-version note verified", flush=True)

        groups(step, bins, home, output)

    # In a fresh process all candidates are invalid. Neither the sidebar nor a
    # service action may run the previously selected binary. Check the actual
    # process error separately from the localized missing-version hint.
    for name, programs in bins.items():
        valid = programs[0]
        unmatched(valid, 7)
        for suffix in ("c", "d"):
            if name == "opensearch":
                program = NAV["PLUGIN"]["seed"](base / suffix) / "bin/opensearch"
            else:
                version = NAV["PROFILES"][name][0][0]
                program = NAV["ENGINES"]["scan_fixture"](name, base / suffix / name, version)
            unmatched(program, 0)
            programs.append(program)
        profile = preferences()
        profile["dirs"] = [str(program.parent) for program in programs]
        NAV["ENGINES"]["put"](home / name / "preferences.json", profile)
    settings = home / "settings.json"
    settings.write_text(json.dumps(dict(json.loads(settings.read_text()), locale="zh-CN", theme="dark")))
    # A previously saved ZincSearch member still resolves by path even though
    # the editor excludes this installation from new choices.
    storage = home / "startup-group/flyenv-startup-groups.json"
    saved = json.loads(storage.read_text())
    group = saved["groups"][0]
    zinc = bins["zincsearch"][1]
    group["items"].append(dict(type="service-version", module="zincsearch", id="saved-zinc",
                               versionPath=str(zinc.parent), versionBin=str(zinc)))
    storage.write_text(json.dumps(saved))
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
        for name in ORDER:
            a, b = (quote(str(path), safe="") for path in bins[name][:2])
            step(press("nav-" + name) + press("tab-service")
                 + wait("open-invalid-" + a) + wait("open-invalid-" + b)
                 + absent("service-start-" + a) + absent("service-start-" + b)
                 + wait("note-" + a) + wait("note-" + b)
                 + f'expect(app.enabled("id:switch-{name}")).toBe(false)\n'
                 + failed_probe(name, bins[name][0])
                 + f'expect(app.accessibility("id:open-invalid-{b}").description.includes("版本已安装")).toBe(true)\n'
                 + f'await app.hover("id:open-invalid-{a}")\nawait app.wait(1100)\n'
                 + 'await app.screenshot(' + json.dumps(str(output / f"{name}-unavailable-zh-dark.png")) + ')\n')
            step(last_two_tips(name, bins[name], output))
            print(name, "all probes failed, Chinese fallback and command errors verified", flush=True)
        step(press("nav-startup-group") + wait("member-run-saved-zinc")
             + 'await app.waitUntil(()=>app.enabled("id:member-run-saved-zinc"))\n'
             + press("group-run-" + group["id"])
             + 'await app.waitUntil(()=>app.texts().filter(s=>s==="失败 · 未获取到软件版本,操作失败").length===5)\n')
        print("Five saved paths returned the localized version failure, including ZincSearch", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--finder", action="store_true", help="Check the directory action in Finder instead")
    args = parser.parse_args()
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-search-issues-", dir="/tmp") as directory:
        if args.finder:
            with ExitStack() as fixtures:
                finder(Path(directory).resolve(), fixtures)
        else:
            print("Original overlay probe --issue-id", Path(directory).name.removeprefix("flyenv-search-issues-"), flush=True)
            check(Path(directory).resolve(), args.screenshots_dir.resolve())
