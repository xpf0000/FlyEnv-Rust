"""Run Podman AppKit workflows with isolated CLI replies; no VM, socket or brew is used."""
import argparse
import json
from pathlib import Path
import platform
import re
import runpy
import tempfile

from native_window import live_window
from node_window import application_environment, show_node_navigation

helpers = runpy.run_path(str(Path(__file__).with_name("verify-temporal.py")))
wait, press, capture, contains = (helpers[key] for key in ("wait", "press", "capture", "contains"))
write = runpy.run_path(str(Path(__file__).with_name("verify-openclaw.py")))["write"]
MACHINE = "podman-machine-default"
ALPINE, HTTPD, JOB, WEB = (str(n) * 64 for n in range(1, 5))
SETTLE = "await app.wait(650)\n"
ESCAPE = 'await app.keyboard.press("escape")\nawait app.wait(350)\n'

# Only the programs in the fixture bin are discoverable by Profile::fixture.
PODMAN = """#!/bin/sh
set -eu
echo "podman $*" >> "$HOME/requests"
case "$*" in
  --version) echo "podman version $(cat "$HOME/version")";;
  "machine list --format json") cat "$HOME/machines";;
  "machine inspect podman-machine-default") cat "$HOME/default";;
  "machine inspect lab") cat "$HOME/lab";;
  "machine start lab") sleep 2; cp "$HOME/lab-running" "$HOME/lab";;
  "machine stop lab") cp "$HOME/lab-stopped" "$HOME/lab";;
  "system connection ls --format json") cat "$HOME/connections";;
  "--connection "*' ps -a --format json') cat "$HOME/containers";;
  "--connection "*' images --format json') cat "$HOME/images";;
  "--connection "*' inspect '*" --format json") cat "$HOME/info";;
  "--connection "*' rmi -f -- '*) cp "$HOME/remaining" "$HOME/images";;
  "--connection "*' tag '*) sleep 2; cp "$HOME/renamed" "$HOME/images";;
  "--connection "*' untag '*) echo removed;;
  *) echo "Unexpected fixture call $*" >&2; exit 90;;
esac
"""
BREW = """#!/bin/sh
set -eu
echo "brew $*" >> "$HOME/requests"
echo "Installing $*"
sleep 2
case "$*" in
  "install --verbose podman") cp "$HOME/podman" "$HOME/bin/podman";;
  "install docker-compose") cp "$HOME/docker-compose" "$HOME/bin/docker-compose";;
  *) exit 91;;
esac
echo Completed
"""
COMPOSE = """#!/bin/sh
set -eu
echo "docker-compose $*" >> "$HOME/requests"
if test "$*" = "--version"; then echo 'Docker Compose version v2.30.1'; exit 0; fi
test "$DOCKER_HOST" = "unix://$HOME/podman.sock"
case "$*" in
  *" -p preview ps --format json") echo '[{"Name":"web","State":"running"}]';;
  *" -p tools ps --format json") echo '[]';;
  *) echo "Unexpected fixture call $*" >&2; exit 92;;
esac
"""


