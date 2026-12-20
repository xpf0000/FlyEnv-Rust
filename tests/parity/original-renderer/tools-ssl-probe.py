"""Capture pinned SSLMake without any signing capability."""
from pathlib import Path
from importlib import import_module
import shutil
from unittest.mock import patch

if __name__ == '__main__':
    here = Path(__file__).resolve().parent
    original = here.parents[3] / 'FlyEnv'
    output = Path('docs/v1/evidence/macos/sslmake/original')
    copy = shutil.copyfile

    def adapt(src, dst, **kwargs):
        result = copy(src, dst, **kwargs)
        if Path(dst).name == 'fixture-adapters.mjs':
            with Path(dst).open('a') as f:
                f.write("\nexport const exec = {exec: unavailable}\n")
        return result

    with patch.object(shutil, 'copyfile', adapt):
        import_module('tools-rsa-probe').capture(original, output.resolve(), tool='ssl')
