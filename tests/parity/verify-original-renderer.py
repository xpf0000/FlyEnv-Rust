"""Render the pinned original FlyEnv components in an isolated, read-only macOS Electron window."""
import argparse
import importlib.util
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]
PIN = "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c"
RESOURCES = Path(__file__).with_name("original-renderer")
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--views", choices=("bun-deno", "qdrant", "rnacos", "consul", "consul-sources", "etcd", "etcd-sources", "nginx", "nginx-window", "settings", "redis", "node-projects", "startup-group", "app-log", "postgresql", "memcached", "elasticsearch", "mailpit", "minio", "mysql-family", "caddy", "apache", "apache-hosts", "frankenphp", "tomcat", "tools", "about", "settings-ui", "settings-base", "helper", "manual-hosts", "port-kill", "windows-env"), default="nginx")
parser.add_argument("--redis-fixtures", type=Path, help="Fixture output of verify-redis-major.py --original-fixtures")
parser.add_argument("--startup-fixture", type=Path, help="Saved native group snapshot to open in the original editor")
parser.add_argument("--node-fixtures", type=Path, help="Directory with wide.json and narrow.json project rows")
parser.add_argument("--mysql-family-fixtures", type=Path, help="Actual MySQL/MariaDB selected rows and config/error/slow snapshots")
parser.add_argument("--postgresql-extension", action="store_true", help="Capture only the stopped 17 pgvector drawer with local Homebrew 17/18 rows")
parser.add_argument("--postgresql-fixtures", type=Path, help="profiles.json and private config/default/log files for 17 and 18")
parser.add_argument("--elasticsearch-fixtures", type=Path, help="Rows and exact private config/log snapshots from verify-elasticsearch.py")
parser.add_argument("--mailpit-fixture", type=Path, help="Two verified installation rows, first currently selected and running")
parser.add_argument("--minio-binaries", type=Path, nargs=2, help="Two local binaries used to get genuine MinIO release identities")
parser.add_argument("--bun-deno-fixtures", type=Path, help="Optional private bun-profiles.json and deno-profiles.json. Defaults to empty projects.")
parser.add_argument("--qdrant-fixtures", type=Path, help="Private qdrant-profiles.json, current and default YAML and both versioned startup logs")
parser.add_argument("--rnacos-fixtures", type=Path, help="Private rnacos-profiles.json, rnacos.env and both versioned startup logs")
parser.add_argument("--consul-fixtures", type=Path, help="Directory with private consul-profiles.json, main/default config and log snapshots")
parser.add_argument("--etcd-fixtures", type=Path, help="Private directory captured by verify-etcd.py")
parser.add_argument("--memcached-fixture",type=Path,help="Actual selected/running Memcached installation row from its AppKit workflow")
parser.add_argument("--apache-host-fixture", type=Path, help="Two site registrations exported by verify-host-sites.py")
parser.add_argument("--frankenphp-fixtures", type=Path, help="Directory containing profiles.json with scanned FrankenPHP rows")
parser.add_argument("--apache-fixtures", type=Path, help="Private Apache window snapshot from verify-apache.py")
parser.add_argument("--app-log-fixtures", type=Path, help="Actual wide and narrow journal snapshots from verify-app-log.py")
parser.add_argument("--original-checkout", type=Path, default=ROOT.parent / "FlyEnv")
parser.add_argument("--screenshots-dir", type=Path, required=True)


