const { writeFile } = require('node:fs/promises')
const path = require('node:path')
const { app, BrowserWindow } = require('electron')

async function readSettings(versionNotes) {
  const malformed = (key) => new Error(`Invalid ${key} in the copied FlyEnv settings`)
  const record = (value) => Object.prototype.toString.call(value) === '[object Object]'
  const open = indexedDB.open('localforage')
  const db = await new Promise((resolve, reject) => {
    let missing = false
    // A fresh profile may never have opened localForage. Abort creation in the copy.
    open.onupgradeneeded = () => {
      missing = true
      open.transaction.abort()
    }
    open.onsuccess = () => resolve(open.result)
    open.onerror = () => missing ? resolve(null) : reject(new Error('Could not open copied IndexedDB'))
    open.onblocked = () => reject(new Error('Copied IndexedDB is blocked'))
  })
  const read = (key) => new Promise((resolve, reject) => {
    if (!db) return resolve(null)
    const transaction = db.transaction('keyvaluepairs', 'readonly')
    // getAll distinguishes a missing key from a key containing a malformed wrapper.
    const request = transaction.objectStore('keyvaluepairs').getAll(IDBKeyRange.only(key), 1)
    transaction.onabort = () => reject(new Error('Could not read copied IndexedDB'))
    transaction.oncomplete = () => {
      if (request.result.length === 0) return resolve(null)
      const [saved] = request.result
      if (!record(saved) || (saved.expire !== undefined && !Number.isFinite(saved.expire))) {
        return reject(malformed(key))
      }
      // Match FlyEnv StorageGetAsync, including the rounded seconds and expiry boundary.
      if (saved.expire && Math.round(Date.now() / 1000) >= saved.expire) return resolve(null)
      if (!saved.data) return reject(malformed(key))
      resolve(saved.data)
    }
  })

  try {
    if (db && !db.objectStoreNames.contains('keyvaluepairs')) {
      throw new Error('Missing keyvaluepairs object store in copied localForage database')
    }
    if (versionNotes) {
      const key = 'flyenv-installed-version-notes'
      const notes = (await read(key)) ?? {}
      if (!record(notes) || Object.values(notes).some((note) => typeof note !== 'string')) {
        throw malformed(key)
      }
      return { format: key, version: 1, notes }
    }

    const modelsKey = 'flyenv-llama-cpp-models'
    const modelData = await read(modelsKey)
    const models = modelData ?? []
    if (!Array.isArray(models) || models.some((model) => !record(model))) throw malformed(modelsKey)

    const v2Key = 'flyenv-llama-cpp-settings-v2'
    const settingsV2 = await read(v2Key)
    if (settingsV2 !== null) {
      if (!record(settingsV2) || settingsV2.schemaVersion !== 2 ||
          !record(settingsV2.service) || !record(settingsV2.modelProfiles) ||
          !Number.isInteger(settingsV2.revision)) {
        throw malformed(v2Key)
      }
      return { models, settingsV2, legacySettings: null }
    }
    const legacyKey = 'flyenv-llama-cpp-settings'
    const legacySettings = await read(legacyKey)
    if (legacySettings !== null && !record(legacySettings)) throw malformed(legacyKey)
    return { models, settingsV2, legacySettings }
  } finally {
    db?.close()
  }
}

function omitPrivateFields(key, value) {
  if (/^(?:license|licence|pid|apiKey|hfToken|password|authorization|secret|token)$/i.test(key)) {
    return undefined
  }
  // The original reserves these launch flags. Text containing inline credentials cannot be replayed.
  if (key === 'extraArgsText' && typeof value === 'string' &&
      /(?:^|\s)--?(?:api-key|hf-token|hft)(?:=|\s|$)/i.test(value.replace(/["']/g, ''))) {
    return ''
  }
  return value
}

async function main() {
  const [, , session, output, mode] = process.argv
  const versionNotes = mode === 'version-notes'
  app.setPath('userData', session)
  app.setPath('sessionData', session)
  app.commandLine.appendSwitch('disable-background-networking')
  app.on('window-all-closed', () => {})
  await app.whenReady()

  const page = path.join(session, 'export.html')
  await writeFile(page, '<meta http-equiv="Content-Security-Policy" content="default-src \'none\'">')
  const window = new BrowserWindow({
    show: false,
    webPreferences: { sandbox: true, nodeIntegration: false, contextIsolation: true },
  })
  try {
    await window.loadFile(page)
    const settings = await window.webContents.executeJavaScript(`(${readSettings})(${versionNotes})`)
    await writeFile(output, JSON.stringify(settings, versionNotes ? null : omitPrivateFields), {
      flag: 'wx', mode: 0o600,
    })
  } finally {
    window.destroy()
  }
}

main().then(() => app.quit()).catch((error) => {
  console.error(error.message)
  app.exit(1)
})
