// Only the PHP boundaries are simulated. Keep Config.vue, commonItem, ConfSetup,
// Monaco and the debounce watcher from the pinned tree.
record.saved = []
record.calls = []
record.choices = []
delete files["php.ini.default"] // Fresh private macOS ini, no legacy backup
fs.writeFile = async (path, value) => {
  if (!path.endsWith("/php.ini")) throw Error(path)
  record.saved.push([path, value])
  files["php.ini"] = value
}
export const dialog = {
  async showOpenDialog(options) {
    record.choices.push(options)
    return record.choices.length === 1
      ? { canceled: true, filePaths: [] }
      : { canceled: false, filePaths: ["/private/tmp/flyenv-php/trust store.pem"] }
  },
}
export default {
  ...serviceBoundary,
  send(channel, method, item) {
    record.calls.push(method)
    return serviceBoundary.send(channel, method, item)
  },
}
