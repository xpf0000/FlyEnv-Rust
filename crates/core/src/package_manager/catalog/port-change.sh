port=$1
action=$2
mode=$3
option=$4
display_port=$5
shift 5
run_port() {
    printf '%s' "$display_port"
    printf ' %s' "$@"
    printf '\n'
    if [ "$mode" = system ]; then
        /usr/bin/sudo /opt/local/bin/port "$@"
    else
        "$port" "$@"
    fi
}
run_port clean -v "$@" || exit $?
case "$action" in
    install)
        if [ -n "$option" ]; then
            for name do
                run_port install -v "$name" "$option" || exit $?
            done
        else
            run_port install -v "$@"
        fi
        ;;
    uninstall) run_port uninstall --follow-dependents -v "$@" ;;
    *) exit 64 ;;
esac