def fixture(home, scene):
    root = home / "pod"
    (root / "bin").mkdir(parents=True, mode=0o700)

    def store(file, value):
        write(root / file, json.dumps(value) + "\n")

    def machine(name, state):
        return [dict(Name=name, State=state, Resources=dict(CPUs=4, Memory=4096, DiskSize=100),
                     Rootful=False, UserModeNetworking=True, Rosetta=True,
                     Created="2026-01-01 09:00:00", LastUp="2026-01-03 12:00:00",
                     SSHConfig=dict(IdentityPath=str(root / "id_ed25519"), RemoteUsername="core", Port=55231),
                     ConnectionInfo=dict(PodmanSocket=dict(Path=str(root / "podman.sock"))))]

    write(root / "version", "5.0.0" if scene == "legacy" else "6.1.2")
    write(root / "podman", PODMAN, True)
    write(root / "docker-compose", COMPOSE, True)
    if scene != "onboarding":
        write(root / "bin/podman", PODMAN, True)
    store("tags.json", {"alpine": ["3.20", "latest"], "httpd": ["2.4", "latest"]})
    store("machines", [dict(Name="lab", Running=False), dict(Name=MACHINE, Default=True, Running=True)]
          if scene == "main" else [])
    store("default", machine(MACHINE, "running"))
    store("lab", machine("lab", "stopped"))
    store("lab-running", machine("lab", "running"))
    store("lab-stopped", machine("lab", "stopped"))
    store("connections", [dict(Name=name, Default=name == MACHINE,
                               URI="ssh://core@127.0.0.1:55231/run/user/1000/podman/podman.sock")
                          for name in ("lab", MACHINE)])
    images = [dict(Id=ALPINE, Names=["docker.io/library/alpine:3.20"], Size=8192000, CreatedAt="2026-01-01 09:00:00"),
              dict(Id=HTTPD, Names=["docker.io/library/httpd:2.4"], Size=143360000, CreatedAt="2026-01-02 09:00:00")]
    store("images", images)
    store("remaining", images[1:])
    store("renamed", [dict(images[0], Names=["local/preview:latest"]), images[1]])
    store("containers", [dict(Id=JOB, Names=["preview-job"], State="exited", Image=images[0]["Names"][0],
                              ImageID=ALPINE, Mounts=[], Networks=["podman"], Command=["sleep", "30"], Ports=None),
                         dict(Id=WEB, Names=["preview-web"], State="running", Image=images[1]["Names"][0],
                              ImageID=HTTPD, Mounts=[], Networks=["podman"], Command=["httpd-foreground"],
                              Ports=[dict(container_port=80, host_ip="127.0.0.1", host_port=8080, protocol="tcp", range=1)])])
    store("info", [dict(Id=WEB, Name="preview-web", Image=HTTPD,
                        State=dict(Status="running", Running=True, Pid=417, StartedAt="2026-01-01T09:00:00Z",
                                   FinishedAt="0001-01-01T00:00:00Z"), Created="2026-01-01T09:00:00Z",
                        NetworkSettings=dict(Ports={"80/tcp": [dict(HostIp="127.0.0.1", HostPort="8080")]},
                                             Networks=dict(podman=dict(IPAddress="10.88.0.6"))),
                        HostConfig=dict(RestartPolicy=dict(Name="no", MaximumRetryCount=0), NetworkMode="bridge"),
                        Path="httpd-foreground", Args=[], Config=dict(Env=["LANG=C"], Image=images[1]["Names"][0],
                        ExposedPorts={"80/tcp": {}}, WorkingDir="/usr/local/apache2"), Mounts=[])])
    projects = []
    for i, name in enumerate(("Preview", "Tools")):
        path = root / name.lower() / "compose.yaml"
        write(path, "services:\n  web:\n    image: httpd:2.4\n")
        projects.append(dict(id=f"compose-{i}", name=name, flag=name.lower(), paths=[str(path)],
                             comment="Website" if not i else "Worker"))
    write(home / "podman-projects.json", json.dumps(dict(projects=projects, mirrors=[])))
    return root


def absent(name):
    return f'await app.waitUntil(()=>!app.layout("id:{name}"),{{timeout:15000}})\n'


def ready(name):
    return wait(name) + f'await app.waitUntil(()=>!app.accessibility("id:{name}")?.disabled,{{timeout:15000}})\n'


def scroll(name, by):
    return f'await app.scroll("id:{name}",{by})\nawait app.wait(500)\n'


def onboarding(step, shot, root):
    step(wait("podman-missing") + absent("podman-install") + wait("podman-docs") + shot("missing"))
    write(root / "bin/brew", BREW, True)
    step(press("podman-refresh") + wait("podman-install") + shot("brew"))
    # Hold a real refresh open, then check that failing --version cannot trigger installation.
    stub = root / "bin/podman"
    write(stub, "#!/bin/sh\nsleep 2\nexit 71\n", True)
    step(press("podman-refresh") + wait("podman-loading") + shot("refresh-pending")
         + wait("notice-close") + press("notice-close"))
    stub.unlink()
    step(press("podman-refresh") + wait("podman-install") + press("podman-install")
         + wait("podman-install-cancel") + wait("podman-terminal") + shot("install")
         + wait("podman-install-confirm") + shot("install-done") + press("podman-install-confirm")
         + wait("podman-add") + absent("podman-dashboard") + shot("empty"))
    assert (root / "requests").read_text().splitlines().count("brew install --verbose podman") == 1
    step(press("podman-add") + wait("podman-form-name") + shot("machine-add")
         + press("podman-form-confirm") + wait("podman-form-error") + shot("machine-invalid")
         + press("podman-form-cancel") + absent("podman-machine-dialog"))
    assert "machine init" not in (root / "requests").read_text()


