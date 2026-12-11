"""Read actual visible editor rows from macOS screenshots before and after scrolling and appends."""
import json
from pathlib import Path
import re
import subprocess
import tempfile
import time

from native_window import live_window
from node_window import application_environment, show_node_navigation

with tempfile.TemporaryDirectory(prefix="flyenv-journal-follow-") as temp:
    root = Path(temp).resolve()
    data = root / "data"
    data.mkdir()
    show_node_navigation(data)
    file = data / "app.log"
    def record(n):
        return f"VISIBLE ROW {n:04d} application entry\n"
    file.write_text("".join(record(n) for n in range(1, 161)))
    env = application_environment(root, root/"fnm", root/"nvm")
    with live_window("App.tsx", data, env=env) as steps:
        def rows(name):
            screenshot = root / (name + ".png")
            steps('await app.screenshot(' + json.dumps(str(screenshot)) + ')')
            # Capture at physical pixels; exclude the left sidebar and overview ruler.
            crop = subprocess.check_output(["magick", str(screenshot), "-crop", "1500x1170+650+110", "+repage", "png:-"])
            words = subprocess.run(["tesseract", "stdin", "stdout", "--psm", "6"], input=crop, capture_output=True, check=True).stdout.decode()
            numbers = [int(n) for n in re.findall(r'ROW\s+(\d{3,4})\s+application', words, re.I)]
            assert len(numbers) >= 4, words
            return numbers
        steps('await app.waitFor("id:sidebar-app-log")\nawait app.press("id:sidebar-app-log")\n'
              'await app.waitUntil(()=>app.texts().some(t=>t.includes("ROW 0160")))\n')
        tail = rows("open")
        assert tail[0] > 100, tail
        steps('await app.press("id:log-overview",{position:{x:8,y:24}})\n'
              'await app.waitUntil(()=>!app.texts().some(t=>t.includes("ROW 0160")))')
        scrolled = rows("scrolled")
        assert scrolled[0] < tail[0], (tail, scrolled)
        with file.open("a") as log:
            log.write("".join(record(n) for n in range(161, 201)))
        # The editor accessibility view contains visible rows. Allow two poll ticks
        # while the viewport stays above the new records.
        time.sleep(2)

        retained = rows("append")
        assert abs(retained[0] - scrolled[0]) <= 1, (scrolled, retained)
        steps('const box=app.layout("id:log-overview")\n'
              'await app.press("id:log-overview",{position:{x:8,y:box.height-8}})\n'
              'await app.waitUntil(()=>app.texts().some(t=>t.includes("ROW 0200")))')
        pinned = rows("bottom")
        assert pinned[0] > tail[0], (tail, pinned)
        with file.open("a") as log:
            log.write("".join(record(n) for n in range(201, 241)))
        steps('await app.waitUntil(()=>app.texts().some(t=>t.includes("ROW 0240")))')
        new_tail = rows("follow")
        assert new_tail[0] > pinned[0] + 20, (pinned, new_tail)
        print("First visible rows on open, scroll, append, bottom and append:", *(r[0] for r in [tail, scrolled, retained, pinned, new_tail]))
