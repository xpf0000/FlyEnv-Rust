#!/usr/bin/env bash
# Real packaged hook with a local, deterministic substitute for Git for
# Windows' path conversion. No installed profiles or user projects are read.
set -e
root=$(cd "$(dirname "$0")/../.." && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
work="$tmp/test project's 中"
outside="$tmp/other"
bin="$tmp/bin"
mkdir -p "$bin" "$work" "$outside" "$tmp/first/bin" "$tmp/second" "$tmp/test's runtime" "$tmp/"'literal $(touch BAD)'
cp "$root/crates/core/src/language_projects/shell/fly-env.sh" "$bin/"
cygpath() {
  case "$1" in
    -aml)
      case $2 in
        "$tmp"/*) printf 'C:%s\n' "$2";;
        C:"$tmp"/*) printf '%s\n' "$2";;
        *) return 1;;
      esac ;;
    -u)
      case $2 in C:"$tmp"/*) printf '%s\n' "$2" | cut -c3-;; *) return 1;; esac ;;
    *) return 1;;
  esac
}
cd "$outside"
export HOME="$tmp"
export PATH="$PATH:"
before=$PATH
PROMPT_COMMAND='echo original'
printf "C:%s\n" "$work" > "$bin/.flyenv-bash.dir"
cat >"$work/.flyenv" <<SCRIPT
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
touch BAD
\$env:PATH = "C:$tmp/first;C:$tmp/first/bin;C:$tmp/not-present;" + \$env:PATH #FlyEnv-ID-first
\$env:PATH = 'C:$tmp/second;C:$tmp/test''s runtime;C:$tmp/literal \$(touch BAD);C:$tmp/first;' + \$env:PATH #FlyEnv-ID-second
SCRIPT
. "$bin/fly-env.sh"
[[ $PATH == "$before" ]]
[[ "$PROMPT_COMMAND" == 'echo original'* ]]
cd "$work"
flyenv_autoload
expected="$tmp/second:$tmp/test's runtime:$tmp/literal \$(touch BAD):$tmp/first:$tmp/first/bin:$before"
[[ $PATH == "$expected" && ! -e BAD ]]
flyenv_autoload
. "$bin/fly-env.sh"
[[ $PATH == "$expected" && ! -e BAD ]]
# A prompt hook must not swallow the previous command's non-zero exit status.
set +e
(exit 17)
flyenv_autoload
code=$?
set -e
[[ $code == 17 ]]
printf '\n' > "$bin/.flyenv-bash.dir"
flyenv_autoload
[[ $PATH == "$before" ]]
printf "C:%s\n" "$work" > "$bin/.flyenv-bash.dir"
printf "\x24env:PATH = 'C:%s/first;' + \x24env:PATH #FlyEnv-ID-first\n" "$tmp" > "$work/.flyenv"
flyenv_autoload
[[ $PATH == "$tmp/first:$before" ]]
pushd "$outside" >/dev/null
flyenv_autoload
[[ $PATH == "$before" ]]
popd >/dev/null
flyenv_autoload
[[ $PATH == "$tmp/first:$before" ]]
cd "$outside"
flyenv_autoload
[[ $PATH == "$before" ]]
printf 'Bash %s passed project switching, duplicate profiles, literal paths, data-only parsing and PATH restoration\n' "$BASH_VERSION"
