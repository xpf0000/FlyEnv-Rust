"""Check duplicate versions, note persistence and confirmed discovery in the macOS app."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

root = Path(__file__).resolve().parents[2]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--screenshots-dir', required=True, type=Path)
args = parser.parse_args()
screens = args.screenshots_dir.resolve()
screens.mkdir(parents=True, exist_ok=True)
nginx = shutil.which('nginx')
if not nginx:
    raise SystemExit('A local nginx executable is required')


def run(steps, env):
    with tempfile.NamedTemporaryFile(mode='w',dir=root,prefix='VerifyInstalled',suffix='.test.tsx') as file:
        file.write('import {open,test,expect} from "nsh/test"\ntest("real installed table",async()=>{const app=await open("./App.tsx",{platform:"macos",width:1519,height:934});\n' + steps + '\n},45000)\n')
        file.flush()
        subprocess.run(['nsh','test',file.name,'--target','macos'],cwd=root,env=env,check=True)


with tempfile.TemporaryDirectory(prefix='flyenv-installed-table-') as tmp:
    base = Path(tmp).resolve()
    data, custom = base/'app', base/'packages'
    data.mkdir()
    (data / "module-visibility.json").write_text('{"showItem":{},"onboardingVersion":1}')
    inside = []
    for name in ['nginx one','another installation of the same version','unknown version']:
        binary = custom/name/'bin/nginx'
        binary.parent.mkdir(parents=True)
        if len(inside)<2:
            shutil.copy2(nginx,binary)
        else:
            binary.write_text('#!/bin/sh\necho "Unrecognized test fixture"\n')
            binary.chmod(0o755)
        inside.append(str(binary))
    preferences = data/'nginx-preferences.json'
    preferences.write_text(json.dumps({'dirs':[str(custom)],'notes':{},'selected':inside[0]}))
    env = dict(os.environ, FLYENV_POC_HOME=str(data), FLYENV_DATA_ROOT=str(base/'legacy'))
    prefix='const [first,second,bad] = '+json.dumps(inside)+'.map(encodeURIComponent);\n'
    run(prefix+'''await app.waitFor("id:select-"+first)
await app.waitFor("id:select-"+second)
await app.waitFor("id:open-invalid-"+bad)
await app.hover("id:open-invalid-"+bad)
await app.waitUntil(()=>app.texts().some(v=>v.trim()==="Unrecognized test fixture"))
expect(app.count("id:service-start-"+bad)).toBe(0)
await app.press("id:select-"+second)
await app.waitUntil(()=>app.accessibility("id:select-"+second)?.selected===true)
await app.press("id:note-"+first)
await app.type("id:edit-note-"+first,"first installation")
await app.keyboard.press("enter")
await app.waitFor("text:first installation")
await app.press("id:note-"+second)
await app.type("id:edit-note-"+second,"abandoned")
await app.keyboard.press("escape")
await app.waitFor("id:note-"+second)
await app.press("id:service-refresh")
await app.waitFor("id:select-"+second)
await app.screenshot('''+json.dumps(str(screens/'service-table-wide.png'))+''')
await app.setViewport(860,640)
await app.press("id:details-"+second)
await app.waitUntil(()=>app.texts().includes(decodeURIComponent(second)))
await app.press("text:Close")
await app.screenshot('''+json.dumps(str(screens/'service-table-narrow.png'))+''')''',env)
    saved=json.loads(preferences.read_text())
    assert saved['selected']==inside[1] and saved['notes']=={inside[0]:'first installation'},saved
    run(prefix+'''await app.waitFor("text:first installation")
expect(app.accessibility("id:select-"+second)?.selected).toBe(true)
await app.press("id:details-"+second)
await app.waitUntil(()=>app.texts().includes(decodeURIComponent(second)))
await app.press("text:Close")
await app.press("id:service-directories")
await app.press("id:remove-scan-directory-0")
await app.waitUntil(()=>app.enabled("id:close-scan-directories"))
await app.press("id:close-scan-directories")
await app.waitUntil(()=>!app.count("id:select-"+first) && !app.count("id:open-invalid-"+bad))''',env)
    assert json.loads(preferences.read_text())['dirs']==[]
    assert all(Path(binary).is_file() for binary in inside)
    print('Two real same-version executables, independent notes/selection, unrecognized candidate, persisted preferences, and non-destructive directory removal verified.')
