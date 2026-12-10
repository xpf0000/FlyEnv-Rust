"""Verify read-only package sources against the installed Homebrew and MacPorts catalogs on macOS."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
from urllib.parse import quote

root = Path(__file__).resolve().parents[2]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--screenshots-dir', required=True, type=Path)
screens = parser.parse_args().screenshots_dir.resolve()
screens.mkdir(parents=True, exist_ok=True)
env = dict(os.environ, HOMEBREW_NO_AUTO_UPDATE='1', HOMEBREW_NO_ANALYTICS='1', LC_ALL='C')


def cli(*args):
    return subprocess.run(args, check=True, env=env, text=True, stdout=subprocess.PIPE, timeout=45).stdout


def check(module, manager):
    if manager == 'brew':
        data = json.loads(cli('brew', 'info', '--json=v2', '--formula', module))['formulae'][0]
        name, version = data['full_name'], data['versions']['stable']
        installed = [item['version'] for item in data['installed']]
        command = 'brew '+('uninstall' if installed else 'install')+' '+name
        inactive = False
    else:
        entries = cli('port','search','--name','--line','--regex','^'+module+'[0-9]*$')
        name,version,*_ = next(line.split('\t') for line in entries.splitlines() if line.startswith(module+'\t'))
        local = [line.split() for line in cli('port','installed',name).splitlines() if line.strip().startswith(name+' @')]
        installed = [fields[1].lstrip('@') for fields in local]
        inactive = bool(installed) and all('(active)' not in fields for fields in local)
        command = f'sudo port clean -v {name}\nsudo port '+('uninstall --follow-dependents' if installed else 'install')+f' -v {name}'
    identity = 'id:copy-catalog-'+manager+'-'+quote(name, safe='')+'-'+quote(version,safe='')
    lines = f'''await app.press("id:tab-{manager}")
await app.waitFor({json.dumps(identity)},{{timeout:45000}})
await app.press("id:catalog-refresh")
await app.waitUntil(()=>app.enabled("id:catalog-refresh"),{{timeout:45000}})
await app.press({json.dumps(identity)})
await app.waitUntil(()=>app.clipboard()==={json.dumps(command)})
'''
    if installed:
        lines += 'expect(app.texts()).toContain('+json.dumps(', '.join(installed))+')\n'
    if inactive:
        lines += 'await app.waitFor("text:Inactive")\n'
    filename = json.dumps(str(screens/f'catalog-{module}-{manager}.png'))
    lines += f'await app.screenshot({filename})\n'
    print(module, manager, name, version, 'installed',installed,'inactive',inactive,flush=True)
    return lines, command


for module, app_path in [('nginx','App.tsx'),('redis','tests/architecture/redis/RedisHarness.tsx')]:
    brew, _ = check(module,'brew')
    port, expected = check(module,'port')
    lines = 'await app.press("id:tab-versions")\n'
    lines += ('await app.waitUntil(()=>app.accessibility("id:tab-static")?.selected===true)\n' if module=='nginx' else 'await app.waitUntil(()=>app.accessibility("id:tab-brew")?.selected===true,{timeout:10000})\n')
    lines += brew
    for action in ['version','install','uninstall','shell']:
        lines += f'expect(app.count("id:brew-{action}")).toBe('+('1' if module=='nginx' else '0')+')\n'
    lines += port + '''await app.press("id:tab-service")
await app.press("id:tab-versions")
await app.waitUntil(()=>app.accessibility("id:tab-port")?.selected===true)
'''
    with tempfile.TemporaryDirectory(prefix='flyenv-package-catalog-') as home, tempfile.NamedTemporaryFile(mode='w',dir=root,prefix='VerifySources',suffix='.test.tsx') as entry:
        if module == 'nginx':
            target = shutil.which('nginx')
            if not target: raise SystemExit('Nginx must be installed')
            profile = Path(home)/'nginx-preferences.json'
            before = json.dumps({'dirs':[], 'notes':{}, 'selected':str(Path(target).resolve())})
            profile.write_text(before)
        entry.write(f'import {{open,test,expect}} from "nsh/test"\ntest("{module} manager catalogs",async()=>{{const app=await open("./{app_path}",{{platform:"macos",width:1200,height:800}});\n'+lines+'\n},150000)\n')
        entry.flush()
        subprocess.run(['nsh','test',entry.name,'--target','macos'], cwd=root, env=dict(env,FLYENV_POC_HOME=home,FLYENV_ARCH_REDIS='1'),check=True)
        assert cli('pbpaste')==expected, 'System pasteboard differs from selected port command'
        if module=='nginx': assert profile.read_text()==before,'Catalog navigation changed module preferences'
    print(module, 'real clipboard and page re-entry confirmed',flush=True)
