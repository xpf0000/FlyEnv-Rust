"""Read actual SDKMAN Java and Maven catalogs from a disposable manager root."""

import argparse
import os
from pathlib import Path
import shutil
import subprocess
import tempfile


def prepare(source, workspace):
    target = workspace / 'sdkman'
    target.mkdir()
    for name in ('src', 'bin', 'libexec'):
        shutil.copytree(source/name, target/name)
    for name in ('etc', 'var', 'ext', 'candidates'):
        (target/name).mkdir()
    for name in ('platform', 'version', 'version_native', 'candidates'):
        shutil.copyfile(source/'var'/name, target/'var'/name)
    (target/'etc/config').write_text(
        'sdkman_auto_answer=false\nsdkman_auto_env=false\nsdkman_colour_enable=false\n'
        'sdkman_selfupdate_feature=false\nsdkman_healthcheck_enable=false\n'
        'sdkman_checksum_enable=true\nsdkman_insecure_ssl=false\n'
        'sdkman_curl_connect_timeout=12\nsdkman_curl_max_time=35\n')
    selections = {'java':'8.0.472-amzn', 'maven':'4.0.0-rc-5'}
    for candidate, identifier in selections.items():
        installed = (source/'candidates'/candidate/identifier).resolve(strict=True)
        dest = target/'candidates'/candidate
        dest.mkdir()
        (dest/identifier).symlink_to(installed, target_is_directory=True)
        (dest/'current').symlink_to(identifier, target_is_directory=True)
    return target, selections


def clone_java_candidate(manager, identifier):
    candidate = manager / 'candidates/java' / identifier
    source = candidate.resolve(strict=True)
    candidate.unlink()
    shutil.copytree(source, candidate, symlinks=True)
    result = subprocess.check_output([candidate / 'bin/java', '-version'],
                                     stderr=subprocess.STDOUT, text=True, timeout=15)
    assert '1.8.0_472' in result, result
    return candidate


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--sdkman', type=Path, required=True)
    parser.add_argument('--bash', type=Path, required=True)
    parser.add_argument('--maven-actions-java-home', type=Path)
    parser.add_argument('--java-uninstall', action='store_true')
    args = parser.parse_args()
    source = args.sdkman.resolve(strict=True)
    with tempfile.TemporaryDirectory(prefix='flyenv-original-sdkman-') as tmp:
        workspace = Path(tmp).resolve()
        manager, selections = prepare(source, workspace)
        home = workspace/'user'
        home.mkdir()
        env = {**os.environ, 'HOME':str(home), 'SDKMAN_DIR':str(manager), 'LC_ALL':'C'}

        def sdk(*values):
            command = (args.bash, '--noprofile', '--norc', '-c',
                       '. "$SDKMAN_DIR/bin/sdkman-init.sh" && sdk "$@"', 'flyenv-sdkman-baseline', *values)
            return subprocess.check_output(command, env=env, cwd=workspace, text=True, timeout=65)

        identity = sdk('version')
        assert 'SDKMAN 5.' in identity, identity
        for candidate, identifier in selections.items():
            listing = sdk('list', candidate)
            match = next(line for line in listing.splitlines() if identifier in line)
            assert '>' in match and ('+' in match if candidate == 'java' else '*' in match)
            assert identifier in sdk('current', candidate)
            print(candidate, match.strip())
        if args.maven_actions_java_home:
            for name in ('tmp', 'archives', 'var/metadata'):
                (manager/name).mkdir()
            config = manager/'etc/config'
            config.write_text(config.read_text().replace('sdkman_auto_answer=false', 'sdkman_auto_answer=true'))
            added = sdk('install', 'maven', '3.9.11')
            maven = manager/'candidates/maven'
            executable = maven/'3.9.11/bin/mvn'
            assert 'Done installing!' in added and executable.is_file()
            java = args.maven_actions_java_home.resolve(strict=True)
            result = subprocess.check_output([executable, '--version'],
                                             env={**env, 'JAVA_HOME': str(java)}, text=True, timeout=15)
            assert 'Apache Maven 3.9.11' in result and '3.9.11' in sdk('current', 'maven')
            removed = sdk('uninstall', 'maven', '3.9.11')
            assert 'Uninstalling maven 3.9.11' in removed and not (maven/'3.9.11').exists()
            assert (maven/'4.0.0-rc-5/bin/mvn').is_file() and not (maven/'current').is_symlink()
            print('SDKMAN installed, selected, and removed only the authentic Maven 3.9.11.')
        if args.java_uninstall:
            candidate = clone_java_candidate(manager, selections['java'])
            assert candidate.is_dir() and not candidate.is_symlink()
            assert (candidate.parent / 'current').readlink() == Path(selections['java'])
            result = sdk('uninstall', 'java', selections['java'])
            assert f'Uninstalling java {selections["java"]}' in result, result
            assert not candidate.exists() and not (candidate.parent / 'current').is_symlink()
            original = source / 'candidates/java' / selections['java']
            assert (original / 'bin/java').is_file()
            assert (manager / 'candidates/maven' / selections['maven'] / 'bin/mvn').is_file()
            repeated = sdk('uninstall', 'java', selections['java'])
            assert 'is not installed' in repeated, repeated
            print('SDKMAN deselected and uninstalled only the isolated Amazon Corretto 8.0.472-amzn candidate.')
        assert not (home/'.sdkman').exists()


if __name__ == '__main__':
    main()
