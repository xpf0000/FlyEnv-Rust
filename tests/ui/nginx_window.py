import os
from pathlib import Path
import subprocess


def host_pid():
    table = subprocess.check_output(["/bin/ps", "-axo", "pid=,ppid=,command="], text=True)
    rows = [line.split(None, 2) for line in table.splitlines() if len(line.split(None, 2)) == 3]
    runners = {pid for pid, parent, args in rows if parent == str(os.getpid())
               and Path(args.split()[0]).name == "nsh" and args.split()[1:3] == ["run", "App.tsx"]}
    [pid] = [pid for pid, parent, args in rows if parent in runners
             and "/nsh-app-flyenv-native-macos-host --dev-server " in args and "--app-id com.flyenv.native.poc" in args]
    return pid
