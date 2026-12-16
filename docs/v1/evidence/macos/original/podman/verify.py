"""Check both Podman reference sequences without starting Electron."""
import hashlib
import json
from pathlib import Path
import re
import struct

HERE = Path(__file__).resolve().parent / "shots"
FORMS = ("Apache HTTP Server|Caddy|Consul|Nginx|Apache Tomcat|Bun|Deno|Erlang|Go (Golang)|"
         "Java|Node.js|PHP|Python|Ruby|Rust|MariaDB|MongoDB|MySQL|PostgreSQL|Memcached|"
         "RabbitMQ|Redis|etcd|Mailpit|Elasticsearch|Meilisearch").split("|")
STATES = """missing brew refresh-pending install install-done empty machine-add machine-invalid
machine-legacy dashboard stopped machine-menu machine-edit starting started compose-missing
compose compose-add compose-menu compose-edit build build-web build-base yaml images image-add
image-presets image-menu image-delete image-removed image-rename image-tag image-tag-done containers
container-create container-images container-options container-menu container-info container-info-end
container-off-menu""".split()
STATES += ["build-" + re.sub(r"[^a-z0-9]+", "-", f.lower()).strip("-") for f in FORMS]
layouts = [json.loads(line) for line in (HERE / "layout.jsonl").read_text().splitlines()]
frames = {r["name"]: r for r in layouts}
hashes = {name: digest for digest, name in
          (line.split() for line in (HERE / "sha256.txt").read_text().splitlines())}
receipts = (HERE / "renderer.log").read_text().splitlines()
assert len(receipts) == 2
assert len(layouts) == len(frames) == len(hashes) == 2 * len(STATES) == 134
assert set(hashes) == {p.name for p in HERE.glob("*.png")}

for line, profile in zip(receipts, [("en", 1200, "light"), ("zh", 900, "dark")]):
    lang, width, theme = profile
    label = f"{lang}-{width}-{theme}-podman"
    status, prefix, raw = line.split(" ", 2)
    assert status == "Podman_PASS" and prefix == label
    r = json.loads(raw)
    assert not any(r[key] for key in ("errors", "consoleErrors", "opens", "writes", "hold"))
    assert r["forms"] == FORMS and r["version"] == "6.1.2"
    machine = "podman-machine-default"
    connection = dict(name=machine, uri="ssh://core@127.0.0.1:55231/run/user/1000/podman/podman.sock")
    for request in [["machineStart", "lab"], ["machineStop", "lab"], ["fetchMachineInfo", machine],
                    ["imageRemove", connection, "1" * 64], ["fetchContainerInfo", "4" * 64, machine]]:
        assert request in r["requests"], request
    assert r["commands"][0].endswith("/brew-cmd.sh -arm64 install podman;")
    assert r["commands"][-2:] == ["podman tag " + "1" * 64 + " local/preview:latest",
                                   "podman rmi docker.io/library/alpine:3.20"]
    for state in STATES:
        name = f"{label}-{state}"
        frame = frames[name]
        assert frame["viewport"] == [width, 800, 2] and frame["lang"] == lang and frame["theme"] == theme
        filename = f"original-{name}.png"
        data = (HERE / filename).read_bytes()
        assert hashlib.sha256(data).hexdigest() == hashes[filename], name
        assert data[:8] == b"\x89PNG\r\n\x1a\n" and struct.unpack(">II", data[16:24]) == (2 * width, 1600)
        assert frame["boxes"], name

    def boxes(state, css):
        return [b for b in frames[f"{label}-{state}"]["boxes"] if b["name"].startswith(css)]

    assert len(boxes("dashboard", "el-radio-button")) == 5
    assert len(boxes("dashboard", "el-descriptions")) == 1
    assert len(boxes("machine-legacy", "el-switch is-disabled")) == 1
    assert len(boxes("compose-menu", "el-dropdown-menu")) == 1
    assert len(boxes("yaml", "el-dialog ")) == 2
    for state in STATES[-len(FORMS):]:
        dialog, = boxes(state, "el-dialog ")
        labels = boxes(state, "el-form-item__label")
        assert len(labels) >= 7, state
        for field in labels[5:7]:
            assert dialog["y"] < field["y"] < dialog["y"] + dialog["height"] - 55, state
    for state in ("compose", "images", "containers"):
        assert len(boxes(state, "el-table__row")) == 2, state
    assert len(boxes("image-removed", "el-table__row")) == 1

print("Podman original PASS: 2 windows × 67 states, 26 Compose forms per window")