def legacy(step, shot):
    step(press("podman-add") + wait("podman-form-name") + shot("machine-legacy"))
    if platform.machine() == "arm64":
        step(scroll("podman-machine-fields", 480) + wait("podman-form-rosetta")
             + 'expect(app.accessibility("id:podman-form-rosetta")?.disabled).toBe(true)\n')
    step(press("podman-form-cancel"))


def machines(step, shot, root):
    step(wait("podman-dashboard") + ready("podman-machine-refresh") + contains("4096 MB") + shot("dashboard")
         + press("podman-row-lab") + absent("podman-dashboard") + shot("stopped")
         + 'await app.hover("id:podman-row-lab")\n' + press("podman-menu-lab")
         + wait("podman-machine-start") + shot("machine-menu") + press("podman-machine-edit")
         + ready("podman-form-confirm") + absent("podman-form-name") + shot("machine-edit"))
    step(press("podman-form-cancel") + press("podman-toggle") + absent("podman-toggle") + shot("starting")
         + wait("podman-dashboard") + ready("podman-machine-refresh") + shot("started")
         + press("podman-toggle") + absent("podman-dashboard") + press("podman-row-" + MACHINE)
         + wait("podman-dashboard") + press("podman-machine-refresh") + SETTLE)
    requests = (root / "requests").read_text()
    assert requests.count("machine start lab") == requests.count("machine stop lab") == 1
    assert "system connection ls --format json" in requests and "--connection lab ps -a --format json" in requests


def compose(step, shot, root):
    step(press("tab-Compose") + wait("podman-compose-install") + shot("compose-missing"))
    write(root / "bin/docker-compose", COMPOSE, True)
    step(press("tab-Dashboard") + wait("podman-dashboard") + press("tab-Compose")
         + wait("podman-compose-toggle-compose-0") + wait("podman-compose-toggle-compose-1") + SETTLE + shot("compose")
         + press("podman-compose-add") + wait("podman-compose-name") + shot("compose-add"))
    step(press("podman-compose-add-path") + wait("podman-compose-move-0")
         + press("podman-compose-remove-path-1") + absent("podman-compose-move-0") + press("podman-compose-cancel"))
    step(scroll("podman-compose-table", 750) + press("podman-compose-menu-compose-0")
         + wait("podman-compose-edit") + shot("compose-menu")
         + press("podman-compose-edit") + wait("podman-compose-name") + shot("compose-edit")
         + press("podman-compose-cancel") + wait("podman-compose-build"))
    requests = (root / "requests").read_text()
    for project in ("tools", "preview"):
        assert f" -p {project} ps --format json" in requests
    assert " down" not in requests


# Original category order, display text and service ID; verify all 26 individual forms.
RECIPES = {
    "webServer": [("Apache HTTP Server", "apache"), ("Caddy", "caddy"), ("Consul", "consul"),
                  ("Nginx", "nginx"), ("Apache Tomcat", "tomcat")],
    "language": [("Bun", "bun"), ("Deno", "deno"), ("Erlang", "erlang"), ("Go (Golang)", "go"),
                 ("Java", "Java"), ("Node.js", "node"), ("PHP", "php"), ("Python", "python"),
                 ("Ruby", "ruby"), ("Rust", "rust")],
    "dataBaseServer": [("MariaDB", "mariadb"), ("MongoDB", "mongodb"), ("MySQL", "mysql"), ("PostgreSQL", "postgres")],
    "cacheAndQueue": [("Memcached", "memcached"), ("RabbitMQ", "rabbitmq"), ("Redis", "redis")],
    "serviceGovernance": [("etcd", "etcd")],
    "emailServer": [("Mailpit", "mailpit")],
    "searchEngine": [("Elasticsearch", "elasticsearch"), ("Meilisearch", "meilisearch")],
}


