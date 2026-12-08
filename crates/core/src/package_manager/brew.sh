brew_path=$(command -v brew)
if [ ! -x "$brew_path" ] && [ -n "$HOMEBREW_PREFIX" ]; then
    brew_path=$HOMEBREW_PREFIX/bin/brew
fi
if [ ! -x "$brew_path" ]; then
    case "$(uname -s)/$(uname -m)" in
        Darwin/arm64) set -- /opt/homebrew/bin/brew /usr/local/bin/brew ;;
        Darwin/*) set -- /usr/local/bin/brew /opt/homebrew/bin/brew ;;
        Linux/*) set -- /home/linuxbrew/.linuxbrew/bin/brew "$HOME/.linuxbrew/bin/brew" ;;
        *) set -- ;;
    esac
    for candidate do
        if [ -x "$candidate" ]; then brew_path=$candidate; break; fi
    done
fi
if [ ! -x "$brew_path" ]; then
    printf '%s\n' 'brew: executable unavailable in the login PATH and Homebrew prefixes' >&2
    exit 127
fi
case "$FLYENV_BREW_ACTION" in
    version) exec "$brew_path" --version ;;
    install) exec "$brew_path" install "$FLYENV_BREW_FORMULA" ;;
    uninstall) exec "$brew_path" uninstall "$FLYENV_BREW_FORMULA" ;;
    *) exit 64 ;;
esac
