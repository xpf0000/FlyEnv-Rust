"""Render Service Governance from the pinned checkout with in-memory service and file data."""
import argparse
import importlib.util
from pathlib import Path
from tempfile import TemporaryDirectory

HERE = Path(__file__).resolve().parent


def replace(text, old, new):
    if text.count(old) != 1:
        raise ValueError(f"Unexpected shared fixture: {old}")
    return text.replace(old, new)


def capture(destination, full, temporal_failure=False):
    spec = importlib.util.spec_from_file_location("composer", HERE / "composer-probe.py")
    composer = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(composer)
    with TemporaryDirectory(prefix="flyenv-governance-renderer-") as directory:
        base = Path(directory)
        for name in ("vite.proof.mjs", "host.cjs", "preload.cjs", "index.html", "service-adapters.mjs",
                     "fixture-adapters.mjs", "ruby-perl-adapters.mjs"):
            (base / name).symlink_to(HERE / name)
        for target, name in (("bun-deno-profiles.mjs", "profiles.mjs"), ("composer-captures.cjs", "captures.cjs")):
            (base / target).symlink_to(HERE / ("governance-" + name))
        # Reuse the isolated Main.vue shell, real Aside template, ASide computed
        # properties and ServiceManager adapter used for the search service pages.
        page = (HERE / "search-page.mjs").read_text()
        page = replace(page, "Elasticsearch,MeiliSearch,OpenSearch,Typesense,ZincSearch",
                       "Consul,Etcd,Rnacos,Temporal,TemporalCli")
        page = replace(page, 'locale === "zh" ? "搜索引擎" : "Search Engine"', 'I18nT("aside.serviceGovernance")')
        page = replace(page, 'window.Server.BrewCellar =', 'window.Server.MacPorts = "/visual/port"\n    window.Server.BrewCellar =')
        (base / "composer-page.mjs").write_text(page)
        boundaries = (HERE / "search-boundaries.mjs").read_text()
        boundaries = replace(boundaries, 'from.includes("/MeiliSearch/") && id === "./setup"',
                             'id === "@/components/Consul/setup"')
        boundaries = replace(boundaries, '/MeiliSearch/Index.vue', '/Consul/Index.vue')
        # The older, service-only fixtures for etcd and Consul stub this tab.
        boundaries = replace(boundaries, 'if (from.includes("/ServiceManager/index.vue")',
                             'if (id === "../VersionManager/index.vue") return resolve("src/render/components/VersionManager/index.vue")\n'
                             '    if (from.includes("/ServiceManager/index.vue")')
        (base / "composer-boundaries.mjs").write_text(boundaries)
        adapters = (HERE / "search-adapters.mjs").read_text()
        adapters = replace(adapters, "versionmanager,meilisearch", "versionmanager,util")
        adapters = replace(adapters, "MeiliSearchSetup", "ConsulSetup")
        adapters = replace(adapters, "app.config.setup.typesenseBrewInitiated = true", "")
        adapters = replace(adapters, "static: profile.static,", "port: profile.port, portFetching: false, static: profile.static,")
        if temporal_failure:
            # The built-in fork catches a failed latest lookup and returns null.
            # Leave the pinned Vue click handler, translations and message intact.
            adapters = replace(adapters, "versionmanager,util", "versionmanager,util,fork")
            adapters = replace(adapters, "export default { send: denied, push: denied, inspect: denied, remove: denied, off: denied }",
                               """window.panelCalls = []
export default {
  send(route, op) {
    if (route !== "app-fork:temporal" || !["uiServerInfo","fetchUiLatest"].includes(op)) return denied()
    window.panelCalls.push(op)
    return { then(done) { done(op, { code:0, data:op === "uiServerInfo" ? {installed:false} : null }) } }
  },
  off() {},
}""")
        start = adapters.index("const root = base")
        end = adapters.index("export const fs =", start)
        (base / "composer-adapters.mjs").write_text(adapters[:start] + "const files = profile.files\n" + adapters[end:])
        renderer = (HERE / "service-renderer.mjs").read_text()
        anchor = 'h(ElAside, { width: "280px", class: compact ? "aside fold" : "aside expanded" })'
        (base / "service-renderer.mjs").write_text('import { SelectedAside } from "@proof/service-page"\n' +
                                                  replace(renderer, anchor, 'h(SelectedAside, { compact })'))
        composer.RESOURCES = base
        mode = "temporal-failure" if temporal_failure else ("full" if full else "quick")
        composer.capture(HERE.parents[3] / "FlyEnv", destination.resolve(), capture_mode=mode)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--full", action="store_true")
    parser.add_argument("--temporal-failure", action="store_true")
    args = parser.parse_args()
    capture(args.screenshots_dir, args.full, args.temporal_failure)
