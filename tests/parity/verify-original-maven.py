"""Compare two installed Maven releases via their actual version and offline validate commands."""

import argparse
from pathlib import Path
import subprocess
import tempfile


POM = '''<project xmlns="http://maven.apache.org/POM/4.0.0"
  xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
  xsi:schemaLocation="http://maven.apache.org/POM/4.0.0 https://maven.apache.org/xsd/maven-4.0.0.xsd">
  <modelVersion>4.0.0</modelVersion>
  <groupId>test.flyenv</groupId>
  <artifactId>private-maven-project</artifactId>
  <version>1.0.0</version>
  <packaging>pom</packaging>
</project>
'''


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--maven', type=Path, nargs=2, required=True)
    parser.add_argument('--java-home', type=Path, required=True)
    args = parser.parse_args()
    java = args.java_home.resolve(strict=True)
    with tempfile.TemporaryDirectory(prefix='flyenv-maven-baseline-') as tmp:
        root = Path(tmp).resolve()
        user = root / 'user'
        user.mkdir()
        settings = root / 'settings.xml'
        settings.write_text('<settings/>\n')
        env = {'PATH': '/usr/bin:/bin', 'JAVA_HOME': str(java), 'HOME': str(user),
               'MAVEN_SKIP_RC': 'true', 'MAVEN_OPTS': '-Duser.home=' + str(user), 'LANG': 'C'}
        results = []
        for i, value in enumerate(args.maven):
            bin = value.resolve(strict=True)
            project = root / f'Maven project {i + 1}'
            project.mkdir()
            (project/'pom.xml').write_text(POM)
            repository = project/'local repository'
            identity = subprocess.check_output([bin, '--version'], cwd=project, env=env, text=True, timeout=18)
            line = next(line for line in identity.splitlines() if line.startswith('Apache Maven '))
            name = line.split()[2]
            assert 'Java version:' in identity
            command = [bin, '--offline', '--batch-mode', '-s', settings, '-gs', settings,
                       '-Dmaven.repo.local=' + str(repository), 'validate']
            result = subprocess.run(command, cwd=project, env=env, text=True,
                                    stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=25)
            assert result.returncode == 0 and 'BUILD SUCCESS' in result.stdout, result.stdout
            results.append(name)
            print(f'{name} validated {project.name} with its own local repository.', flush=True)
        assert len(set(results)) == 2


if __name__ == '__main__':
    main()