def align(scroll_id, target):
    return f"""
{{
  const area = "id:{scroll_id}", target = {json.dumps(target)}
  await app.waitFor(target, {{timeout:15000}})
  for(let i=0;i<2;i++) {{
    const dy=app.layout(target).y-app.layout(area).y
    if(Math.abs(dy)<2)break
    await app.scroll(area,Math.round(dy))
    await app.wait(400)
  }}
}}
"""


def builder(step, shot, workflow):
    step(press("podman-compose-build") + wait("compose-builder") + shot("build"))
    for group, recipes in RECIPES.items():
        group_id = "compose-group-" + group
        step(press(group_id) + SETTLE + align("compose-categories", "id:" + group_id)
             + (shot("build-web") if group == "webServer" else ""))
        for name, service in recipes:
            slug = re.sub("[^a-z0-9]+", "-", name.lower()).strip("-")
            print("builder", slug, flush=True)
            target = "id:compose-categories >> label:" + name
            toggle = f"await app.press({json.dumps(target)})\n"
            panel = "compose-form-" + service
            step(align("compose-categories", target) + toggle + wait(panel) + SETTLE
                 + (shot("build-base") if service == "apache" else "")
                 + align("compose-forms", "id:" + panel) + shot("build-" + slug))
            if service == "apache":
                step(scroll("compose-forms", 2000) + press("compose-apache-preview") + wait("compose-yaml")
                     + contains("services:") + shot("yaml") + press("compose-preview-dismiss") + wait(panel))
            step(toggle + absent(panel))
            if workflow:
                break
        if workflow:
            break
        step(scroll("compose-categories", -1200) + press(group_id) + SETTLE)
    step(press("compose-builder-cancel") + wait("podman-compose-add"))


def images(step, shot, root, english):
    menu = "podman-image-menu-" + ALPINE
    other = "podman-image-menu-" + HTTPD
    cancel = "Cancel" if english else "取消"
    accept = "Confirm" if english else "确定"
    step(press("tab-Image") + wait(menu) + wait(other) + shot("images") + press("podman-image-add")
         + wait("podman-image-preset") + shot("image-add") + press("podman-image-preset")
         + wait("podman-image-search") + shot("image-presets") + ESCAPE + press("podman-image-cancel"))
    step(press(menu) + wait("podman-image-removeImage") + shot("image-menu"))
    # Native AlertDialog is answered by the AppKit driver, without a capturable Vue overlay.
    # Assert the dialog in the driver instead of claiming a screenshot of image-delete.
    warning = "Are you sure you want to remove this image?" if english else "确定移除此镜像?"
    step(f'app.onDialog(()=>"{cancel}")\n' + press("podman-image-removeImage")
         + f'await app.waitUntil(()=>JSON.stringify(app.dialogs()).includes({json.dumps(warning)}))\n' + wait(menu))
    assert " rmi " not in (root / "requests").read_text()
    step(f'app.onDialog(()=>"{accept}")\n' + press(menu) + press("podman-image-removeImage")
         + absent(menu) + wait(other) + shot("image-removed"))
    assert f"--connection {MACHINE} rmi -f -- {ALPINE}" in (root / "requests").read_text()
    write(root / "images", json.dumps([dict(Id=ALPINE, Names=["docker.io/library/alpine:3.20"],
          Size=8192000, CreatedAt="2026-01-01 09:00:00"), *json.loads((root / "remaining").read_text())]))
    step(press("podman-machine-refresh") + wait(menu) + press(menu) + press("podman-image-rename")
         + wait("podman-prompt-name") + shot("image-rename")
         + 'await app.clear("id:podman-prompt-name")\nawait app.type("id:podman-prompt-name","local/preview:latest")\n'
         + press("podman-rename-confirm") + wait("podman-task-terminal") + wait("podman-task-cancel")
         + shot("image-tag") + wait("podman-task-confirm") + shot("image-tag-done") + press("podman-task-confirm"))
    requests = (root / "requests").read_text()
    assert requests.index(f"tag {ALPINE} local/preview:latest") < requests.index(f"untag {ALPINE} docker.io/library/alpine:3.20")


