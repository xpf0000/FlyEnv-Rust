autoload -Uz colors && colors

_flyenv_native_allowed_paths=()
_flyenv_native_config_hash=""

_flyenv_native_msg() {
  [[ -z "$1" ]] && return
  local color="$1"
  shift

  if (( $# == 0 )); then
    print -P "%F{$color}[FlyEnv]%f"
  else
    print -P "%F{$color}[FlyEnv] ${*:1}%f"
  fi
}

_flyenv_native_hash() {
  local hash
  if hash=$(/usr/bin/shasum -a 256 "$1" 2>/dev/null); then
    echo ${hash%% *}
  else
    echo "invalid"
    return 1
  fi
}

_flyenv_native_private_file() {
  local -a links
  [[ -f "$1" && ! -L "$1" ]] &&
    zmodload -F zsh/stat b:zstat &&
    zstat -A links +nlink "$1" &&
    [[ "$links[1]" == 1 ]]
}

_flyenv_native_reload() {
  local config_file
  local -a valid_paths
  local new_hash dir_path clean_dir

  config_file=__FLYENV_LIST__
  _flyenv_native_private_file "$config_file" || return 1

  new_hash=$(_flyenv_native_hash "$config_file") || return

  [[ "$new_hash" == "$_flyenv_native_config_hash" ]] && return

  _flyenv_native_allowed_paths=()
  _flyenv_native_config_hash="$new_hash"

  if [[ -f "$config_file" ]]; then
    while IFS= read -r dir_path || [[ -n "$dir_path" ]]; do
      dir_path="${dir_path//$'\r'/}"
      if [[ "$dir_path" =~ ^/ ]]; then
        clean_dir="$dir_path"
        clean_dir="${clean_dir%%/}"
        valid_paths+=("$clean_dir")
      fi
    done < "$config_file"
  else
    return 1
  fi

  _flyenv_native_allowed_paths=("${valid_paths[@]}")
}

flyenv_native_autoload() {
  _flyenv_native_reload || return 0
  local current_path="${PWD}" found=0 allow_path
  [[ "$PWD" == "${PWD:A}" ]] || return 0
  for allow_path in "${_flyenv_native_allowed_paths[@]}"; do
    [[ "$allow_path" == "$current_path" ]] && { found=1; break; }
  done
  (( found )) || return 0

  if _flyenv_native_private_file "./.flyenv"; then
    _flyenv_native_msg cyan "Loading environment variables..."
    source "./.flyenv" && _flyenv_native_msg green "✓ Load successful" || _flyenv_native_msg red "✗ Load failed"
  fi
}

autoload -Uz add-zsh-hook
add-zsh-hook chpwd flyenv_native_autoload

flyenv_native_autoload
