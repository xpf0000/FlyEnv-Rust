#!/usr/bin/env python3
"""Export llama.cpp settings or installed version notes from a closed FlyEnv Electron profile copy."""

import argparse
import json
import os
from pathlib import Path
import shutil
import stat
import subprocess
import tempfile


def absolute_source(value):
    if not Path(value).is_absolute() or '\0' in value:
        raise argparse.ArgumentTypeError('enter the absolute path from the original installation')
    return value


def copy_indexeddb(source, destination):
    # Chromium may write inside this copy. Never give it links back into the backup.
    source_mode = source.lstat().st_mode
    if stat.S_ISDIR(source_mode):
        destination.mkdir(mode=0o700)
        for child in source.iterdir():
            copy_indexeddb(child, destination / child.name)
    elif stat.S_ISREG(source_mode):
        shutil.copyfile(source, destination)
    else:
        raise ValueError(f'IndexedDB contains an unsupported file: {source.name}')


def selected_runtime(profile):
    source = profile / 'user.json'
    try:
        source_mode = source.lstat().st_mode
    except FileNotFoundError:
        return None
    if not stat.S_ISREG(source_mode):
        raise ValueError('user.json must be a regular file in the profile copy')
    try:
        config = json.loads(source.read_text(encoding='utf-8'))
    except (UnicodeError, json.JSONDecodeError):
        raise ValueError('could not read user.json as JSON') from None
    current = config
    for key in ('server', 'llama-cpp', 'current'):
        current = current.get(key) if isinstance(current, dict) else None
    if isinstance(current, dict) and all(
        isinstance(current.get(key), str) and current[key] for key in ('path', 'version')
    ):
        return {key: current[key] for key in ('path', 'version')}
    return None


def read_storage(args, profile, temporary):
    electron = args.electron.resolve(strict=True)
    session = temporary / 'session'
    session.mkdir(mode=0o700)
    indexeddb = profile / 'IndexedDB'
    if not stat.S_ISDIR(indexeddb.lstat().st_mode):
        raise ValueError('the profile copy must contain an IndexedDB directory')
    copy_indexeddb(indexeddb, session / 'IndexedDB')

    renderer_result = temporary / 'stored-settings.json'
    env = os.environ.copy()
    env.pop('ELECTRON_RUN_AS_NODE', None)
    env.pop('NODE_OPTIONS', None)
    env.update(HOME=str(temporary), CFFIXED_USER_HOME=str(temporary))
    command = [electron, Path(__file__).with_name('Export.cjs').resolve(), session, renderer_result]
    if args.version_notes:
        command.append('version-notes')
    subprocess.run(command, cwd=temporary, env=env, check=True, timeout=60)
    return json.loads(renderer_result.read_text(encoding='utf-8'))


def llama_descriptor(args, profile, stored):
    return {
        'format': 'flyenv-llama-cpp-legacy',
        'version': 1,
        'sourceModelsRoot': args.source_models_root,
        'sourceRuntimesRoot': args.source_runtimes_root,
        **stored,
        'selectedRuntime': selected_runtime(profile) if args.include_runtime_selection else None,
    }


def export(args):
    profile = args.profile_copy.resolve(strict=True)
    copies = [profile]
    if not profile.is_dir():
        raise ValueError('the Electron profile copy must be a directory')
    if not args.version_notes:
        data = args.data_copy.resolve(strict=True)
        if not data.is_dir():
            raise ValueError('the llama.cpp data copy must be a directory')
        if profile == data or profile in data.parents or data in profile.parents:
            raise ValueError('provide separate Electron profile and llama.cpp data copies')
        copies.append(data)
    output = args.output.parent.resolve(strict=True) / args.output.name
    if any(output == root or root in output.parents for root in copies):
        raise ValueError('the output file must be outside the supplied copies')
    if output.exists() or output.is_symlink():
        raise FileExistsError(f'output already exists: {output}')

    with tempfile.TemporaryDirectory(prefix='flyenv-legacy-export-') as directory:
        stored = read_storage(args, profile, Path(directory).resolve())
        descriptor = stored if args.version_notes else llama_descriptor(args, profile, stored)

        # Publish a complete descriptor, without replacing an existing file if runs overlap.
        with tempfile.NamedTemporaryFile(mode='w', encoding='utf-8', dir=output.parent) as staged:
            json.dump(descriptor, staged, ensure_ascii=False, indent=2, allow_nan=False)
            staged.write('\n')
            staged.flush()
            os.link(staged.name, output)
    print(output)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--version-notes', action='store_true', help='export only installed version notes')
    parser.add_argument('--electron', required=True, type=Path, help='standalone Electron executable')
    parser.add_argument('--profile-copy', required=True, type=Path, help='copy of the old userData directory')
    parser.add_argument('--output', required=True, type=Path, help='create a new descriptor at this path')
    llama = parser.add_argument_group('llama.cpp settings (default mode)')
    llama.add_argument('--data-copy', type=Path, help='separate copy of server/llama-cpp (required)')
    llama.add_argument('--source-models-root', type=absolute_source,
                       help='original models directory, including any custom setting (required)')
    llama.add_argument('--source-runtimes-root', type=absolute_source,
                       help='original runtimes directory (required)')
    llama.add_argument('--include-runtime-selection', action='store_true',
                       help='read the selected path and version from the copied user.json')
    args = parser.parse_args()
    llama_options = {
        '--data-copy': args.data_copy,
        '--source-models-root': args.source_models_root,
        '--source-runtimes-root': args.source_runtimes_root,
    }
    if args.version_notes and (any(llama_options.values()) or args.include_runtime_selection):
        parser.error('llama.cpp options cannot be used with --version-notes')
    if not args.version_notes:
        missing = [name for name, value in llama_options.items() if value is None]
        if missing:
            parser.error(f'the following arguments are required: {", ".join(missing)}')
    try:
        export(args)
    except subprocess.CalledProcessError:
        parser.exit(1, 'Electron could not read the copied settings.\n')
    except subprocess.TimeoutExpired:
        parser.exit(1, 'Electron timed out reading the copied settings.\n')
    except (OSError, ValueError) as error:
        parser.exit(1, f'Export failed: {error}\n')


if __name__ == '__main__':
    main()
