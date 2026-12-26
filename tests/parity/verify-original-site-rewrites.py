"""Compare every editor preset against the pinned FlyEnv tree, including final LF."""
import argparse
import json
from pathlib import Path
import subprocess


REVISION = "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c"
CATALOG = Path(__file__).resolve().parents[2] / "contracts/site-rewrites.json"


def verify(original):
    def git(*args):
        return subprocess.check_output(["git", "-C", original, *args])
    names = git("ls-tree", "-r", "--name-only", REVISION, "static/rewrite").decode().splitlines()
    expected = {Path(path).stem: git("show", REVISION + ":" + path).decode() for path in names}
    actual = json.loads(CATALOG.read_text())
    assert len(expected) == len(names) == 36
    assert list(actual) == [Path(path).stem for path in sorted(names)]
    for title, text in expected.items():
        assert actual[title] == text, title
    print("Matched 36 sorted editor templates and their exact UTF-8 contents at", REVISION)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--original", required=True, type=Path)
    verify(parser.parse_args().original)
