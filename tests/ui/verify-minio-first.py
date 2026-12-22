"""Check the real installed table before clicking any version."""
import json,sys,tempfile,subprocess
from urllib.parse import quote
from pathlib import Path
from mailpit_window import enter, frozen
from native_window import live_window
from node_window import application_environment,show_node_navigation

old,new=[Path(p).resolve(strict=True) for p in sys.argv[1:3]]
shots=Path(sys.argv[3]).resolve()
shots.mkdir(parents=True,exist_ok=True)
with tempfile.TemporaryDirectory(prefix='minio-first-') as tmp:
    base=Path(tmp).resolve()
    home=base/'app'
    owner=home/'minio'
    owner.mkdir(parents=True)
    (owner/'initialized').touch()
    show_node_navigation(home)
    visibility=home/'module-visibility.json'
    flags=json.loads(visibility.read_text())
    flags['showItem'].update(minio=True,node=False)
    visibility.write_text(json.dumps(flags))
    env=application_environment(base,base/'fnm',base/'nvm')
    env.update(HOME=str(base),ZDOTDIR=str(base))
    prefs=owner/'preferences.json'
    dirs=[str(p.parent) for p in [old,new]]
    for binary in [old,new]:
        banner=subprocess.check_output([binary,'--version'],text=True).split()[2]
        log=owner/f'minio-{banner}-start-error.log'
        log.write_text('marker '+banner+'\n')
        log.chmod(0o600)
    for name,preferred,expected in [('empty','',new),('valid',str(old),old)]:
        prefs.write_text(json.dumps(dict(selected=preferred,notes={},dirs=dirs)))
        key='id:select-'+quote(str(expected),safe='')
        with live_window("App.tsx",home,env=env,reject_log=frozen) as step:
            step(enter.replace('mailpit','minio')+f'await app.waitUntil(()=>app.accessibility("{key}")?.selected===true)\n'
                 'await app.waitFor("id:minio-directory")\n'+f'await app.screenshot("{shots}/first-{name}.png")')
            assert json.loads(prefs.read_text())['selected']==str(expected)
            step('await app.press("id:tab-config")\nawait app.waitFor("id:minio-config-editor")\n'
                 'await app.press("id:tab-logs")\nawait app.waitFor("id:minio-log")\nawait app.wait(500)\n'
                 +f'await app.screenshot("{shots}/log-{name}.png")')
            print(name,expected.parent.name,flush=True)
