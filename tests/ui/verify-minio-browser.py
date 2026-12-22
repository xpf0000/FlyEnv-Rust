"""MinIO Console in an isolated Chromium profile, then live save and revision conflict."""
import json, os, secrets, socket, subprocess, tempfile, time, sys
from urllib.parse import quote
from pathlib import Path
from mailpit_window import enter, frozen
from native_window import live_window
from node_window import application_environment, show_node_navigation

def press(key):
    return f'await app.waitFor("id:{key}",{{timeout:30000}})\nawait app.press("id:{key}")\n'

def port():
    with socket.socket() as sock:
        sock.bind(("127.0.0.1",0))
        return sock.getsockname()[1]

def pid(port):
    return subprocess.run(["lsof","-nP",f"-tiTCP:{port}","-sTCP:LISTEN"],text=True,capture_output=True).stdout.strip()

def paste(value):
    return ('await app.waitFor("id:minio-config-editor")\nawait app.paste("id:minio-config-editor",{text:" "})\n'
            'await app.keyboard.press("mod+a")\nawait app.paste("id:minio-config-editor",{text:'+json.dumps(value)+'})\n'
            'await app.keyboard.press("mod+s")\n')

with tempfile.TemporaryDirectory(prefix="minio-console-") as tmp:
    base = Path(tmp).resolve()
    home = base/"app"
    owner = home/"minio"
    owner.mkdir(parents=True)
    show_node_navigation(home)
    visibility = home/"module-visibility.json"
    flags = json.loads(visibility.read_text())
    flags["showItem"].update(minio=True,node=False)
    visibility.write_text(json.dumps(flags))
    env = application_environment(base,base/"fnm",base/"nvm")
    env.update(HOME=str(base),ZDOTDIR=str(base))
    binary = Path(sys.argv[1]).resolve(strict=True)
    key = quote(str(binary),safe="")
    (owner/"initialized").touch()
    (owner/"preferences.json").write_text(json.dumps(dict(selected=str(binary),notes={},dirs=[str(binary.parent)])))
    config = owner/"minio.conf"
    api,console,new = port(),port(),port()
    user,password=secrets.token_hex(8),secrets.token_hex(20)
    text=f"MINIO_ADDRESS=:{api}\nMINIO_CONSOLE_ADDRESS={console}\nMINIO_ROOT_USER={user}\nMINIO_ROOT_PASSWORD={password}\n"
    config.write_text(text)
    config.chmod(0o600)
    with live_window("App.tsx",home,env=env,reject_log=frozen) as step:
        step(enter.replace("mailpit","minio")+press("service-start-"+key)+'await app.waitFor("id:minio-console",{timeout:20000})')
        old=pid(console)
        assert old and old==pid(api)
        subprocess.run(["node",Path(__file__).with_name("minio-console.cjs")],input=json.dumps([f"http://127.0.0.1:{console}/",user,password]),text=True,check=True,timeout=45)
        changed=text.replace(str(console),str(new),1)
        draft=changed.replace(user,"<stored-credential>").replace(password,"<stored-credential>")
        step(press("tab-config")+paste(draft)+press("notice-close"))
        for _ in range(60):
            current=pid(new)
            if current and current!=old and current==pid(api) and not pid(console): break
            time.sleep(.2)
        else: raise AssertionError("service did not move to the saved Console port")
        assert config.read_text()==changed
        print("hot save",old,console,"->",current,new,flush=True)
        external=changed+"# concurrent change\n"
        config.write_text(external)
        step(paste(draft+"# stale draft\n")+press("notice-close"))
        assert config.read_text()==external and pid(api)==current
        step(press("tab-service")+press("service-stop-"+key)+'await app.waitFor("id:service-start-'+key+'")')
        print("conflict protected disk bytes and current PID",flush=True)
