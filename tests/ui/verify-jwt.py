"""AppKit, production Tools route, isolated preferences, independent compact JWS vectors."""
import argparse
import base64
import hmac
import json
from pathlib import Path
import tempfile

from native_window import live_window, root
from node_window import application_environment

out = root / "docs/v1/evidence/macos/jwt-encoder-decoder"
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("cases", nargs="*")
cases = parser.parse_args().cases or ["wide", "narrow", "encode", "decode", "session", "order", "padding"]


def b64(data):
    return base64.urlsafe_b64encode(data).decode().rstrip("=")


def token(header, payload, secret="your-256-bit-secret", alg="HS256"):
    body = b64(header.encode()) + "." + b64(payload.encode())
    return body + "." + ("" if alg == "none" else b64(hmac.digest(secret.encode(), body.encode(), "sha" + alg[2:])))


default = token('{"alg":"HS256","typ":"JWT"}', '{"sub":"1234567890","name":"FlyEnv","iat":1516239022}')


def edit(field, value):
    return f'await app.clear("id:{field}")\nawait app.paste("id:{field}",{{text:{json.dumps(value)}}})\n'


def check(field, value):
    return f'await app.waitUntil(()=>app.value("id:{field}")==={json.dumps(value)})\n'


def run(width, selected):
    narrow = width == 800
    with tempfile.TemporaryDirectory(prefix="flyenv-jwt-") as directory:
        base = Path(directory).resolve()
        home = base / "data"
        home.mkdir()
        entries = json.loads((root / "docs/v1/INVENTORY.json").read_text())["entries"]
        visible = {item["id"][7:]: False for item in entries if item["id"].startswith("module.")}
        visible["tools"] = True
        (home / "module-visibility.json").write_text(json.dumps({"showItem": visible, "onboardingVersion": 1}))
        (home / "settings.json").write_text(json.dumps({
            "locale": "zh-CN" if narrow else "en", "theme": "dark" if narrow else "light", "accent": "#409eff",
        }))
        env = application_environment(base, base / "fnm", base / "nvm")
        with live_window("App.tsx", home, env=env, startup_timeout=900,
                         reject_log=("rebuilt App.tsx", "reloading", "connected, build 2", "jwt-local-fixture")) as step:
            def shot(name):
                step(f'await app.wait(200)\nawait app.screenshot("{out}/app-{width}-{name}.png")')

            step(f'await app.setViewport({width},800)\nawait app.waitFor("id:nav-tools")\nawait app.press("id:nav-tools")\n'
                 'await app.waitFor("id:tools-search")\n' +
                 ('await app.type("id:tools-search","JWT")\nawait app.press("id:tools-open-jwt-encoder-decoder")\n' if narrow else
                  'await app.press("id:tools-aside-jwt-encoder-decoder")\n') +
                 'await app.waitFor("id:jwt-output")\nawait app.waitFor("text:Signature verified")\n')
            if "padding" in selected:
                step(edit("jwt-input", "e30 .e30 .") + check("jwt-read-header", "{}") +
                     check("jwt-read-payload", "{}") + 'await app.waitFor("text:Signature invalid")\n'
                     'await app.press("id:decode-algorithm")\nawait app.press("role:option[none]")\n'
                     'await app.waitFor("text:Signature verified")\n' +
                     edit("jwt-input", "e30 .YQ= .") + 'await app.waitFor("id:decode-error")\n' +
                     check("jwt-read-header", "") + edit("jwt-input", default) +
                     'await app.waitFor("text:Signature verified")')
                print("padding passed", flush=True)
            if "order" in selected:
                step('await app.waitFor("id:tools-aside-TokenGenerator")\n'
                     'const jwt=app.layout("id:tools-aside-jwt-encoder-decoder")\n'
                     'const other=app.layout("id:tools-aside-TokenGenerator")\n'
                     'console.log("Crypto",other,jwt)\nexpect(jwt.y>other.y).toBe(true)\n'
                     'await app.press("id:encode-algorithm")\nawait app.keyboard.press("escape")\n'
                     'expect(app.shows("role:option[HS512]")).toBe(false)\n' + check("jwt-output", default))
                shot("default")
            if "wide" in selected or "narrow" in selected:
                step(check("jwt-output", default) + check("jwt-input", default) +
                     'console.log("geometry", ...["Encode","Decode","header","payload","output","input","read-header","read-payload","transfer"].map(x=>app.layout("id:jwt-"+x)))\n'
                     f'expect(app.texts()).toContain("{"JWT 编码/解码" if narrow else "JWT Encode/Decode"}")\n'
                     f'expect(app.layout("id:jwt-Encode").y===app.layout("id:jwt-Decode").y).toBe({str(not narrow).lower()})')
                shot("default")
                step('await app.scroll("id:jwt-scroll",2500)\nawait app.wait(300)\nconsole.log("bottom",app.layout("id:jwt-read-payload"))')
                shot("bottom")
                step('await app.scroll("id:jwt-scroll",-2500)\nawait app.wait(300)')
                if not narrow:
                    step(edit("jwt-input", "bad") + 'await app.waitFor("id:decode-error")\n' +
                         check("jwt-read-header", "") + check("jwt-read-payload", ""))
                    shot("bad")
                print("layout", width, "passed", flush=True)
            if "session" in selected:
                step('await app.press("id:tools-favorite")\nawait app.waitFor("id:tools-aside-favorite-jwt-encoder-decoder")\n'
                     'await app.press("id:encode-clear")\nawait app.compose("id:encode-secret","fei")\n' +
                     check("encode-secret", "fei") + 'await app.compose("id:encode-secret","")\n'
                     'await app.type("id:encode-secret","jwt-local-fixture")\n'
                     'await app.press("id:tools-home")\nawait app.type("id:tools-search","jwt")\n'
                     'await app.press("id:tools-open-jwt-encoder-decoder")\n' + check("encode-secret", "jwt-local-fixture"))
                step('await app.drag("id:jwt-header-resize",{y:42})\n'
                     'console.log("resized",app.layout("id:jwt-header"))\n'
                     'expect(app.layout("id:jwt-header").height>135).toBe(true)\n'
                     'await app.type("id:jwt-read-header","")\nawait app.keyboard.press("mod+a")\n'
                     'await app.keyboard.press("backspace")\nexpect(app.value("id:jwt-read-header").includes("HS256")).toBe(true)')
                assert any("jwt-encoder-decoder" in p.read_text() for p in home.rglob("*.json"))
                print("session passed", flush=True)
            if "encode" in selected:
                step('await app.press("id:encode-clear")\n' + edit("jwt-header", '{ "kid":1, "typ":"", "alg":"old" }') +
                     edit("jwt-payload", '{ "name" : "中文🙂" }') +
                     check("jwt-header", '{ "kid":1, "typ":"", "alg":"old" }'))
                for alg in ["HS384", "HS512", "none", "HS256"]:
                    header = '{"kid":1,"typ":"JWT","alg":"' + alg + '"}'
                    expected = token(header, '{"name":"中文🙂"}', "", alg)
                    step(f'await app.press("id:encode-algorithm")\nawait app.press("role:option[{alg}]")\n'
                         + check("jwt-output", expected) + check("jwt-header", json.dumps(json.loads(header), indent=2)))
                    print(alg, "compact vector passed", flush=True)
                step(edit("jwt-payload", "[]") + 'await app.waitFor("text:Invalid JSON object")\n' +
                     check("jwt-output", expected) + 'await app.press("id:encode-error-close")\n' +
                     edit("jwt-payload", "null") + 'expect(app.shows("id:encode-error")).toBe(false)\n'
                     'await app.type("id:encode-secret","jwt-local-fixture")\n'
                     'await app.scroll("id:jwt-scroll",800)\nawait app.wait(300)\nawait app.press("id:jwt-transfer")\n'
                     'await app.waitFor("text:Signature invalid")\n' + check("jwt-input", expected) +
                     check("decode-secret", "jwt-local-fixture") + check("jwt-read-payload", '{\n  "name": "中文🙂"\n}'))
                step(edit("jwt-payload", "{}") + 'await app.press("id:jwt-transfer")\n'
                     + check("jwt-input", token(header, "{}", "jwt-local-fixture")) +
                     'await app.waitFor("text:Signature verified")\n' + edit("jwt-header", "{") +
                     'await app.waitFor("id:encode-error")\nawait app.press("id:encode-algorithm")\n'
                     'await app.press("role:option[none]")\n' + check("jwt-header", "{") +
                     edit("jwt-header", "{}") + check("jwt-output", token('{"alg":"none","typ":"JWT"}', "{}", "", "none")))
                print("encode passed", flush=True)
            if "decode" in selected:
                raw = token('{ "alg": "HS384" }', '{ "exp": 1 }', alg="HS384")
                step(edit("decode-secret", "your-256-bit-secret") + edit("jwt-input", "  " + raw + "  ") +
                     check("jwt-read-payload", '{\n  "exp": 1\n}') + 'await app.waitFor("text:Signature verified")\n'
                     'await app.press("id:decode-algorithm")\nawait app.press("role:option[none]")\n'
                     'await app.waitFor("text:HS384")\nawait app.press("id:decode-clear")\n'
                     'await app.waitFor("text:Signature invalid")\n' + check("jwt-read-payload", '{\n  "exp": 1\n}') +
                     'await app.press("id:decode-status-close")\n' + edit("decode-secret", "your-256-bit-secret") +
                     'await app.wait(150)\nexpect(app.shows("id:decode-status")).toBe(false)')
                step(edit("jwt-input", "bad") + 'await app.waitFor("id:decode-error")\nawait app.press("id:decode-error-close")\n' +
                     edit("jwt-input", "a.b.c") + 'await app.wait(150)\nexpect(app.shows("id:decode-error")).toBe(false)\n' +
                     edit("jwt-input", default) + 'await app.waitFor("text:Signature verified")')
                for bad in [token('{"alg":"RS256"}', '{}'), '%.e30.', 'e30.W10.', 'a.b.c.d', '']:
                    step(edit("jwt-input", bad) + 'await app.waitFor("id:decode-error")\n' +
                         check("jwt-read-header", "") + check("jwt-read-payload", "") +
                         ('await app.waitFor("text:RS256 is not supported")\n' if bad.startswith("ey") else "") +
                         edit("jwt-input", default) + 'await app.waitFor("text:Signature verified")')
                step(edit("jwt-input", "e30.e30.") + 'await app.waitFor("text:Signature invalid")\n'
                     'await app.press("id:decode-algorithm")\nawait app.press("role:option[none]")\n'
                     'await app.waitFor("text:Signature verified")\n' + check("jwt-read-header", "{}"))
                print("decode passed", flush=True)
        for path in home.rglob("*"):
            if path.is_file() and not path.is_symlink():
                assert b"jwt-local-fixture" not in path.read_bytes()


if "narrow" in cases:
    run(800, ["narrow"])
for case in cases:
    if case != "narrow":
        run(1280, [case])
