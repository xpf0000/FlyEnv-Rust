import { mount, signal, Text, View } from "nsh"
import { Button } from "nsh/base"
import { Window } from "nsh/desktop"
import { DocumentController } from "../../src/core/Module/DocumentController"
import type { ConfigFile } from "../../src/bridge"

function deferred<T>() {
  let resolve!: (value: T) => void
  const promise = new Promise<T>((done) => {
    resolve = done
  })
  return { promise, resolve }
}
function DocumentProbe() {
  const result = signal("Running")
  async function verify() {
    const assert = (ok: boolean, message: string) => {
      if (!ok) throw Error(message)
    }
    const write = deferred<ConfigFile>()
    const read = deferred<ConfigFile>()
    let loads = 0
    let saves = 0
    let acceptsDiscard = false
    const events: string[] = []
    const file = { path: "one", revision: "r1", text: "first\r\n" }
    const a = new DocumentController({
      read: async () => (++loads === 1 ? file : read.promise),
      save: (_text, rev) => {
        saves++
        assert(rev === "r1", "expected original revision")
        return write.promise
      },
      fail: (e) => events.push(String(e)),
      saved: (doc) => events.push(doc.revision),
      discard: async () => acceptsDiscard,
    })
    const b = new DocumentController({
      read: async () => ({ ...file, path: "two" }),
      save: async () => {
        throw Error("conflict")
      },
      discard: async () => false,
      fail: (e) => events.push(String(e)),
      saved: () => events.push("unexpected success"),
    })
    await Promise.all([a.load(), b.load()])
    assert(a.draft() === "first\n" && !a.dirty(), "normalize line endings")
    a.draft.set("my change")
    const pending = a.save()
    await a.save()
    await a.load()
    a.draft.set("typed during save")
    write.resolve({ ...file, revision: "r2", text: "my change" })
    await pending
    assert(
      saves === 1 && loads === 1 && a.dirty() && a.draft() === "typed during save",
      "late save",
    )
    await a.load()
    assert(loads === 1 && a.dirty(), "cancel discard")
    acceptsDiscard = true
    const reload = a.load()
    await Promise.resolve()
    a.draft.set("newer input")
    read.resolve({ ...file, text: "server", revision: "r3" })
    await reload
    assert(a.draft() === "newer input" && a.file()?.revision === "r3", "late read")
    assert(!b.dirty() && b.file()?.path === "two", "independent documents")
    b.draft.set("edited")
    await b.save()
    assert(
      b.dirty() && b.file()?.revision === "r1" && events.join() === "r2,Error: conflict",
      "retain failed draft",
    )
    let exists = false
    const optional = new DocumentController({
      read: async () => {
        if (!exists) throw Error("missing")
        return file
      },
      missingMessage: e => e instanceof Error && e.message === "missing" ? "not initialized" : undefined,
      save: async () => { throw Error("unexpected save") },
      saved: () => { throw Error("unexpected success") },
      discard: async () => true,
      fail: e => events.push(String(e)),
    })
    await optional.load()
    assert(!optional.file() && !optional.dirty() && optional.missing() === "not initialized", "read-only missing file")
    exists = true
    await optional.load()
    assert(!optional.missing() && optional.file()?.path === "one", "initialized file is editable")
    optional.draft.set("keep")
    exists = false
    await optional.load()
    assert(optional.dirty() && optional.draft() === "keep" && !optional.missing(), "failed reload retains draft")
    result.set("Document contracts passed")
  }
  return (
    <View>
      <Button
        testID="exercise"
        onPress={() => void verify().catch((error) => result.set(String(error)))}
      >
        <Text>Run</Text>
      </Button>
      <Text>{result()}</Text>
    </View>
  )
}
mount(() => <Window id="main">{DocumentProbe}</Window>)
