"""Exercise EncryptDecryptText through the registered native Tools routes."""
import argparse
import json
from pathlib import Path
import tempfile

from native_window import live_window
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", type=Path)
args = parser.parse_args()

with tempfile.TemporaryDirectory(prefix="flyenv-encrypt-decrypt-text-") as temporary:
    base = Path(temporary).resolve()
    home = base / "data"
    home.mkdir()
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    flags = json.loads(visibility.read_text())
    flags["showItem"].update({"tools": True, "node": False})
    visibility.write_text(json.dumps(flags))
    (home / "settings.json").write_text(json.dumps({"locale": "zh-CN", "theme": "dark", "accent": "#409eff"}))
    env = application_environment(base, base / "fnm", base / "nvm")
    enter = (
        'await app.scroll("id:sidebar",3000)\n'
        'await app.waitFor("id:nav-tools")\n'
        'await app.press("id:nav-tools")\n'
        'await app.waitFor("id:tools-page")\n'
        'await app.press("id:tools-aside-EncryptDecryptText")\n'
        'await app.waitFor("id:encrypt-decrypt-text-encrypt-input")\n'
    )
    plaintext = "  中文🙂\n\0x  "
    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(enter +
              'expect(app.value("id:encrypt-decrypt-text-encrypt-input")).toBe("Lorem ipsum dolor sit amet")\n'
              'expect(app.value("id:encrypt-decrypt-text-encrypt-secret")).toBe("my secret key")\n'
              'expect(app.value("id:encrypt-decrypt-text-decrypt-output")).toBe("Lorem ipsum dolor sit amet")\n'
              'await app.setViewport(1280,800);\n'
              'await app.screenshot(' + json.dumps(str((args.screenshots_dir / "encrypt-decrypt-app-1280-zh-dark.png").resolve()) if args.screenshots_dir else "/tmp/encrypt-decrypt-app-1280-zh-dark.png") + ');\n'
              'await app.setViewport(800,600);\n'
              'await app.screenshot(' + json.dumps(str((args.screenshots_dir / "encrypt-decrypt-app-800-zh-dark.png").resolve()) if args.screenshots_dir else "/tmp/encrypt-decrypt-app-800-zh-dark.png") + ');\n'
              'await app.setViewport(1280,800);\n'
              'const algorithms=["AES","TripleDES","Rabbit","RC4"]; let previous="";\n'
              f'const plaintext={json.dumps(plaintext)};\n'
              'for (const algorithm of algorithms) {\n'
              '  await app.paste("id:encrypt-decrypt-text-encrypt-input", {text:plaintext});\n'
              '  await app.keyboard.press("mod+a");\n'
              '  await app.paste("id:encrypt-decrypt-text-encrypt-input", {text:plaintext});\n'
              '  await app.press("id:encrypt-decrypt-text-encrypt-algorithm");\n'
              '  await app.press("role:option["+algorithm+"]");\n'
              '  await app.waitUntil(() => app.value("id:encrypt-decrypt-text-encrypt-output").startsWith("U2FsdGVkX1"));\n'
              '  const ciphertext=app.value("id:encrypt-decrypt-text-encrypt-output");\n'
              '  expect(ciphertext===previous).toBe(false); previous=ciphertext;\n'
              '  await app.paste("id:encrypt-decrypt-text-decrypt-input", {text:ciphertext});\n'
              '  await app.keyboard.press("mod+a");\n'
              '  await app.paste("id:encrypt-decrypt-text-decrypt-input", {text:ciphertext});\n'
              '  await app.press("id:encrypt-decrypt-text-decrypt-algorithm");\n'
              '  await app.press("role:option["+algorithm+"]");\n'
              '  await app.waitUntil(() => app.value("id:encrypt-decrypt-text-decrypt-output")===plaintext);\n'
              '}\n'
              'await app.press("id:encrypt-decrypt-text-encrypt-secret-clear");\n'
              'expect(app.value("id:encrypt-decrypt-text-encrypt-secret")).toBe("");\n'
              'expect(app.value("id:encrypt-decrypt-text-decrypt-secret")).toBe("my secret key");\n'
              'await app.setViewport(800,600);\n'
              'expect(app.layout("id:encrypt-decrypt-text-decrypt-card")!.y>app.layout("id:encrypt-decrypt-text-encrypt-card")!.y).toBe(true);\n'
              'for (const width of [1280, 1519]) {\n'
              '  await app.setViewport(width,800);\n'
              '  const content = app.layout("id:encrypt-decrypt-text-scroll")!;\n'
              '  const encrypt = app.layout("id:encrypt-decrypt-text-encrypt-card")!;\n'
              '  const decrypt = app.layout("id:encrypt-decrypt-text-decrypt-card")!;\n'
              '  expect(decrypt.y).toBe(encrypt.y);\n'
              '  expect(Math.abs(encrypt.width - decrypt.width)).toBeLessThan(1);\n'
              '  expect(Math.abs(decrypt.x - encrypt.x - encrypt.width - 12)).toBeLessThan(1);\n'
              '  expect(Math.abs(encrypt.x - content.x)).toBeLessThan(1);\n'
              '  expect(Math.abs(decrypt.x + decrypt.width - content.x - content.width)).toBeLessThan(1);\n'
              '}\n'
              'console.log("registered Tools route round-tripped Unicode/newline/NUL through AES, TripleDES, Rabbit and RC4");\n')
        steps('await app.press("id:tools-home")\n'
              'await app.press("id:tools-aside-EncryptDecryptText")\n'
              'await app.waitFor("id:encrypt-decrypt-text-encrypt-input")\n'
              'await app.waitFor("id:encrypt-decrypt-text-decrypt-input")')
