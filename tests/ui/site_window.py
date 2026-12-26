"""Native Site tests use private application state and a private legacy root."""
import json
import os

from native_window import root


def show_site_navigation(home, **visible):
    # navigation.ts holds placeholders only. Registered services supply their
    # own identifiers and otherwise push Sites outside the virtualized list.
    show = {json.loads(path.read_text())["module"]: False
            for path in (root / "src/modules").glob("*/contract.json")}
    show.update(apache=False, frankenphp=False, hosts=True)
    show.update(visible)
    (home / "module-visibility.json").write_text(json.dumps(dict(showItem=show, onboardingVersion=1)))


def wait(key):
    return f'await app.waitFor("id:{key}",{{timeout:15000}})\n'


def press(key):
    return wait(key) + f'await app.press("id:{key}")\n'


def prepare(home, base):
    directory = home / "hosts"
    directory.mkdir(parents=True)
    (directory / "initialized").touch()
    show_site_navigation(home)
    # Keep Go and its build cache on the same PATH as the development runner.
    return dict(os.environ, FLYENV_DATA_ROOT=str(base / "legacy"), FNM_DIR=str(base / "fnm"),
                NVM_DIR=str(base / "nvm"))


nav = ('await app.waitFor("id:sidebar")\n'
       'await app.wait(500)\nif (!app.shows("id:nav-hosts")) {await app.scroll("id:sidebar",-6000);await app.wait(750)}\n'
       + press("nav-hosts") + wait("site-add")
       + 'await app.setViewport(1200,800)\nawait app.wait(650)\n'
       'if (app.layout("id:sidebar").width < 100) {await app.press("id:sidebar-fold");await app.wait(450)}\n'
       'expect(app.layout("id:sidebar").width).toBe(280)\n'
       'await app.wait(250)\n')