def bottom(view, last):
    return f"""
{{
  const area="id:{view}", last="id:{last}"
  const delta=()=>!app.layout(last) ? 300 : app.layout(last).y+app.layout(last).height-app.layout(area).y-app.layout(area).height
  await app.wait(300)
  for(let i=0;i<5 && Math.abs(delta())>4;i++) {{
    await app.scroll(area, Math.min(360, Math.round(delta())))
    await app.wait(600)
  }}
  await app.wait(850)
  if(delta()>5 || delta() < -90) throw Error("Last row outside viewport: "+delta())
}}
"""


def containers(step, shot, root):
    step(press("tab-Container") + wait("podman-container-menu-" + WEB) + wait("podman-container-menu-" + JOB)
         + shot("containers") + press("podman-container-add") + wait("podman-container-name") + shot("container-create")
         + press("podman-container-image-input") + SETTLE + shot("container-images") + ESCAPE)
    step(press("podman-container-ports-add") + press("podman-container-volumes-add") + press("podman-container-env-add")
         + bottom("podman-create-fields", "podman-container-preview") + shot("container-options") + press("podman-container-cancel"))
    step(press("podman-container-menu-" + WEB) + wait("podman-container-stop") + shot("container-menu")
         + press("podman-container-info") + wait("podman-info-scroll") + contains(WEB[:12]) + shot("container-info"))
    step(scroll("podman-info-scroll", 2500) + SETTLE)
    step(bottom("podman-info-scroll", "podman-info-last"))
    step(shot("container-info-end") + press("podman-info-cancel")
         + press("podman-container-menu-" + JOB) + wait("podman-container-start") + shot("container-off-menu") + ESCAPE)
    assert f"--connection {MACHINE} inspect {WEB} --format json" in (root / "requests").read_text()


def run(base, output, language, scene, workflow, section):
    home = base / "app"
    root = fixture(home, scene)
    show_node_navigation(home)
    prefs = home / "module-visibility.json"
    visibility = json.loads(prefs.read_text())
    visibility["showItem"].update(podman=True, node=False)
    prefs.write_text(json.dumps(visibility))
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), CFFIXED_USER_HOME=str(base), FLYENV_PODMAN_FIXTURE=str(root))
    english = language == "en"
    write(home / "settings.json", json.dumps(dict(locale="en" if english else "zh-CN",
          theme="light" if english else "dark", accent="#409eff",
          editorConfig=dict(theme="vs-dark", fontSize=16, lineHeight=2))))

    def shot(state):
        return capture(output, f"{language}-podman-{state}")

    print(language, scene, section, flush=True)
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
        step(f"await app.setViewport({1200 if english else 900},800)\n" + press("nav-podman"))
        if scene == "onboarding":
            onboarding(step, shot, root)
        elif scene == "legacy":
            legacy(step, shot)
        else:
            step(wait("podman-dashboard") + ready("podman-machine-refresh"))
            if section in ("all", "machines", "resources"):
                machines(step, shot, root)
            if section in ("all", "compose", "builder"):
                compose(step, shot, root)
            if section in ("all", "builder"):
                builder(step, shot, workflow)
            if section in ("all", "images", "resources"):
                images(step, shot, root, english)
            if section in ("all", "containers", "resources"):
                containers(step, shot, root)
    print(language, scene, "passed", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--workflow-only", action="store_true", help="Check only Apache in the builder")
    parser.add_argument("--language", choices=["en", "zh"])
    parser.add_argument("--section", choices=["all", "onboarding", "legacy", "machines", "compose",
                                             "builder", "images", "containers", "resources", "main"], default="all")
    args = parser.parse_args()
    args.screenshots_dir.mkdir(exist_ok=True, parents=True)
    scenes = ["onboarding", "legacy", "main"] if args.section == "all" else [
        args.section if args.section in ("onboarding", "legacy") else "main"]
    for locale in ([args.language] if args.language else ["en", "zh"]):
        for scene in scenes:
            with tempfile.TemporaryDirectory(prefix="flyenv-podman-") as tmp:
                run(Path(tmp).resolve(), args.screenshots_dir.resolve(), locale, scene, args.workflow_only,
                    "all" if args.section == "main" else args.section)
