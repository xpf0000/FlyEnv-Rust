"""Run two real HTTP projects per interpreter in fresh macOS windows with private catalogs."""
import argparse
import json
import os
from pathlib import Path
import runpy
import shutil
import socket
import subprocess
import tempfile
from urllib.parse import quote

from native_window import live_window, root
from node_window import application_environment, show_node_navigation

ui = runpy.run_path(str(Path(__file__).with_name("verify-bun-deno.py")))
wait, press, field, label, action, ready, closed = (
    ui[key] for key in ("wait", "press", "field", "label", "action", "ready", "closed"))
profile = runpy.run_path(str(root / "tests/parity/original-renderer/ruby-perl-probe.py"))["profile"]

RUBY = r"""
require "socket"
require "json"
STDOUT.sync = true
server = TCPServer.new("127.0.0.1", ENV.fetch("PORT").to_i)
puts "Started #{ENV.fetch("TEST_LABEL")}"
data = [Process.pid, RUBY_VERSION, Dir.pwd, ENV.fetch("TEST_LABEL")].to_json
loop do
  client = server.accept
  begin
    next unless client.gets
    client.write "HTTP/1.0 200 OK\r\nContent-Length: #{data.bytesize}\r\n\r\n#{data}"
  ensure
    client.close
  end
end
"""
PERL = r"""
use strict;
use IO::Socket::INET;
use JSON::PP;
use Cwd;
$| = 1;
my $server = IO::Socket::INET->new(LocalAddr=>"127.0.0.1", LocalPort=>$ENV{PORT},
    Proto=>"tcp", Listen=>8, ReuseAddr=>1) or die "$!";
print "Started $ENV{TEST_LABEL}\n";
my $data = encode_json([$$, sprintf("%vd",$^V), getcwd(), $ENV{TEST_LABEL}]);
while (my $client = $server->accept) {
  next unless <$client>;
  print $client "HTTP/1.0 200 OK\r\nContent-Length: ", length($data), "\r\n\r\n$data";
  close $client;
}
"""


def sandbox(base, snapshot):
    home = base / "app"
    home.mkdir(parents=True)
    show_node_navigation(home)
    visible = home / "module-visibility.json"
    prefs = json.loads(visible.read_text())
    prefs["showItem"].update(node=False, ruby=False, perl=False)
    prefs["showItem"][snapshot["module"]] = True
    visible.write_text(json.dumps(prefs))
    managers = base / "managers"
    (managers / "Cellar").mkdir(parents=True)
    (managers / "fixture.json").write_text(json.dumps(snapshot))
    user = base / "user"
    user.mkdir()
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(PATH=str(managers) + os.pathsep + env["PATH"], HOME=str(user), ZDOTDIR=str(user),
               LC_ALL="en_US.UTF-8")
    for manager in ("brew", "port"):
        exe = managers / manager
        shutil.copyfile(root / "tests/fixtures/ruby-perl/manager.py", exe)
        exe.chmod(0o700)
        assert shutil.which(manager, path=env["PATH"]) == str(exe)
    return home, env


def probe_menu(base, gesture, shots):
    """Replay first-row targeting in isolation, without starting any projects."""
    data = profile("ruby")
    home, env = sandbox(base, data)
    for project in data["projects"]:
        directory = base / project["id"]
        directory.mkdir()
        project["path"] = str(directory)
    owner = home / "ruby"
    owner.mkdir()
    (owner / "initialized").touch()
    (owner / "projects.json").write_text(json.dumps(data["projects"]))
    top, other = [p["id"] for p in data["projects"]]
    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(press("nav-ruby") + wait("project-more-" + top))
        steps('await app.scroll("id:project-scroll",58)\nawait app.wait(800)\n'
              + f'await app.{gesture}("id:project-more-{top}")\nawait app.wait(800)\n'
              + f'await app.screenshot({json.dumps(str(shots / ("probe-" + gesture + ".png")))})\n'
              + f'expect(app.count("id:project-remove-{top}")).toBe(1)\n'
              + f'expect(app.count("id:project-remove-{other}")).toBe(0)\n')


