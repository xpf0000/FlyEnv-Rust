# The provider supplied the checked installation, operation, and exact release identity.
export GVM_ROOT="$1"
action="$2"
version="$3"
pattern="$4"
source "$GVM_ROOT/scripts/gvm" || exit
if [ "$GVM_ROOT" != "$1" ]; then
    printf '%s\n' 'GVM initialization changed the installation root.' >&2
    exit 1
fi
default_name="${gvm_go_name-}"
if [ -n "${GOROOT-}" ] && [ ! -d "$GOROOT" ]; then
    /bin/rm -f "$GVM_ROOT/environments/default" || exit
    unset GOROOT GOPATH GOBIN gvm_go_name gvm_pkgset_name
fi
case "$action" in
    default) gvm use "$version" --default ;;
    install) gvm install "$version" -B ;;
    uninstall)
        # Stock GVM resolves its argument with grep. Only the exact release is allowed.
        gvm uninstall "$pattern" || exit
        if [ -d "$GVM_ROOT/gos/$version" ]; then
            printf '%s\n' 'The selected Go version was not removed.' >&2
            exit 1
        fi
        if [ "$default_name" = "$version" ]; then
            /bin/rm -f "$GVM_ROOT/environments/default"
        fi
        ;;
    *) exit 2 ;;
esac
