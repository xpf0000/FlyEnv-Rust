"""Drive normal MinIO windows, synthetic signed objects and the private per-installation directory."""
import argparse
import json
import os
from pathlib import Path
import runpy
import socket
import subprocess
import tempfile
from urllib.parse import quote

from native_window import live_window
from mailpit_window import enter, frozen
from node_window import application_environment, show_node_navigation

parity = runpy.run_path(str(Path(__file__).resolve().parents[1]/'parity/verify-original-minio.py'))
s3, private_volume = parity['s3'], parity['private_volume']


def owner(port):
    r = subprocess.run(['/usr/sbin/lsof','-nP','-tiTCP:'+str(port),'-sTCP:LISTEN'],capture_output=True,text=True)
    return set(map(int,r.stdout.split()))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--server', nargs=2, type=Path, required=True)
    parser.add_argument('--screenshots-dir', type=Path)
    args = parser.parse_args()
    bins = [p.resolve(strict=True) for p in args.server]
    if args.screenshots_dir:
        args.screenshots_dir.mkdir(parents=True, exist_ok=True)

    def shot(name):
        return '' if not args.screenshots_dir else 'await app.screenshot(' + json.dumps(str((args.screenshots_dir/name).resolve())) + ')\n'

    with tempfile.TemporaryDirectory(prefix='flyenv-minio-ui-') as tmp, private_volume(Path(tmp).resolve()) as volume:
        base = Path(tmp).resolve()
        home = volume/'app'
        home.mkdir()
        show_node_navigation(home)
        visibility = home/'module-visibility.json'
        flags = json.loads(visibility.read_text())
        flags['showItem'].update({'minio':True, 'node':False})
        visibility.write_text(json.dumps(flags))
        env = application_environment(base, base/'fnm', base/'nvm')
        env.update(HOME=str(base),ZDOTDIR=str(base))
        (home/'minio').mkdir()
        (home/'minio/initialized').touch()
        (home/'minio/preferences.json').write_text(json.dumps(dict(selected="",notes={},dirs=[str(p.parent) for p in bins])))
        with socket.socket() as a, socket.socket() as b:
            a.bind(('127.0.0.1',0))
            b.bind(('127.0.0.1',0))
            api,console=a.getsockname()[1],b.getsockname()[1]
        records=[]
        for index,bin in enumerate(bins):
            row=quote(str(bin), safe='')
            def act(action,result):
                return (f'await app.waitFor("id:service-{action}-{row}",{{timeout:30000}})\n'
                        f'await app.press("id:service-{action}-{row}")\n'
                        f'await app.waitFor("id:service-{result}-{row}",{{timeout:30000}})\n'
                        f'await app.waitUntil(()=>app.enabled("id:service-{result}-{row}"),{{timeout:30000}})\n')
            with live_window('App.tsx',home,env=env,startup_timeout=900,reject_log=frozen) as steps:
                steps(enter.replace("mailpit","minio") +
                      f'await app.waitFor("id:select-{row}",{{timeout:45000}})\nawait app.press("id:select-{row}")\n'
                      f'await app.waitUntil(()=>app.accessibility("id:select-{row}")?.selected===true)\n'
                      'await app.waitFor("id:minio-change-directory")\nawait app.press("id:minio-change-directory")\n'
                      'await app.waitFor("id:minio-folder")\nawait app.paste("id:minio-folder",{text:" "})\nawait app.keyboard.press("mod+a")\n'
                      f'await app.paste("id:minio-folder",{{text:"release {index}"}})\nawait app.press("id:minio-apply")\n'
                      f'await app.waitUntil(()=>app.texts().some(v=>v.endsWith("/release {index}")))\n'
                      'await app.press("id:tab-config")\nawait app.waitFor("id:minio-config-editor")')
                raw=(home/'minio/minio.conf').read_text()
                key=tuple(next(l.partition('=')[2] for l in raw.splitlines() if l.startswith(name+'=')) for name in ['MINIO_ROOT_USER','MINIO_ROOT_PASSWORD'])
                config=(f'MINIO_ADDRESS=127.0.0.1:{api}\nMINIO_CONSOLE_ADDRESS=127.0.0.1:{console}\n'
                        f'MINIO_BROWSER={"on" if index==0 else "off"}\nMINIO_ROOT_USER=<stored-credential>\nMINIO_ROOT_PASSWORD=<stored-credential>\n')
                steps('await app.paste("id:minio-config-editor",{text:" "})\nawait app.keyboard.press("mod+a")\n'
                      'await app.paste("id:minio-config-editor",{text:'+json.dumps(config)+'})\nawait app.keyboard.press("mod+s")\n'
                      'await app.waitUntil(()=>app.texts().some(v=>v.startsWith("Saved")))\nawait app.press("id:notice-close")\n'
                      +(shot('minio-config.png') if index==0 else '')+'await app.press("id:tab-service")\n'+act('start','stop')
                      +('await app.waitFor("id:minio-console")\n'
                        'expect(app.enabled("id:minio-copy-username")).toBe(true)\n'
                        'expect(app.enabled("id:minio-copy-password")).toBe(true)\n'
                        'const editBox = app.layout("id:minio-change-directory")\n'
                        'expect(!!editBox && !editBox.clipped && editBox.x + editBox.width <= 1188).toBe(true)\n'
                        +shot('minio-service.png') if index==0 else
                        'expect(app.count("id:minio-copy-username")).toBe(0)\n'
                        'expect(app.count("id:minio-copy-password")).toBe(0)\n'))
                initial=owner(api)
                assert len(initial)==1 and (owner(console)==initial if index==0 else not owner(console))
                assert s3(api,'GET','/',None)[0]==403
                assert s3(api,'PUT','/window-bucket',key)[0]==200
                payload=f'normal window release {index}'.encode()
                assert s3(api,'PUT','/window-bucket/object',key,payload)[0]==200
                logs = list((home/'minio').glob('minio-*-start-error.log'))
                release = subprocess.check_output([bin, '--version'], text=True).splitlines()[0].split()[2]
                stderr = next((p for p in logs if release in p.name), None)
                switch_stream = '' if stderr and stderr.stat().st_size else 'await app.press("id:tab-out")\n'
                steps('await app.press("id:tab-logs")\nawait app.waitFor("id:minio-log-stream")\n'+switch_stream+'await app.waitFor("id:minio-log")\n'+(shot('minio-log.png') if index==0 else '')+
                      'await app.press("id:tab-service")\n'+act('stop','start')+act('start','stop'))
                restarted=owner(api)
                assert len(restarted)==1 and restarted!=initial
                assert s3(api,'GET','/window-bucket/object',key)==(200,payload)
                steps(act('stop','start'))
                records.append((bin.parent.name,next(iter(initial)),next(iter(restarted))))
            assert not owner(api) and not owner(console)
        print(f'Private MinIO windows API {api}/Console {console}; releases and owned PIDs {records}; both signed objects survived restart.')


if __name__=='__main__':
    main()
