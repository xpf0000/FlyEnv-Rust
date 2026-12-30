import { mount, signal, Text, View } from "nsh"
import { Button } from "nsh/base"
import { Window } from "nsh/desktop"
import { VersionPreferencesStore, type VersionPreferences } from "../../src/core/Module/VersionPreferences"
import { originalJavaVersion } from "../../src/modules/Java/Version"
import { getNote, profile } from "../../src/modules/Nginx/Store"

const row = { installDir: "/tmp/installed", version: "1.2" }
const upgraded = { ...row, version: "1.3" }
const bin = "/tmp/installed/bin/service"
const id = (module: string) => JSON.stringify([module, row.version, bin, row.installDir])
const initial = (module: string): VersionPreferences => ({
  selected: "", dirs: [], notes: { [id(module)]: "desktop", "/other": "native" },
})

async function exercise() {
  const results: string[] = []
  for (const [name, versioned] of [["redis", false], ["bun", true]] as const) {
    let saved = initial(name)
    const store = new VersionPreferencesStore(name, {
      read: async () => saved,
      save: async value => saved = value,
    }, () => true, versioned)
    await store.load()
    results.push(store.note(bin, row), store.note(bin, upgraded) || "different")
    await store.saveNote(bin, "changed", row)
    results.push(saved.notes[id(name)])
    await store.forgetRemoved(bin, row)
    results.push(String(Object.keys(saved.notes).length), store.note("/other"))
  }
  for (const [path, plain] of [["\\\\?\\D:\\My SDK", "D:/My SDK"], ["\\\\?\\UNC\\server\\share\\SDK", "//server/share/SDK"]]) {
    const key = JSON.stringify(["bun", row.version, plain + "/bun.exe", plain])
    const win = { ...row, installDir: path }
    let saved: VersionPreferences = { dirs: [], selected: "", notes: { [key]: "original" } }
    const store = new VersionPreferencesStore("bun", {
      read: async () => saved, save: async value => saved = value,
    }, () => true, true)
    await store.load()
    const exe = path + "\\bun.exe"
    if (store.note(exe, win) !== "original" || store.note(exe, { ...win, version: "1.3" })) return "bad Windows path"
    await store.saveNote(exe, "next", win)
    if (saved.notes[key] !== "next" || Object.keys(saved.notes).length !== 1) return "duplicate note"
  }
  const source = JSON.stringify(["java", "1.8.0", bin, row.installDir])
  let prefs: VersionPreferences = { dirs: [], selected: "", notes: { [source]: "jdk8" } }
  const java = new VersionPreferencesStore("java", {
    read: async () => prefs, save: async value => prefs = value,
  }, () => true, true)
  java.originalNoteVersion = originalJavaVersion
  await java.load()
  const jdk = { ...row, version: "1.8.0_402" }
  if (java.note(bin, jdk) !== "jdk8" || java.note(bin, { ...jdk, installDir: "/tmp/other" })
      || java.note(bin, { ...jdk, unverified: true }) || java.note(bin, { ...jdk, version: "1.8.0_bad" })) return "bad identity"
  await java.saveNote(bin, "bound", jdk)
  if (java.note(bin, jdk) !== "bound" || java.note(bin, { ...jdk, version: "1.8.0_405" }) || prefs.notes[source]) return "bad edit"
  profile.set(initial("nginx"))
  results.push(getNote(bin, row), getNote(bin, upgraded) || "different")
  return results.join(" ")
}

function Probe() {
  const text = signal("")
  return (
    <View>
      <Button testID="exercise" onPress={() => { void exercise().then(result => text.set(result)) }}>
        <Text>Check notes</Text>
      </Button>
      <Text>{text()}</Text>
    </View>
  )
}
mount(() => <Window id="main">{Probe}</Window>)