def work(base, mod, binaries, shots):
    data = profile(mod)
    home, env = sandbox(base, data)
    name = mod.title()
    owner = home / mod
    doc = owner / "projects.json"
    rows = data["rows"]
    for row, binary in zip(rows, binaries):
        binary = binary.resolve(strict=True)
        row.update(path=str(binary.parent.parent), bin=str(binary))
    if mod == "perl":
        # macOS also exposes a system Perl alongside both versioned MacPorts executables.
        version = subprocess.check_output(["/usr/bin/perl", "-e", 'printf "%vd",$^V'], env=env, text=True)
        rows.append(dict(version=version, path="/usr", bin="/usr/bin/perl", enable=True))
    data["path"] = sorted({str(Path(r["bin"]).parent) for r in rows
                           if str(Path(r["bin"]).parent) in env["PATH"].split(os.pathsep)})
    suffix = "rb" if mod == "ruby" else "pl"
    command = f"exec {mod} server.{suffix}"
    folders = [base / f"{name} project {i+1}" for i in range(2)]
    with socket.socket() as a, socket.socket() as b:
        for sock in (a, b):
            sock.bind(("127.0.0.1", 0))
        ports = [sock.getsockname()[1] for sock in (a, b)]
    projects = []
    for i, folder in enumerate(folders):
        folder.mkdir()
        (folder / ("server." + suffix)).write_text(RUBY if mod == "ruby" else PERL)
        (folder / "fixture.env").write_text(f'PORT={ports[i]}\nTEST_LABEL={mod}-{i}\nHOME="{folder}"\n')

    def shot(state):
        return f'await app.screenshot({json.dumps(str(shots / (mod + "-" + state + ".png")))})\n'

    def response(i):
        info = ready(ports[i])
        assert info[1:] == [rows[i]["version"], str(folders[i]), f"{mod}-{i}"], info
        pid = subprocess.check_output(["/usr/sbin/lsof", "-anP", f"-tiTCP:{ports[i]}", "-sTCP:LISTEN"], text=True)
        assert int(pid.strip()) == info[0]
        print(mod, info[1], ports[i], info[0], flush=True)
        return info

    def toggle(i, start):
        target = "project-run-" + projects[i]["id"]
        steps(action(target, "Start" if start else "Stop") + press(target) + action(target, "Stop" if start else "Start"))
        return response(i) if start else closed(ports[i])

    def menu(running):
        top = projects[1]["id"]
        steps('await app.scroll("id:project-scroll",58)\n'
              + f'await app.press("id:project-more-{top}")\n' + wait("project-remove-" + top)
              + f'expect(app.count("id:project-open-RubyMine-{top}")).toBe({int(mod == "ruby")})\n'
              + f'expect(app.enabled("id:project-terminal-{top}")).toBe({json.dumps(not running)})\n'
              + wait("project-open-Sublime-" + top) + wait("project-sort-" + top)
              + shot("running-menu" if running else "menu")
              + 'await app.keyboard.press("escape")\nawait app.scroll("id:project-scroll",-58)\n')

    enter = press("nav-" + mod) + wait(mod + "-tabs") + wait("project-add")
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as steps:
        checks = ""
        for row in rows:
            key = quote(row["bin"], safe="")
            checks += (wait("select-" + key) + f'expect(app.count("id:select-{key}")).toBe(1)\n'
                       + f'expect(app.count("id:service-start-{key}")).toBe(0)\n'
                       + f'expect(app.accessibility("id:select-{key}").label.includes("{row["version"]}")).toBe(true)\n')
        steps(enter + shot("empty") + press("tab-service") + checks + shot("service")
              + f'await app.hover("id:details-{quote(rows[0]["bin"], safe="")}")\n'
              + wait("command-alias-" + quote(rows[0]["bin"], safe=""))
              + wait("command-path-" + quote(rows[0]["bin"], safe=""))
              + 'await app.wait(450)\n' + shot("service-hover") + press("tab-projects"))
        for i, folder in enumerate(folders):
            row = rows[i]
            option = row["version"] + "-" + row["bin"]
            note = f"Private {name} HTTP {i + 1}"
            steps(press("project-add") + field("project-directory", folder) + field("project-comment", note)
                  + press("project-runtime") + label(option) + f'await app.press({json.dumps("text:" + option)})\n'
                  + field("project-command", command) + 'await app.keyboard.press("tab")\n')
            steps('await app.scroll("id:project-editor-fields",420)\nawait app.wait(300)\n'
                  + field("project-port", ports[i]) + press("project-env-mode-file")
                  + field("project-env-file", "fixture.env") + press("project-save") + label(note))
            entry = json.loads(doc.read_text())[0]
            assert entry["comment"] == note and entry["runCommand"] == command
            assert entry["binBin"] == row["bin"] and entry["binVersion"] == row["version"]
            assert entry["projectPort"] == ports[i] and entry["envVarType"] == "file"
            assert f'#FlyEnv-ID-{entry["id"]}' in (folder / ".flyenv").read_text()
            projects.append(entry)
        data["projects"] = projects[::-1]
        assert json.loads(doc.read_text()) == data["projects"]
        (shots / f"{mod}-profiles.json").write_text(json.dumps(data, indent=2))
        steps(shot("projects"))
        menu(False)
        steps(field("project-search", folders[1]) + wait("project-row-" + projects[1]["id"])
              + f'await app.waitUntil(()=>!app.count("id:project-row-{projects[0]["id"]}"))\n'
              + 'await app.clear("id:project-search")\n')
        first, second = toggle(0, True), toggle(1, True)
        steps('await app.hover("id:project-add")\n' + shot("running"))
        menu(True)
        identifier = projects[0]["id"]
        steps(press("project-logs-" + identifier) + wait("project-log-editor")
              + shot("log") + 'await app.keyboard.press("escape")\n')
        assert f"Started {mod}-0" in (owner / "project-logs" / (identifier + ".out.log")).read_text()
        steps(press("project-restart-" + identifier) + action("project-run-" + identifier, "Stop"))
        new = response(0)
        assert first[0] != new[0] and second == ready(ports[1])
        steps(press("tab-versions") + wait("tab-brew") + wait("tab-port")
              + 'expect(app.count("id:tab-static")).toBe(0)\n')
        for manager in ("brew", "port"):
            steps(("" if manager == "brew" else press("tab-port"))
                  + "".join(wait(f'copy-catalog-{manager}-{quote(pkg["name"], safe="")}-{pkg["version"]}')
                            for pkg in data[manager]) + shot(manager))
        steps(press("tab-service") + press("tab-versions")
              + 'expect(app.accessibility("id:tab-port").selected).toBe(true)\n' + press("tab-projects"))
        calls = (base / "managers/calls").read_text().splitlines()
        if mod == "ruby":
            assert calls.index("brew search -q --formula /^ruby@[0-9.]+$/") < calls.index("brew info --json --formula ruby ruby@3.3")
        else:
            assert not any(line.startswith("brew search ") for line in calls)
            assert "brew info --json --formula perl" in calls
            assert not any(line.startswith("port installed ") for line in calls), calls
            # Perl's original portinfo tests the launcher named by each row.
            steps(press("tab-versions") + press("tab-port") + "".join(
                wait("change-port-" + quote(row["name"], safe="")) +
                'expect(app.count("id:port-installed-' + quote(row["name"], safe="") + '")).toBe(' +
                str(int((Path("/opt/local/bin") / row["name"]).exists())) + ')\n'
                for row in data["port"]) + press("tab-projects"))
        if mod == "ruby":
            assert "port installed " + " ".join(row["name"] for row in data["port"]) in calls, calls
        assert ready(ports[1]) == second
        toggle(1, False)
        assert ready(ports[0]) == new
        steps('app.onDialog(()=>"Confirm")\n' + press("sidebar-exit"), expect_exit=True)
    for port in ports:
        closed(port)
    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(enter + "".join(wait("project-row-" + p["id"]) for p in projects))
        assert json.loads(doc.read_text()) == data["projects"]
        toggle(1, True)
        toggle(1, False)
    for port in ports:
        closed(port)
    print(name, "dual versions, HTTP, logs, private catalogs, exit cleanup and reopen passed", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--ruby", type=Path, nargs=2, default=[Path("/opt/local/bin/ruby3.3"), Path("/usr/bin/ruby")],
                        help="Installed Ruby 3.3.5 and 2.6.10")
    parser.add_argument("--perl", type=Path, nargs=2, default=[Path("/opt/local/bin/perl5.38"), Path("/opt/local/bin/perl5.34")],
                        help="Installed Perl 5.38.4 and 5.34.3")
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--probe-menu", choices=("press", "hover"),
                        help="Check first-row popup ownership without launching a service")
    args = parser.parse_args()
    output = args.screenshots_dir.resolve()
    output.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-ruby-perl-", dir="/tmp") as tmp:
        if args.probe_menu:
            probe_menu(Path(tmp).resolve(), args.probe_menu, output)
        else:
            for module in ("ruby", "perl"):
                work(Path(tmp).resolve() / module, module, getattr(args, module), output)
