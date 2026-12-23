"""Check the actual tools dispatcher and all implementation references used by the maintenance review."""
from pathlib import Path
import json
import subprocess

base = "b328ff58c79ed4be4a11408da9075b5deb653d6f"
tools = "crates/modules/tools/src/lib.rs"
before = subprocess.check_output(["git","show",base+":"+tools]).decode()
after = Path(tools).read_text()
old = 'let object = value.as_object_mut().expect("custom tool object");'
new = '''let object = value
                .as_object_mut()
                .ok_or_else(|| Error::new("internal", "Invalid custom tool"))?;'''
assert before.count(old) == 1 and before.replace(old,new) == after
assert after.index("fn set_custom(") < after.index(new) < after.index("fn operations(")
for group in ["file-info","sslmake","system-env"]:
    for item in json.loads(Path("docs/v1/migration",group+".json").read_text()):
        if tools not in item["implementation"]:
            continue
        refs = [path for path in item["implementation"] if path != tools]
        for path in refs:
            assert subprocess.check_output(["git","show",base+":"+path]) == Path(path).read_bytes(),path
        print(item["id"], "dispatch identical, unchanged references",len(refs))
