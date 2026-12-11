"""Replay Standard project generation and inspect five web templates from pinned FlyEnv."""

import argparse
import json
from pathlib import Path
import subprocess
import tempfile


REVISION = 'c39c72dfa6bbfcd61c65fae29231b99460e8bc7c'
SOURCE = 'src/render/components/Host/CreateProject/go/version.ts'
SANDBOX = ('/usr/bin/sandbox-exec', '-p', '(version 1)(allow default)(deny network-outbound)')
MAIN = b'package main\n\nfunc main() {}\n'
WEB_TEMPLATES = ('Gin', 'Echo', 'Fiber', 'Iris', 'GoFrame')


def load_templates(original, workspace):
    source = workspace / 'templates.mjs'
    source.write_bytes(subprocess.check_output(['git', '-C', original, 'show', f'{REVISION}:{SOURCE}']))
    data = subprocess.check_output(['node', '--input-type=module', '-e',
                                    'import templates from "./templates.mjs"; console.log(JSON.stringify(templates))'],
                                   cwd=workspace, text=True, timeout=10)
    return json.loads(data)


def isolated_go(go, workspace):
    for name in ('home', 'cache', 'gopath', 'tmp', 'destination with spaces'):
        (workspace / name).mkdir(parents=True)
    folder = workspace / 'destination with spaces'
    env = {'HOME': str(workspace / 'home'), 'PATH': f'{go.parent}:/usr/bin:/bin', 'LC_ALL': 'C',
           'TMPDIR': str(workspace / 'tmp'), 'GOCACHE': str(workspace / 'cache'),
           'GOPATH': str(workspace / 'gopath'), 'GOENV': 'off', 'GOWORK': 'off',
           'GOTOOLCHAIN': 'local', 'GOPROXY': 'off', 'GOTELEMETRY': 'off', 'CGO_ENABLED': '0',
           'GOMAXPROCS': '2'}
    return folder, env


def replay(go, template, workspace):
    folder, env = isolated_go(go, workspace)
    (folder / 'notes.txt').write_text('Existing unrelated file\n')

    def run(*argv):
        result = subprocess.run([*SANDBOX, *argv], cwd=folder, env=env, text=True,
                                capture_output=True, timeout=75)
        assert result.returncode == 0, result.stderr
        return result

    version = run(go, 'version').stdout.split()[2]
    command = ('/bin/bash', '--noprofile', '--norc', '-c', template['command'])
    run(*command)
    assert (folder / 'main.go').read_bytes() == MAIN
    assert (folder / 'go.mod').read_text().startswith('module my-module\n')
    run(go, 'build', '-o', 'standard', '.')
    assert version in run(go, 'version', '-m', 'standard').stdout
    run(folder / 'standard')
    assert (folder / 'notes.txt').read_text() == 'Existing unrelated file\n'

    # The original's second command still runs when go mod init rejects an existing file.
    (folder / 'main.go').write_text('Existing user content\n')
    collision = run(*command)
    assert 'already exists' in collision.stderr and (folder / 'main.go').read_bytes() == MAIN
    print(f'{version}: created and ran Standard; original overwrote main.go after go.mod conflict.')
    return version


def inspect_web_sources(go, templates, workspace):
    for name in WEB_TEMPLATES:
        folder, env = isolated_go(go, workspace / name)
        template, = templates[name]['list']
        original = subprocess.run([*SANDBOX, '/bin/bash', '--noprofile', '--norc', '-c', template['command']],
                                  env=env, cwd=folder, timeout=15, text=True, capture_output=True)
        assert original.returncode == 0 and (folder / 'main.go').is_file(), original.stderr
        syntax = subprocess.run([*SANDBOX, go.parent / 'gofmt', 'main.go'], env=env, cwd=folder,
                                timeout=5, text=True, capture_output=True)
        assert syntax.returncode != 0 and 'missing import path' in syntax.stderr, syntax.stderr
        print(f'{name}: shell returned success; generated Go failed to parse ({syntax.stderr.splitlines()[0]}).')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--original', required=True, type=Path)
    parser.add_argument('--go', nargs=2, required=True, type=Path)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix='flyenv-original-go-template-') as tmp:
        workspace = Path(tmp).resolve()
        templates = load_templates(args.original.resolve(strict=True), workspace)
        assert set(templates) == {'Go (Standard)', 'Gin', 'Echo', 'Fiber', 'Iris', 'GoFrame',
                                  'Go-Zero', 'Buffalo', 'Hugo (Static)', 'Cobra (CLI)'}
        template, = templates['Go (Standard)']['list']
        assert template['name'] == 'latest' and template['version'] == '*'
        toolchains = [go.resolve(strict=True) for go in args.go]
        versions = {replay(go, template, workspace / str(index)) for index, go in enumerate(toolchains)}
        assert len(versions) == 2
        inspect_web_sources(toolchains[-1], templates, workspace / 'web')


if __name__ == '__main__':
    main()
