"""Edit Nginx common cards and compare the complete on-disk file."""
from pathlib import Path
import tempfile
import json
import sys

from native_window import live_window
from migration_probes import top_save_success
from file_toolbar import file_toolbar

with tempfile.TemporaryDirectory(prefix="flyenv-nginx-common-") as tmp:
    home = Path(tmp).resolve()
    (home / "module-visibility.json").write_text('{"showItem":{},"onboardingVersion":1}')
    main = home / "nginx/common/conf/nginx.conf"
    with live_window("App.tsx", home) as steps:
        steps('''await app.setViewport(1200,800)
await app.press("id:tab-config")
await app.waitFor("id:nginx-config-editor")
await app.press("id:tab-common")
await app.waitFor("id:common-keepalive_timeout")
for (const name of ["keepalive_timeout","gzip","gzip_min_length","gzip_comp_level","client_max_body_size",
                    "server_names_hash_bucket_size","server_names_hash_max_size","client_header_buffer_size","client_body_buffer_size"]) {
  expect(app.count("role:checkbox["+name+"]")).toBe(1)
  expect(app.enabled(name === "gzip" ? "role:combobox[gzip]" : "id:common-"+name)).toBe(["keepalive_timeout","client_max_body_size",
      "server_names_hash_bucket_size","server_names_hash_max_size"].includes(name))
}
expect(app.value("id:common-keepalive_timeout")).toBe("120")
expect(app.value("id:common-client_max_body_size")).toBe("200m")
expect(app.value("id:common-server_names_hash_bucket_size")).toBe("128")
expect(app.value("id:common-server_names_hash_max_size")).toBe("512")
''' + file_toolbar(right=1200 - 63))
        before = main.read_text()
        steps('''await app.press("role:checkbox[gzip]")
await app.press("role:combobox[gzip]")
await app.press("role:option[on]")
await app.press("role:checkbox[gzip]")
expect(app.enabled("role:combobox[gzip]")).toBe(false)
await app.press("role:checkbox[gzip]")
await app.clear("id:common-keepalive_timeout")
expect(app.enabled("id:config-save")).toBe(false)
await app.type("id:common-keepalive_timeout","144")
await app.press("id:tab-code")
await app.waitUntil(() => app.texts().some(t => t.trim() === "keepalive_timeout  144;"))
expect(app.texts().some(t => t.trim() === "gzip on;")).toBe(true)''')
        assert main.read_text() == before
        steps('''await app.press("id:config-save")
''' + top_save_success())
        if len(sys.argv) > 1:
            steps(f'await app.screenshot({json.dumps(str(Path(sys.argv[1]).resolve()))})')
        steps('''await app.press("id:notice-close")
await app.waitUntil(()=>!app.count("id:notice-close"))''')
        expected = before.replace("http {", "http {\n    gzip on;", 1).replace("keepalive_timeout  120;", "keepalive_timeout  144;")
        assert main.read_text() == expected
        print("Nine initial states, gzip toggle memory, invalid save, draft and exact saved bytes verified.")
