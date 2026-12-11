"""Run the production MinIO bridge test against two installed binaries on a private macOS volume."""
import argparse
import json
import os
from pathlib import Path
import runpy
import subprocess
import tempfile


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--server', nargs=2, type=Path, required=True)
    args = parser.parse_args()
    bins = [p.resolve(strict=True) for p in args.server]
    root = Path(__file__).resolve().parents[2]
    parity = runpy.run_path(str(root / 'tests/parity/verify-original-minio.py'))
    result = subprocess.run(
        ['cargo', 'test', '--locked', '--offline', '-p', 'flyenv-application',
         '--test', 'minio_service', '--no-run', '--message-format=json-render-diagnostics'],
        check=True, text=True, stdout=subprocess.PIPE, cwd=root,
    )
    executable = next(record['executable'] for line in result.stdout.splitlines()
                      if (record := json.loads(line)).get('executable') and
                      record['target']['name'] == 'minio_service')
    with tempfile.TemporaryDirectory(prefix='flyenv-minio-rust-') as tmp:
        with parity['private_volume'](Path(tmp).resolve()) as volume:
            env = {**os.environ, 'FLYENV_TEST_MINIO_BINS': os.pathsep.join(map(str, bins)),
                   'FLYENV_TEST_MINIO_VOLUME': str(volume)}
            subprocess.run([*parity['SANDBOX'], executable, '--include-ignored', '--nocapture'],
                           env=env, cwd=root, check=True)


if __name__ == '__main__':
    main()
