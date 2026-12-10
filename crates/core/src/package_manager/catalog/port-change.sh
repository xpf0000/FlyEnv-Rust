port=$1
action=$2
name=$3
run_port() {
    if [ "$port" = /opt/local/bin/port ]; then
        /usr/bin/sudo /opt/local/bin/port "$@"
    else
        "$port" "$@"
    fi
}
run_port clean -v "$name" || exit $?
case "$action" in
    install) run_port install -v "$name" ;;
    uninstall) run_port uninstall --follow-dependents -v "$name" ;;
    *) exit 64 ;;
esac
