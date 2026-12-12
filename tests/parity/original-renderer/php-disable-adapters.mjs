// IndexedDB lives in the same isolated session as the original renderer.
import localForage from "localforage"
window.candidates = () => localForage.getItem("app-php-disablefunctions")
record.saved = []
record.loaded = []
files["php.ini"] += "disable_functions = exec,hidden_fixture\n"
fs.writeFile = async (path, content) => {
  if (!path.endsWith("/php.ini")) throw Error(path)
  record.saved.push([path, content])
  files["php.ini"] = content
}
export default {
  ...serviceBoundary,
  send(channel, method, item, cached) {
    if (method !== "disableFunctionGet") return serviceBoundary.send(channel, method, item)
    if (channel !== "app-fork:php") throw Error(channel)
    const iniFile = item.path + "/php.ini"
    record.loaded.push([iniFile, cached])
    const list = files["php.ini"].match(/^disable_functions = (.+)$/m)[1].split(",")
    return {
      then(done) {
        queueMicrotask(() => done(method, { code: 0, data: { iniFile, list } }))
      },
    }
  },
}
