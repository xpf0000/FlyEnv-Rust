// Matches shared/installProxyEnv.ts. The displayed command is data, never a script.
export function quickProxy(address: string, windows: boolean): string {
  const variables = ["https_proxy", "http_proxy", "all_proxy", "HTTPS_PROXY", "HTTP_PROXY", "ALL_PROXY"]
  const entries = variables.map(key => {
    const url = (key.toLowerCase() === "all_proxy" ? "socks5://" : "http://") + address
    if (windows) return "$env:" + key + "='" + url.replace(/'/g, "''") + "'"
    return key + '="' + url.replace(/(["\\$\x60])/g, "\\$1") + '"'
  })
  return windows ? entries.join("; ") : "export " + entries.join(" ")
}
