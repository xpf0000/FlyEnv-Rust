# The registered command may run with a user PATH; wrapper bookkeeping uses system tools.
PATH=/usr/bin:/bin
export PATH
for directory in "$ROOT" "$RUN_DIR" "$RUNS"; do
  [ "$(cd -P "$directory" && pwd -P)" = "$directory" ] || exit 1
done
lock="$RUN_DIR/$JOB.lockfile"
[ ! -L "$lock" ] && { [ ! -e "$lock" ] || [ -f "$lock" ]; } || exit 1
if [ "${1-}" != --locked ]; then
  @LOCK@
fi
scratch=$(mktemp -d "$RUN_DIR/$JOB.XXXXXXXX") || exit 1
trap 'rm -f "$scratch/stdout" "$scratch/stderr"; rmdir "$scratch"' EXIT
trap 'exit 1' HUP INT TERM
start=$(date +%s)
if [ -d "$WORK" ]; then
  (cd "$WORK" && PATH="$JOB_PATH" "$RUN_SHELL" -lc "$COMMAND") >"$scratch/stdout" 2>"$scratch/stderr"
  code=$?
else
  : >"$scratch/stdout"
  printf 'Work directory not found: %s' "$WORK" >"$scratch/stderr"
  code=1
fi
end=$(date +%s)
# Keep stdout/stderr separate and bound the history row retained per execution.
stdout=$(head -c 1048576 "$scratch/stdout" | base64 | tr -d '\n')
stderr=$(head -c 1048576 "$scratch/stderr" | base64 | tr -d '\n')
[ ! -L "$HISTORY" ] && { [ ! -e "$HISTORY" ] || [ -f "$HISTORY" ]; } || exit 1
exec 3>>"$HISTORY" || exit 1
identity=$(@FD_STAT@) || exit 1
case "$identity" in *:1) ;; *) exit 1 ;; esac
[ "$(cd -P "$RUNS" && pwd -P)" = "$RUNS" ] && [ -f "$HISTORY" ] && [ ! -L "$HISTORY" ] && [ "$identity" = "$(@PATH_STAT@)" ] || exit 1
printf '{"id":"%s-%s","jobId":"%s","hostId":%s,"scope":"%s","startedAt":%s000,"finishedAt":%s000,"duration":%s,"exitCode":%s,"outputBase64":"%s","errorBase64":"%s"}\n' \
  "$start" "$$" "$JOB" "$HOST_ID" "$SCOPE" "$start" "$end" "$(((end-start)*1000))" "$code" "$stdout" "$stderr" >&3 || exit 1
exit "$code"
