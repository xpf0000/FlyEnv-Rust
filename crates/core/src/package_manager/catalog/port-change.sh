port=$1
action=$2
mode=$3
shift 3
run_port() {
    if [ "$mode" = system ]; then
        /usr/bin/sudo /opt/local/bin/port "$@"
    else
        "$port" "$@"
    fi
}
run_port clean -v "$@" || exit $?
case "$action" in
    install) run_port install -v "$@" ;;
    uninstall) run_port uninstall --follow-dependents -v "$@" ;;
    *) exit 64 ;;
esac
