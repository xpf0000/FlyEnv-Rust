"""Measure the same NSH StaticTable used by Nginx with deterministic transfer updates."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile

here = Path(__file__).resolve().parent
out = Path(sys.argv[1]).resolve()
out.mkdir(parents=True, exist_ok=True)
body = '''import { expect, open, test } from "nsh/test"
test("Nginx static table progress frames", async () => {
 const app = await open("./StaticVersionsProbe.tsx", {platform:"macos",width:800,height:600})
 await app.waitFor("label:Install Fixture-8.0.1.2.3")
 await app.press("label:Install Fixture-8.0.1.2.3")
'''
for state, text in [("complete", "Verifying 100%"), ("unknown", "Downloading 0 B"),
                    ("received", "Downloading 1.0 KiB"), ("known", "Downloading 25%")]:
    if state != "complete":
        body += f'await app.press("id:{state}")\n'
    body += f'''await app.waitFor("text:{text}")
expect(app.enabled("label:Uninstall Fixture-7.0")).toBe(false)
await app.wait(400)
await app.screenshot({json.dumps(str(out/(state+".png")))})
'''
with tempfile.NamedTemporaryFile("w", dir=here, prefix="Progress", suffix=".test.tsx") as entry:
    entry.write(body+"})\n")
    entry.flush()
    subprocess.run(["nsh","test",entry.name,"--target","macos"],check=True)
