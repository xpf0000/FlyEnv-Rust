// Standard alphabet and zero-valued unused bits, equivalent to encoding the decoded bytes again.
export function canonicalPayload(text: string) {
  const data = text.replace(/^data:.*?;base64,/, "").replace(/\s/g, "")
  if (data.length % 4 || !/^[A-Za-z0-9+/]*={0,2}$/.test(data)) return null
  if (data.endsWith("==")) return /[AQgw]==$/.test(data) ? data : null
  if (data.endsWith("=") && !/[AEIMQUYcgkosw048]=$/.test(data)) return null
  return data
}

export function droppedPath(uris: string[]) {
  const uri = uris.find(value => value.startsWith("file:///"))
  if (!uri) return
  try { return decodeURIComponent(uri.slice(7)) } catch { return }
}

export function fileReader(read: (path?: string) => Promise<string | null>,
  update: (value: string) => void, error: (reason: unknown) => void) {
  let generation = 0
  return {
    dispose() { generation++ },
    async load(path?: string) {
      const request = ++generation
      try {
        const url = await read(path)
        if (request === generation && url !== null) update(url)
      } catch (reason) {
        if (request === generation) error(reason)
      }
    },
  }
}
