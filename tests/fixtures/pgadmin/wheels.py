"""Build a temporary offline pip fixture from hashed software in an installed pgAdmin distribution."""
import base64
import csv
from email.parser import BytesParser
import hashlib
import io
from pathlib import Path
import shutil
import sys
import zipfile

installed, output, passlib_wheel = map(Path, sys.argv[1:])
# The installed libpass and passlib distributions overlap. Use the genuine pinned passlib wheel.
assert hashlib.sha256(passlib_wheel.read_bytes()).hexdigest() == "aa6bca462b8d8bda89c70b382f0c298a20b5560af6cbfa2dce410c0a2fb669f1"

installed = installed.resolve(strict=True)
output.mkdir(parents=True, exist_ok=False)
for dist in sorted(installed.glob("*.dist-info")):
    record = dist / "RECORD"
    wheel = dist / "WHEEL"
    if not (record.is_file() and wheel.is_file()):
        continue
    tags = BytesParser().parsebytes(wheel.read_bytes()).get_all("Tag")
    assert tags, dist.name
    name = dist.name.removesuffix(".dist-info")
    if name == "passlib-1.7.4":
        shutil.copyfile(passlib_wheel, output / passlib_wheel.name)
        continue
    preferred = next((tag for tag in tags if tag.startswith("py3-")), tags[0])
    archive = output / f"{name}-{preferred}.whl"
    rows = []
    with zipfile.ZipFile(archive, "x", compression=zipfile.ZIP_DEFLATED, compresslevel=1) as out:
        with record.open(newline="") as contents:
            for name, digest, size in csv.reader(contents):
                relative = Path(name)
                if relative.is_absolute() or ".." in relative.parts or not digest.startswith("sha256="):
                    continue
                if relative.name in {"config_local.py", "config_system.py", "config_distro.py", "direct_url.json",
                                     "INSTALLER", "REQUESTED", "RECORD"} or relative.suffix in {".pyc", ".db"}:
                    continue
                source = installed / relative
                assert source.resolve().is_relative_to(installed)
                content = source.read_bytes()
                expected = base64.urlsafe_b64encode(hashlib.sha256(content).digest()).decode().rstrip("=")
                assert expected == digest.removeprefix("sha256="), f"Software hash differs for {relative}"
                out.write(source, relative)
                rows.append((name, digest, len(content)))
        name = str(record.relative_to(installed))
        listing = io.StringIO(newline="")
        csv.writer(listing, lineterminator="\n").writerows([*rows, (name, "", "")])
        out.writestr(name, listing.getvalue())
print(f"Built {len(list(output.glob('*.whl')))} offline test wheels")
