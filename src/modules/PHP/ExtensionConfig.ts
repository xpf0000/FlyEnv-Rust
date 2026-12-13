import type { ExtensionPackage } from "./Wire"

export function directive(row: ExtensionPackage) {
  return (row.zend ? "zend_extension=" : "extension=") + row.soname
}

export function xdebugTemplate(row: ExtensionPackage, outputDir: string) {
  if (!row.zend || row.soname !== "xdebug.so") throw Error("Expected Xdebug")
  return `zend_extension = "${row.soname}"
;[FlyEnv-xdebug-ini-begin]
[xdebug]
xdebug.idekey = "PHPSTORM"
xdebug.client_host = localhost
xdebug.client_port = 9003
xdebug.mode = debug
xdebug.profiler_append = 0
xdebug.profiler_output_name = cachegrind.out.%p
xdebug.start_with_request = yes
xdebug.trigger_value=StartProfileForMe
xdebug.output_dir = "${outputDir}"
;[FlyEnv-xdebug-ini-end]`
}