def install_rows(tmp):
    spec = importlib.util.spec_from_file_location("static_release", ROOT / "tests/ui/verify-static-release.py")
    release = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(release)
    profile = tmp / "static-profile"
    steps = []
    for version in release.VERSIONS:
        steps.extend([
            f'await app.waitFor("label:Install Nginx-{version}", {{timeout:60000}})',
            f'await app.press("id:package-{version}")',
            f'await app.waitFor("label:Uninstall Nginx-{version}", {{timeout:120000}})',
        ])
    release.run_ui(profile, "\n".join(steps))
    rows = []
    for version in release.VERSIONS:
        directory = profile / "nginx" / "packages" / f"nginx-{version}"
        receipt = json.loads((directory / ".flyenv-install.json").read_text())
        binary = subprocess.run([directory / "sbin/nginx", "-v"], check=True, capture_output=True)
        assert f"nginx/{version}" in (binary.stdout + binary.stderr).decode()
        assert receipt["version"] == version and len(receipt["sha256"]) == 64
        rows.append({"name": "Nginx-" + version, "version": version, "url": receipt["url"],
                     "installed": True, "downing": False})
        print(f'{version} {receipt["sha256"]}', flush=True)
    (tmp / "static-rows.json").write_text(json.dumps(rows))


def run(original, output, views, redis_fixtures, node_fixtures, startup_fixture=None,
        app_log_fixtures=None, postgresql_fixtures=None, memcached_fixture=None, mysql_family_fixtures=None, apache_fixtures=None, apache_host_fixture=None, frankenphp_fixtures=None, mailpit_fixture=None, elasticsearch_fixtures=None, minio_binaries=None, etcd_fixtures=None, consul_fixtures=None, rnacos_fixtures=None, qdrant_fixtures=None, bun_deno_fixtures=None, postgresql_extension=False):
    output.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-original-renderer-") as workspace:
        tmp = Path(workspace)
        archive = subprocess.run(["git", "-C", original, "archive", PIN, "src", "package.json",
                                  "postcss.config.mjs", "tailwind.config.ts"], check=True, capture_output=True)
        subprocess.run(["tar", "-xf", "-", "-C", tmp], input=archive.stdout, check=True)
        subprocess.run(["cp", "-cR", original / "node_modules", tmp / "node_modules"], check=True)
        for resource in RESOURCES.iterdir():
            if resource.is_file():
                shutil.copy(resource, tmp / resource.name)
        template = (ROOT / "crates/modules/nginx/src/nginx.conf").read_text()
        (tmp / "default.conf").write_text(template)
        (tmp / "sample.conf").write_text(template.replace("    keepalive_timeout 60;", "\n".join([
            "    keepalive_timeout 600;", "    gzip on;", "    client_max_body_size 500m;",
            "    server_names_hash_bucket_size 128;", "    server_names_hash_max_size 512;",
        ])))
        (tmp / "error.log").write_text(
            "2026/12/11 10:00:00 [warn] 123#0: fixture-log\n"
            + "2026/12/11 10:00:01 [error] fixture: 測試 " + " repeated" * 30 + "\n")
        if views == "nginx":
            install_rows(tmp)
        elif views == "redis":
            if redis_fixtures is None:
                parser.error("--views redis requires --redis-fixtures")
            for major in (7, 8):
                for suffix in (".conf", "-default.conf", ".log"):
                    name = f"redis-{major}{suffix}"
                    shutil.copyfile(redis_fixtures / name, tmp / name)
            (tmp / "static-rows.json").write_text("[]")
        elif views == "apache-hosts":
            if apache_host_fixture is None:
                parser.error("--views apache-hosts requires --apache-host-fixture")
            shutil.copyfile(apache_host_fixture, tmp / "host-rows.json")
            (tmp / "static-rows.json").write_text("[]")
            index = tmp / "index.html"
            index.write_text(index.read_text().replace("/renderer.mjs", "/apache-hosts-renderer.mjs"))
        elif views == "elasticsearch":
            if not elasticsearch_fixtures:
                parser.error("--views elasticsearch requires --elasticsearch-fixtures")
            shutil.copyfile(elasticsearch_fixtures / "rows.json", tmp / "elasticsearch-rows.json")
            for i in range(2):
                for file in ("elasticsearch.yml", "jvm.options", "log4j2.properties", "elasticsearch.log"):
                    name=f"{i}-{file}"
                    shutil.copyfile(elasticsearch_fixtures/name,tmp/name)
            index=tmp/"index.html"
            index.write_text(index.read_text().replace("/renderer.mjs","/elasticsearch-renderer.mjs"))
        elif views == "mailpit":
            if mailpit_fixture is None:
                parser.error("--views mailpit requires --mailpit-fixture")
            shutil.copyfile(mailpit_fixture, tmp / "mailpit-rows.json")
            index = tmp / "index.html"
            index.write_text(index.read_text().replace("/renderer.mjs", "/mailpit-renderer.mjs"))
        elif views == "minio":
            if not minio_binaries:
                parser.error("--views minio requires --minio-binaries")
            rows = []
            for binary in minio_binaries:
                banner = subprocess.check_output([binary.resolve(strict=True), "--version"],
                    env={"HOME": str(tmp), "PATH": "/usr/bin:/bin"}, text=True, timeout=8)
                release = re.search(r"(?m)^minio version (RELEASE\.\S+)", banner)[1]
                directory = "/visual-fixture/packages/" + release
                rows.append({"version": release, "path": directory, "bin": directory + "/minio", "enable": True})
            assert len({row["version"] for row in rows}) == 2
            rows.sort(key=lambda row: row["version"], reverse=True)
            (tmp / "minio-rows.json").write_text(json.dumps(rows))
            (tmp / "minio.conf").write_text('MINIO_CONSOLE_ADDRESS="127.0.0.1:62826"\n')
            index = tmp / "index.html"
            index.write_text(index.read_text().replace("/renderer.mjs", "/minio-renderer.mjs"))
        elif views == "bun-deno":
            snapshots = {}
            for module, versions in (("bun", ["1.3.14", "1.2.23"]), ("deno", ["2.9.9", "2.4.5"])):
                if bun_deno_fixtures:
                    profile = json.loads((bun_deno_fixtures / f"{module}-profiles.json").read_text())
                else:
                    profile = {"rows": []}
                    for version in versions:
                        directory = f"/private/tmp/runtime-visual/versions/{module}/{version}"
                        profile["rows"].append({"version": version, "path": directory, "bin": f"{directory}/{module}", "enable": True})
                profile["module"] = module
                profile.setdefault("projects", [])
                profile.setdefault("path", [])
                profile.setdefault("staticInstalled", [])
                if module == "deno":
                    profile.setdefault("brewVersion", "2.9.9")
                snapshots[module] = profile
            (tmp / "bun-deno-snapshots.json").write_text(json.dumps(snapshots))
            index = tmp / "index.html"
            index.write_text(index.read_text().replace("/renderer.mjs", "/service-renderer.mjs"))
        elif views == "qdrant":
            if not qdrant_fixtures:
                parser.error("--views qdrant requires --qdrant-fixtures")
            profiles = json.loads((qdrant_fixtures / "qdrant-profiles.json").read_text())
            profiles["module"] = "qdrant"
            profiles.setdefault("path", [])
            profiles.setdefault("baseDir", "/service-proof")
            profiles.setdefault("staticInstalled", [])
            selected = profiles.setdefault("selected", 0)
            if type(selected) is not int or not 0 <= selected < len(profiles["rows"]):
                parser.error("Invalid selected Qdrant row")
            version = profiles["rows"][selected]["version"]
            if not re.fullmatch(r"[0-9]+(?:\.[0-9]+){1,4}", version):
                parser.error("Invalid Qdrant version")
            for name in ("config.yaml", "config.default.yaml", f"qdrant-{version}-start-out.log", f"qdrant-{version}-start-error.log"):
                shutil.copyfile(qdrant_fixtures / name, tmp / name)
            (tmp / "qdrant-profiles.json").write_text(json.dumps(profiles))
            index = tmp / "index.html"
            index.write_text(index.read_text().replace("/renderer.mjs", "/service-renderer.mjs"))
        elif views == "rnacos":
            if not rnacos_fixtures:
                parser.error("--views rnacos requires --rnacos-fixtures")
            profiles = json.loads((rnacos_fixtures / "rnacos-profiles.json").read_text())
            profiles["module"] = "rnacos"
            profiles.setdefault("path", [])
            profiles.setdefault("baseDir", "/service-proof")
            version = profiles["rows"][0]["version"]
            if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", version):
                parser.error("Invalid R-Nacos version")
            for name in ("rnacos.env", f"rnacos-{version}-start-out.log", f"rnacos-{version}-start-error.log"):
                shutil.copyfile(rnacos_fixtures / name, tmp / name)
            if (rnacos_fixtures / "rnacos.conf").is_file():
                shutil.copyfile(rnacos_fixtures / "rnacos.conf", tmp / "rnacos.conf")
            (tmp / "rnacos.default").write_bytes(subprocess.check_output(
                ["git", "-C", original, "show", PIN + ":static/tmpl/rnacos.env"]))
            (tmp / "rnacos-profiles.json").write_text(json.dumps(profiles))
            index = tmp / "index.html"
            index.write_text(index.read_text().replace("/renderer.mjs", "/service-renderer.mjs"))
        elif views == "consul":
            if not consul_fixtures:
                parser.error("--views consul requires --consul-fixtures")
            profiles = json.loads((consul_fixtures / "consul-profiles.json").read_text())
            profiles["module"] = "consul"
            profiles.setdefault("path", [])
            profiles.setdefault("baseDir", "/service-proof")
            major = profiles["rows"][0]["version"].split(".")[0]
            if not re.fullmatch("[0-9]+", major):
                parser.error("Invalid Consul major")
            for name in (f"consul-{major}.json", f"consul-{major}.default", "consul.log"):
                shutil.copyfile(consul_fixtures / name, tmp / name)
            (tmp / "consul-profiles.json").write_text(json.dumps(profiles))
            index = tmp / "index.html"
            index.write_text(index.read_text().replace("/renderer.mjs", "/service-renderer.mjs"))
        elif views in ("consul-sources", "etcd-sources"):
            index = tmp / "index.html"
            index.write_text(index.read_text().replace("/renderer.mjs", "/service-renderer.mjs"))
        elif views == "etcd":
            if not etcd_fixtures:
                parser.error("--views etcd requires --etcd-fixtures")
            for source in etcd_fixtures.iterdir():
                if source.is_file() and (source.name in {"etcd-profiles.json", "etcd.yaml", "etcd.yaml.default"} or
                                         source.name.startswith("etcd-") and source.suffix == ".log"):
                    shutil.copyfile(source, tmp / source.name)
            (tmp / "static-rows.json").write_text("[]")
            index = tmp / "index.html"
            index.write_text(index.read_text().replace("/renderer.mjs", "/service-renderer.mjs"))
        elif views == "memcached":
            if memcached_fixture is None:
                parser.error("--views memcached requires --memcached-fixture")
            shutil.copyfile(memcached_fixture, tmp / "memcached-row.json")
            (tmp / "static-rows.json").write_text("[]")
            index = tmp / "index.html"
            index.write_text(index.read_text().replace("/renderer.mjs", "/memcached-renderer.mjs"))
        elif views == "mysql-family":
            if mysql_family_fixtures is None:
                parser.error("--views mysql-family requires --mysql-family-fixtures")
            profiles = json.loads((mysql_family_fixtures / "profiles.json").read_text())
            for family in ("mysql", "mariadb"):
                for row in profiles[family]["rows"]:
                    series = row["series"]
                    if len(series.split(".")) != 2 or not all(x.isascii() and x.isdigit() for x in series.split(".")):
                        raise ValueError("Unexpected SQL series")
                    for suffix in ("config", "error-log", "slow-log"):
                        name = f"{family}-{series}-{suffix}.txt"
                        shutil.copyfile(mysql_family_fixtures / name, tmp / name)
            (tmp / "mysql-family-profiles.json").write_text(json.dumps(profiles))
            index = tmp / "index.html"
            index.write_text(index.read_text().replace("/renderer.mjs", "/mysql-family-renderer.mjs"))
        elif views in ("port-kill","windows-env"):
            index = tmp / "index.html"
            index.write_text(index.read_text().replace("/renderer.mjs", "/tools-renderer.mjs"))
            renderer = tmp / "tools-renderer.mjs"
            renderer.write_text(renderer.read_text().replace("isMacOS:true,isWindows:false",
                "isMacOS:query.get('os')==='macos',isWindows:query.get('os')==='windows',isLinux:query.get('os')==='linux'"))
        elif views in ("tools", "about", "settings-ui", "settings-base", "helper", "manual-hosts"):
            if views == "settings-base":
                # Keep the production template including the Settings entry. No service probes or startup jobs.
                aside = tmp / "src/render/components/Aside/Index.vue"
                aside.write_text(aside.read_text().split("<script")[0] + """
<script lang="ts" setup>
import {AppStore, I18nT} from "@/store/app"
import {computed} from "vue"
const appStore = AppStore(), allModule = [], expandEnable = innerWidth >= 960
const topToolStyle = null, groupTooltip = "", groupClass = ""
const currentPage = computed(() => appStore.currentPage)
const nav = path => {appStore.currentPage = path}
const sidebarTooltipVisible = false, sidebarTooltipText = "", sidebarTooltipRef = null
const onMenuMouseOver = () => {}, onMenuMouseLeave = () => {}
</script>""")
            index = tmp / "index.html"
            index.write_text(index.read_text().replace("/renderer.mjs", f"/{views}-renderer.mjs"))
        elif views in ("frankenphp", "tomcat"):
            if views == "tomcat":
                component = "Tomcat"
                rows = []
                for version in ["10.1.63", "9.0.120"]:
                    path = f"/private/tmp/tomcat-proof/apache-tomcat-{version}/bin"
                    # Fn.fetchPathByBin strips bin for the row, while the PATH lookup uses bin.
                    rows.append(dict(path=str(Path(path).parent), bin=path + "/startup.sh", enable=True, version=version))
                fixture = dict(module=views, rows=rows, path=[str(Path(row["bin"]).parent) for row in rows])
                (tmp / "tomcat-profiles.json").write_text(json.dumps(fixture))
            else:
                component = "FrankenPHP"
                if frankenphp_fixtures is None:
                    parser.error("--views frankenphp requires --frankenphp-fixtures")
                shutil.copyfile(frankenphp_fixtures / "profiles.json", tmp / "frankenphp-profiles.json")
            index = tmp / "index.html"
            index.write_text(index.read_text().replace("/renderer.mjs", "/service-renderer.mjs"))
            renderer = tmp / "service-renderer.mjs"
            source = f'import ServiceAside from "./src/render/components/{component}/aside.vue"\n' + renderer.read_text()
            renderer.write_text(source.replace('class: compact ? "aside fold" : "aside expanded" })',
                'class: compact ? "aside fold" : "aside expanded" }, () => h("div", {class:"aside-inner"}, '
                '[h("ul", {class:"menu top-menu"}, [h(ServiceAside)])]))'))
        elif views == "nginx-window":
            binary = Path(shutil.which("nginx")).resolve()
            version = subprocess.check_output([binary, "-v"], stderr=subprocess.STDOUT, text=True).strip().split("/")[-1]
            row = dict(bin=str(binary), path=str(binary.parent), enable=True, version=version)
            (tmp / "nginx-window-profiles.json").write_text(json.dumps(dict(module="nginx", rows=[row], path=[str(binary.parent)])))
            index = tmp / "index.html"
            index.write_text(index.read_text().replace("/renderer.mjs", "/service-renderer.mjs"))
            renderer = tmp / "service-renderer.mjs"
            source = 'import NginxAside from "./src/render/components/Nginx/aside.vue"\n' + renderer.read_text()
            renderer.write_text(source.replace('class: compact ? "aside fold" : "aside expanded" })',
                'class: compact ? "aside fold" : "aside expanded" }, () => h("div", {class:"aside-inner"}, '
                '[h("ul", {class:"menu top-menu"}, [h(NginxAside)])]))'))
        elif views == "caddy":
            bins = sorted([Path("/opt/homebrew/bin/caddy").resolve(),
                           Path.home() / "Library/PhpWebStudy/env/caddy/caddy"],
                          key=lambda p: tuple(map(int, subprocess.check_output([p, "version"], text=True).split()[0][1:].split("."))), reverse=True)
            rows = [dict(bin=str(p), path=str(p.parent), enable=True,
                         version=subprocess.check_output([p, "version"], text=True).split()[0][1:]) for p in bins]
            (tmp / "caddy-profiles.json").write_text(json.dumps(dict(module="caddy", rows=rows, path=[str(p.parent) for p in bins])))
            (tmp / "Caddyfile").write_text("http://127.0.0.1:18180 {\n    respond Caddy\n}\n")
            (tmp / "caddy.log").write_text("Caddy access log\n")
            index = tmp / "index.html"
            index.write_text(index.read_text().replace("/renderer.mjs", "/service-renderer.mjs"))
            renderer = tmp / "service-renderer.mjs"
            source = 'import CaddyAside from "./src/render/components/Caddy/aside.vue"\n' + renderer.read_text()
            renderer.write_text(source.replace('class: compact ? "aside fold" : "aside expanded" })',
                'class: compact ? "aside fold" : "aside expanded" }, () => h("div", {class:"aside-inner"}, '
                '[h("ul", {class:"menu top-menu"}, [h(CaddyAside)])]))'))
        elif views == "apache":
            if apache_fixtures is None:
                parser.error("--views apache requires --apache-fixtures")
            shutil.copyfile(apache_fixtures / "profiles.json", tmp / "apache-profiles.json")
            for name in ("apache-0.conf", "apache-1.conf", "apache-error.log", "apache-access.log"):
                shutil.copyfile(apache_fixtures / name, tmp / name)
            index = tmp / "index.html"
            index.write_text(index.read_text().replace("/renderer.mjs", "/service-renderer.mjs"))
            renderer = tmp / "service-renderer.mjs"
            source = 'import ApacheAside from "./src/render/components/Apache/aside.vue"\n' + renderer.read_text()
            renderer.write_text(source.replace('class: compact ? "aside fold" : "aside expanded" })',
                'class: compact ? "aside fold" : "aside expanded" }, () => h("div", {class:"aside-inner"}, '
                '[h("ul", {class:"menu top-menu"}, [h(ApacheAside)])]))'))
        elif views == "postgresql" and postgresql_extension:
            base = "/visual-fixture/postgresql"
            rows = []
            for major in (18, 17):
                binary = Path(f"/opt/homebrew/opt/postgresql@{major}/bin/pg_ctl").resolve(strict=True)
                version = subprocess.check_output([binary, "--version"], text=True).split()[2]
                assert version.startswith(f"{major}.")
                rows.append(dict(version=version, bin=str(binary), path=str(binary.parent.parent) + "/",
                                 directory=f"{base}/postgresql{major}"))
            (tmp / "postgresql-profiles.json").write_text(json.dumps(dict(base=base, rows=rows, extension=True)))
            # Keep the original extension menu and drawer. Replace only app creation and terminal access.
            vite = tmp / "vite.proof.mjs"
            vite.write_text(vite.read_text().replace(
                'find: "@/components/ServiceManager/Pgsql/extension.vue",',
                r'find: /^@\/(?:core\/VueExtend|util\/XTerm)$/,'
            ).replace('replacement: resolve("fixture-adapters.mjs"),',
                      'replacement: resolve("postgresql-files.mjs"),'))
            index = tmp / "index.html"
            index.write_text(index.read_text().replace("/renderer.mjs", "/postgresql-renderer.mjs"))
        elif views == "postgresql":
            if postgresql_fixtures is None:
                parser.error("--views postgresql requires --postgresql-fixtures")
            shutil.copyfile(postgresql_fixtures / "profiles.json", tmp / "postgresql-profiles.json")
            for major in (17, 18):
                for suffix in ("conf", "default.conf", "log"):
                    name = f"postgresql-{major}.{suffix}"
                    shutil.copyfile(postgresql_fixtures / name, tmp / name)
            index = tmp / "index.html"
            index.write_text(index.read_text().replace("/renderer.mjs", "/postgresql-renderer.mjs"))
        elif views == "app-log":
            if app_log_fixtures is None:
                parser.error("--views app-log requires --app-log-fixtures")
            for size in ("wide", "narrow"):
                name = "app-log-" + size + ".log"
                shutil.copyfile(app_log_fixtures / name, tmp / name)
            index = tmp / "index.html"
            index.write_text(index.read_text().replace("/renderer.mjs", "/app-log-renderer.mjs"))
        elif views == "startup-group":
            if startup_fixture is None:
                parser.error("--views startup-group requires --startup-fixture")
            shutil.copyfile(startup_fixture, tmp / "startup-fixture.json")
            index=tmp / "index.html"
            index.write_text(index.read_text().replace("/renderer.mjs","/startup-renderer.mjs"))
        elif views == "node-projects":
            if node_fixtures is None:
                parser.error("--views node-projects requires --node-fixtures")
            rows = {size: json.loads((node_fixtures / f"{size}.json").read_text()) for size in ("wide", "narrow")}
            (tmp / "project-rows.json").write_text(json.dumps(rows))
            index = tmp / "index.html"
            index.write_text(index.read_text().replace("/renderer.mjs", "/project-renderer.mjs"))
        else:
            index = tmp / "index.html"
            index.write_text(index.read_text().replace("/renderer.mjs", "/settings-renderer.mjs"))
        electron = tmp / "node_modules/electron/dist/Electron.app/Contents/MacOS/Electron"
        owner = tmp / "sandbox-home"
        (owner / "tmp").mkdir(parents=True)
        env = {"FLYENV_CAPTURE_VIEWS": views, "TMPDIR": str(owner / "tmp") + "/", "CFFIXED_USER_HOME": str(owner), "PATH": "/usr/bin:/bin"}
        if views == "tomcat" and os.environ.get("FLYENV_TOMCAT_NAVIGATION") == "1":
            env["FLYENV_TOMCAT_NAVIGATION"] = "1"
        subprocess.run([electron, "vite.proof.mjs"], cwd=tmp, check=True,
                       env={**env, "ELECTRON_RUN_AS_NODE": "1"})
        result = subprocess.run([electron, f"--user-data-dir={owner / 'userData'}",
                                 "--disable-background-networking", "--no-first-run", "host.cjs"],
                                cwd=tmp, env=env, stdout=subprocess.PIPE, text=True, timeout=180)
        if result.returncode:
            print(result.stdout, end="", flush=True)
            result.check_returncode()
        (output / ("renderer.log" if views == "nginx" else f"{views}-renderer.log")).write_text(result.stdout)
        for capture in tmp.glob("original-*.png"):
            shutil.copy(capture, output / capture.name)
        print(result.stdout, end="")


if __name__ == "__main__":
    args = parser.parse_args()
    run(args.original_checkout.resolve(), args.screenshots_dir.resolve(), args.views,
        args.redis_fixtures, args.node_fixtures, args.startup_fixture, args.app_log_fixtures,
        args.postgresql_fixtures, args.memcached_fixture, args.mysql_family_fixtures, args.apache_fixtures, args.apache_host_fixture, args.frankenphp_fixtures, args.mailpit_fixture, args.elasticsearch_fixtures, args.minio_binaries, args.etcd_fixtures, args.consul_fixtures, args.rnacos_fixtures, args.qdrant_fixtures, args.bun_deno_fixtures, args.postgresql_extension)
