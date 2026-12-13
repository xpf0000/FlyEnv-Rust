// Replay the original Extension views and controllers with no shell, package manager or filesystem.
import { homebrewUpgrade, shell } from "./common-adapters.mjs"

const origin = new URLSearchParams(location.search).get("origin")
const row = installed[0]
if (origin === "brew") {
  row.path = "/visual/Cellar/php/8.4.23"
  row.phpBin = row.path + "/bin/php"
  row.bin = row.path + "/sbin/php-fpm"
} else if (origin === "port") {
  row.flag = "macports"
  row.path = "/opt/local"
  row.phpBin = row.path + "/bin/php84"
  row.phpConfig = row.path + "/bin/php-config84"
  row.bin = row.path + "/sbin/php-fpm84"
}
const dir = "/private/tmp/flyenv-php/libs/" + origin
const exists = fs.existsSync
fs.existsSync = async path => path.includes("php-config") ? origin !== "static" : exists(path)
fs.readdir = async path => {
  if (path !== dir) throw Error(path)
  return ["xdebug.so", "redis.so", "README"]
}
export const exec = {
  async exec(command) {
    const config = row.phpConfig ?? row.path + "/bin/php-config"
    if (command !== '"' + config + '" --extension-dir') throw Error(command)
    if (origin === "static") throw Error("php-config not found")
    return { stdout: dir + "\n" }
  },
}
shell.openPath = async path => { record.opened = path }
record.loaded = []
record.metadata = []
const formula = name => "shivammathur/extensions/" + name + "@8.4"
homebrewUpgrade.catalogs = reactive({})
homebrewUpgrade.loadCatalog = async (names, key, installedOnly) => {
  record.metadata.push([names, key, installedOnly])
  homebrewUpgrade.catalogs[key] = {
    rows: {
      [formula("redis")]: {
        formula: formula("redis"), installedVersions: ["6.0.0", "6.1.0"],
        outdated: true, eligible: true, fingerprint: "fixture",
      },
    },
  }
}
export default {
  ...serviceBoundary,
  send(channel, method, item) {
    let response
    if (channel === "app-fork:php" && method === "fetchLoadedExtensions") {
      record.loaded.push(item.bin)
      response = window.failRefresh ? { code: 1, msg: "PHP process failed" } : {
        code: 0,
        data: ["core", "curl", "date", "dom", "filter", "hash", "json", "libxml", "openssl",
          "pdo", "pdo_sqlite", "random", "spl", "standard", "zlib", "zend opcache"].map(name => ({ name })),
      }
    } else if (channel === "app-fork:brew" && item === "8.4" &&
        method === (origin === "brew" ? "fetchAllPhpExtensions" : "fetchAllPhpExtensionsByPort")) {
      const names = ["apcu", "imagick", "redis", "xdebug", "yaml"]
      response = {
        code: 0, data: names.map(name => ({
          name, libName: origin === "brew" ? formula(name) : "php84-" + name, soname: name + ".so",
          extendPre: name === "xdebug" ? "zend_extension=" : "extension=",
        })),
      }
    } else return serviceBoundary.send(channel, method, item)
    return { then(done) { queueMicrotask(() => done(method, response)) } }
  },
}
