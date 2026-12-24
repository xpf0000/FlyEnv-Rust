"""Tomcat in the Java preset and the Web Server sidebar on macOS."""
import argparse
import json
from pathlib import Path
import tempfile

from native_window import live_window
from node_window import application_environment


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--order-only", action="store_true")
    args = parser.parse_args()
    output = args.screenshots_dir.resolve()
    output.mkdir(parents=True, exist_ok=True)

    def shot(name):
        path = output / f"tomcat-nav-{name}.png"
        return f'await app.wait(400)\nawait app.screenshot({json.dumps(str(path))})\n'

    with tempfile.TemporaryDirectory(prefix="tomcat-preset-") as tmp:
        home = Path(tmp)
        env = application_environment(home, home / "fnm", home / "nvm")
        prefs = home / "module-visibility.json"

        def window():
            return live_window("App.tsx", home, env=env, startup_timeout=900,
                               reject_log=("rebuilt App.tsx", "Rust code changed"))

        inspect = ('const errors=()=>["notice-error","message-error"].map(id=>app.count("id:"+id)?app.accessibility("id:"+id).label:"")\n'
                   'console.log("entry",JSON.stringify(errors()))\n')
        if args.order_only:
            saved = {"onboardingVersion": 1, "showItem": {"tomcat": True}}
        else:
            with window() as step:
                step('await app.waitFor("id:preset-php")\nawait app.press("id:preset-php")\n'
                     'await app.press("id:preset-java")\n'
                     'expect(app.accessibility("id:preset-java").pressed).toBe("true")\n'
                     + shot("java") + 'await app.press("id:onboarding-apply")\n'
                     'await app.waitFor("id:nav-tomcat")\n'
                     'await app.press("id:nav-tomcat")\nawait app.waitFor("id:tab-service")\n'
                     + shot("preset") + inspect)
            saved = json.loads(prefs.read_text())
            assert saved["onboardingVersion"] == 1 and saved["showItem"]["tomcat"]
            saved["showItem"]["tomcat"] = False
            prefs.write_text(json.dumps(saved))
            with window() as step:
                step('await app.waitFor("id:nav-java")\nexpect(app.count("id:nav-tomcat")).toBe(0)\n'
                     'await app.wait(1000)\n' + inspect)
            saved["showItem"]["tomcat"] = True
            prefs.write_text(json.dumps(saved))
            with window() as step:
                step('await app.waitFor("id:nav-tomcat")\nexpect(app.count("id:preset-java")).toBe(0)\n'
                     'await app.press("id:nav-tomcat")\nawait app.waitFor("id:tab-service")\n' + inspect)
        saved["showItem"].update(apache=True, nginx=True, caddy=True, frankenphp=False)
        prefs.write_text(json.dumps(saved))
        with window() as step:
            step('await app.waitFor("id:nav-tomcat")\n'
                 'const errors=()=>["notice-error","message-error"].map(id=>app.count("id:"+id)?app.accessibility("id:"+id).label:"")\n'
                 'console.log("before",JSON.stringify(errors()))\n'
                 'if(app.count("id:notice-error")) await app.press("id:notice-close")\nawait app.press("id:nav-tomcat")\n'
                 'await app.waitFor("id:tab-service")\n'
                 'await app.hover("id:nav-tomcat")\n' + shot("order")
                 + 'console.log("after",JSON.stringify(errors()))\n'
                 + 'expect(app.count("id:notice-error")+app.count("id:message-error")).toBe(0)\n'
                 + 'const positions=["apache","caddy","nginx","tomcat"].map(k=>app.layout("id:nav-"+k).y)\n'
                 'console.log("web order", JSON.stringify(positions))\n'
                 'expect(positions.every((y,i)=>!i||y>positions[i-1])).toBe(true)\n'
                 'await app.waitFor("id:tab-static")\nawait app.press("id:tab-service")\n'
                 'await app.waitFor("text:No Data")\n'
                 'expect(app.count("text:Browse versions")).toBe(0)\n' + shot("empty"))
        print("PASS ordered Web Server entries")


if __name__ == "__main__":
    main()
