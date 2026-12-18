"""Export version notes written by the pinned FlyEnv Electron renderer."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import re
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[3]
ORIGINAL = ROOT.parent / 'FlyEnv'
ELECTRON = ORIGINAL / 'node_modules/electron/dist/Electron.app/Contents/MacOS/Electron'
PROBE = Path(__file__).with_name('Probe.cjs')
PREFERENCES_PROBE = Path(__file__).parents[1] / 'legacy-preferences/WriteCopy.cjs'
EXPORTER = ROOT / 'scripts/legacy-llama/export.py'
KEY = 'flyenv-installed-version-notes'


def snapshot(root):
    return {
        path.relative_to(root): hashlib.sha256(path.read_bytes()).hexdigest() if path.is_file() else None
        for path in root.rglob('*')
    }


def export_fixture(private, profile, variant):
    output = private / f'{KEY}.json'
    command = [sys.executable, EXPORTER, '--version-notes', '--electron', ELECTRON,
               '--profile-copy', profile, '--output']
    result = subprocess.run([*command, output], capture_output=True, text=True, timeout=65)
    if variant == 'malformed':
        assert result.returncode != 0 and f'Invalid {KEY}' in result.stderr, result.stderr
        assert not output.exists()
        return

    assert result.returncode == 0, result.stderr
    assert output.stat().st_mode & 0o777 == 0o600
    raw = output.read_text(encoding='utf-8')
    assert 'excluded-' not in raw
    parsed = json.loads(raw)
    notes = parsed['notes']
    assert parsed == {'format': KEY, 'version': 1, 'notes': notes}
    assert isinstance(notes, dict)
    if variant == 'normal':
        assert {tuple(json.loads(key)): value for key, value in notes.items()} == {
            ('nginx', '1.27.5', '/fixture/One Space/bin/nginx', '/fixture/One Space/'): '测试备注',
            ('nginx', '1.27.5', '/fixture/two/bin/nginx', '/fixture/two'): 'Same version, second installation',
            ('redis', '1.27.5', '/fixture/One Space/bin/nginx', '/fixture/One Space/'): 'Separate module identity',
        }, notes
        repeated = subprocess.run([*command, output], capture_output=True, text=True, timeout=65)
        assert repeated.returncode != 0 and 'output already exists' in repeated.stderr, repeated.stderr
        assert raw == output.read_text(encoding='utf-8')
        contained = profile / 'new.json'
        rejected = subprocess.run([*command, contained], capture_output=True, text=True, timeout=65)
        assert rejected.returncode != 0 and 'outside the supplied copies' in rejected.stderr, rejected.stderr
        assert not contained.exists()
    else:
        assert notes == {}


def original_storage():
    for variant in ('normal', 'missing', 'expired', 'malformed'):
        with tempfile.TemporaryDirectory(prefix='flyenv-original-version-notes-') as directory:
            private = Path(directory).resolve()
            env = dict(os.environ, HOME=str(private), CFFIXED_USER_HOME=str(private),
                       FLYENV_NOTES_ORIGINAL=str(ORIGINAL), FLYENV_NOTES_PROBE=str(private),
                       FLYENV_NOTES_FIXTURE=variant)
            subprocess.run([ELECTRON, PROBE], cwd=private, env=env, check=True, timeout=60)
            original_profile = private / 'original-session'
            (original_profile / 'user.json').write_text('excluded-invalid-user-json')
            assert (original_profile / 'IndexedDB/file__0.indexeddb.leveldb').is_dir()
            profile = private / 'profile-copy'
            shutil.copytree(original_profile, profile)
            before = snapshot(original_profile)
            export_fixture(private, profile, variant)
            assert snapshot(original_profile) == before == snapshot(profile)
            print(f'version notes fixture={variant} original and copied profiles intact', flush=True)


def import_with_native_nginx(binary):
    binary = binary.resolve(strict=True)
    report = subprocess.run([binary, '-v'], check=True, capture_output=True, text=True, timeout=10)
    version = re.search(r'nginx/([0-9.]+)', report.stderr + report.stdout).group(1)
    with tempfile.TemporaryDirectory(prefix='flyenv-original-version-notes-') as directory:
        private = Path(directory).resolve()
        items = []
        for label in ('First private copy', 'Second private copy'):
            root = private / label
            bin_path = root / 'sbin/nginx'
            bin_path.parent.mkdir(parents=True)
            shutil.copy2(binary, bin_path)
            items.append({'typeFlag': 'nginx', 'bin': str(bin_path), 'path': str(root), 'version': version})
        inputs = private / 'installations.json'
        inputs.write_text(json.dumps({'items': items}), encoding='utf-8')
        anchor = private / 'flyenv-legacy-preferences-native'
        preferences = anchor / 'original-profile'
        preferences.mkdir(parents=True)
        settings_input = shutil.copy2(inputs, anchor)
        env = dict(os.environ, HOME=str(private), CFFIXED_USER_HOME=str(private),
                   FLYENV_NOTES_ORIGINAL=str(ORIGINAL), FLYENV_NOTES_PROBE=str(private),
                   FLYENV_NOTES_FIXTURE='native-import')
        subprocess.run([ELECTRON, PREFERENCES_PROBE, ORIGINAL, preferences, settings_input],
                       env=env, cwd=private, check=True, timeout=60)
        subprocess.run([ELECTRON, PROBE], env=env, cwd=private, check=True, timeout=60)
        notes_profile = private / 'original-session'
        originals = snapshot(preferences), snapshot(notes_profile)
        descriptor = private / 'notes.json'
        subprocess.run([sys.executable, EXPORTER, '--version-notes', '--electron', ELECTRON,
                        '--profile-copy', notes_profile, '--output', descriptor], check=True, timeout=65)
        rust_env = dict(os.environ, FLYENV_VERSION_TEST_ORIGINAL=str(preferences / 'user.json'),
                        FLYENV_VERSION_TEST_NOTES=str(descriptor), FLYENV_VERSION_TEST_FIRST=items[0]['bin'],
                        FLYENV_VERSION_TEST_SECOND=items[1]['bin'])
        subprocess.run(['cargo', 'test', '--locked', '--offline', '-p', 'flyenv-application', '--lib',
                        'version_migration::tests::real::original_version_backup_round_trip', '--',
                        '--ignored', '--nocapture'], cwd=ROOT, env=rust_env, check=True, timeout=240)
        assert (snapshot(preferences), snapshot(notes_profile)) == originals
        print(f'Original version preference round trip passed with two separate Nginx {version} executables', flush=True)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--native-nginx', type=Path, help='run the production bridge with a local Nginx binary')
    args = parser.parse_args()
    if args.native_nginx:
        import_with_native_nginx(args.native_nginx)
    else:
        original_storage()
