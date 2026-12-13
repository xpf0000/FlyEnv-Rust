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
const libraries = ["xdebug.so", "redis.so", "README"]
const exists = fs.existsSync
fs.existsSync = async path => path.includes("php-config") ? origin !== "static" : exists(path)
fs.readdir = async path => {
  if (path !== dir) throw Error(path)
  record.listings++
  return [...libraries]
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
record.listings = 0
record.queries = 0
record.terminal = []
record.ini = []
let output, finish
const channel = "NodePty:data:port-probe"
const cache = "/visual/cache/port-cmd.sh"
if (origin === "port") {
  files["port-cmd.sh"] = "##ARCH## ##ACTION## ##NAME##"
  const read = fs.existsSync
  fs.existsSync = async path => path === cache ? false : read(path)
  fs.writeFile = async (file, content) => {
    if (file !== cache || !/^-arm64 install php84-(apcu|yaml)$/.test(content)) throw Error(file + " " + content)
    record.terminal.push(content)
  }
  fs.chmod = async file => { if (file !== cache) throw Error(file) }
  window.startPortFixture = () => {
    AppStore().config.setup.proxy = { on: false }
    Object.assign(window.Server, { Static: "/visual/static", Cache: "/visual/cache", isArmArch: true })
  }
  window.completePort = () => {
    libraries.push("apcu.so")
    output(channel, "--->  Activating php84-apcu\r\n")
    finish("NodePty:exec", { code: 0 })
  }
}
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
  on(name) {
    if (name !== channel) throw Error(name)
    return { then(callback) { output = callback } }
  },
  off(name) {
    if (name === channel) {
      record.terminal.push("destroy")
      output = undefined
    }
  },
  send(channel, method, item, version, reportExitCode) {
    let response
    if (channel.startsWith("NodePty:") && origin === "port") {
      record.terminal.push(channel)
      if (channel === "NodePty:init") response = { code: 0, data: "port-probe" }
      else if (method !== "port-probe") throw Error(method)
      else if (channel === "NodePty:exec") {
        if (item[0] !== 'sudo -S "' + cache + '"' || reportExitCode !== false) throw Error(item)
        return { key: channel, then(done) {
          finish = done
          const name = record.terminal.findLast(entry => entry.startsWith("-arm64")).split(" ").pop()
          output("port-probe", "--->  Installing " + name + "\r\n")
        } }
      } else if (channel === "NodePty:resize" || channel === "NodePty:stop") response = { code: 0 }
      else throw Error(channel)
      return { then(done) { queueMicrotask(() => done(channel, response)) } }
    } else if (channel === "app-fork:php" && method === "extensionIni") {
      record.ini.push([item.libName, version.bin])
      return { then(done) { window.acknowledgeIni = () => done(method, { code: 0 }) } }
    } else if (channel === "app-fork:php" && method === "fetchLoadedExtensions") {
      record.loaded.push(item.bin)
      response = window.failRefresh ? { code: 1, msg: "PHP process failed" } : {
        code: 0,
        data: ["core", "curl", "date", "dom", "filter", "hash", "json", "libxml", "openssl",
          "pdo", "pdo_sqlite", "random", "spl", "standard", "zlib", "zend opcache"].map(name => ({ name })),
      }
    } else if (channel === "app-fork:brew" && item === "8.4" &&
        method === (origin === "brew" ? "fetchAllPhpExtensions" : "fetchAllPhpExtensionsByPort")) {
      record.queries++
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
