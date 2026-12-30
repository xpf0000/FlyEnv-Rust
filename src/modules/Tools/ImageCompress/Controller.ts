import { exportPreview as savePreview } from "../../../bridge/SelectedFiles"
import { signal } from "nsh"
import { FlyEnv } from "flyenv-native"
import { fail, notify } from "../../../core/Notification"
import type { ToolClient } from "../Client"
import type { ImageItem, ImagePreview } from "../Wire"

export const defaults = {
  fit: "cover", position: "centre", kernel: "cubic", format: "none", compressOpen: true,
  withoutEnlargement: true, withoutReduction: false, fastShrinkOnLoad: true,
  withMetadata: false, withIccProfile: "srgb", timeoutSeconds: 30,
  width: null, height: null, rotate: 0, flip: false, flop: false, blur: 0,
  sharpen: { sigma: 0 }, gamma: 1, grayscale: false, normalise: false, negate: false,
  modulate: { hue: 0, saturation: 1, brightness: 1 }, threshold: { enabled: false, value: 128 },
  opacity: 1, toColorspace: "srgb", trim: false,
  border: { enabled: false, width: 1, color: "#BDBDBD" },
  roundedCorners: { enabled: false, radius: 8 },
  jpeg: { quality: 80, progressive: true, chromaSubsampling: "4:2:0", mozjpeg: true },
  png: { quality: 80, compressionLevel: 6, adaptiveFiltering: true, palette: false },
  webp: { quality: 80, alphaQuality: 100, lossless: false, smartSubsample: true, effort: 4 },
  avif: { quality: 50, lossless: false, effort: 4 },
  texture: { enabled: false, type: "grid", color: "rgba(128,128,128,0.4)", size: 20, lineWidth: 1, dotSize: 3, intensity: 0.05, blendMode: "over", opacity: 0.3, angle: 0, scale: 1, customImage: "" },
  watermark: { enabled: false, type: "text", content: { text: "水印", fontSize: 44, color: "rgb(128,128,128)", opacity: 0.6, backgroundColor: "transparent" },
    imageOptions: { imagePath: "", width: null, height: null, opacity: 0.6 },
    position: { horizontal: "center", vertical: "middle", offsetX: 20, offsetY: 20 }, repeat: "single", spacing: 100 },
}

type Value = string | number | boolean | null
type Row = ImageItem & { result?: ImageItem }
type PreviewState = { path: string; busy?: boolean; value?: ImagePreview; error?: string }

const message = (error: unknown) => error instanceof Error ? error.message : String(error)
const emptyPreview: PreviewState = { path: "" }

function object(value: unknown): Record<string, unknown> {
  return value && typeof value === "object" && !Array.isArray(value) ? value as Record<string, unknown> : {}
}

function merge(fallback: unknown, saved: unknown): unknown {
  if (!fallback || typeof fallback !== "object") return saved === undefined ? fallback : saved
  return Object.fromEntries(Object.entries(fallback).map(([key, value]) => [key, merge(value, object(saved)[key])]))
}

function replace(source: unknown, keys: string[], value: Value): unknown {
  const [key, ...rest] = keys
  const fields = object(source)
  return key ? { ...fields, [key]: replace(fields[key], rest, value) } : value
}

export function createImageController(client: ToolClient) {
  const config = signal<unknown>(defaults)
  const rows = signal<Row[]>([])
  const loading = signal(true)
  const scanning = signal(false)
  const running = signal(false)
  const picking = signal(false)
  const overwrite = signal(false)
  const output = signal("")
  const backup = signal("")
  const error = signal("")
  const trial = signal("")
  const previews = signal<Record<string, PreviewState>>({})
  const generations = new Map<string, number>()
  const scanQueue: string[][] = []
  let initialized = false
  let pending = Promise.resolve()

  async function init() {
    if (initialized) {
      try { trial.set((await client.specific("imageCompressSettings", {})).trial) }
      catch (cause) { error.set(message(cause)) }
      return
    }
    initialized = true
    try {
      const saved = await client.specific("imageCompressSettings", {})
      config.set(merge(defaults, JSON.parse(saved.config)))
      trial.set(saved.trial)
    } catch (cause) {
      initialized = false
      error.set(message(cause))
    } finally {
      loading.set(false)
    }
  }

  function edit(key: string, value: Value) {
    if (loading()) return
    if (!value && (key === "watermark.enabled" || key === "texture.enabled")) {
      const kind = key.split(".")[0]
      generations.set(kind, (generations.get(kind) ?? 0) + 1)
      put(kind, emptyPreview)
    }
    const next = replace(config(), key.split("."), value)
    config.set(next)
    pending = pending.then(async () => { await client.specific("imageCompressSaveSettings", { config: JSON.stringify(next) }) })
      .catch(cause => error.set(message(cause)))
  }

  async function scan(paths: string[]) {
    if (!paths.length) return
    scanQueue.push(paths)
    if (scanning()) return
    scanning.set(true)
    error.set("")
    try {
      for (let selection = scanQueue.shift(); selection; selection = scanQueue.shift()) {
        try {
          const items = await client.specific("imageCompressList", { paths: selection })
          const seen = new Set(rows().map(item => item.path))
          const added = items.filter(item => !seen.has(item.path) && seen.add(item.path))
          rows.set([...rows(), ...added])
          const queue = added.filter(item => !item.error).values()
          async function fetchInfo() {
            for (const item of queue) {
              let result: ImageItem
              try {
                const [decoded] = await client.specific("imageCompressScan", { paths: [item.path] })
                if (!decoded || decoded.path !== item.path) throw new Error(item.path)
                result = decoded
              } catch (cause) {
                result = { ...item, error: message(cause) }
              }
              rows.set(rows().map(row => row.path === item.path ? result : row))
            }
          }
          await Promise.all([fetchInfo(), fetchInfo()])
        } catch (cause) {
          error.set(message(cause))
        }
      }
    } finally {
      scanning.set(false)
    }
  }

  async function choose<T>(action: () => Promise<T>): Promise<T | undefined> {
    if (picking()) return
    picking.set(true)
    try { return await action() }
    catch (cause) { error.set(message(cause)) }
    finally { picking.set(false) }
  }

  async function pickSources() {
    const paths = await choose(() => FlyEnv.chooseImageCompressPaths(true))
    if (paths) await scan(paths)
  }

  async function pickDirectory() {
    const destination = overwrite() ? backup : output
    const path = await choose(() => FlyEnv.chooseProjectDirectory())
    if (path) destination.set(path)
  }

  async function run(missing: string, started: string) {
    if (running() || scanning() || !rows().length || loading()) return
    const directory = overwrite() ? backup() : output()
    if (!directory) {
      error.set(missing)
      return
    }
    running.set(true)
    if (trial() === "available") notify(undefined, started)
    error.set("")
    const request = { directory, overwrite: overwrite(), config: JSON.stringify(config()), paths: rows().map(row => row.path) }
    rows.set(rows().map(row => ({ ...row, result: undefined })))
    function showResults(items: ImageItem[]) {
      const results = new Map(items.map(item => [item.path, item]))
      rows.set(rows().map(row => ({ ...row, result: results.get(row.path) })))
    }
    let finished = false
    let reported = 0
    async function poll() {
      const items = await client.specific("imageCompressProgress", {}).catch(() => undefined)
      if (finished || !items) return
      if (items.length > reported) {
        reported = items.length
        showResults(items)
      }
      timer = setTimeout(poll, 150)
    }
    let timer = setTimeout(poll, 150)
    try {
      const batch = await client.specific("imageCompressBatch", request)
      showResults(batch.items)
      if (batch.trial === "started") trial.set("running")
      void FlyEnv.showImageCompressOutput(directory, true).catch(fail)
    } catch (cause) {
      error.set(message(cause))
      const status = await client.specific("imageCompressSettings", {}).catch(() => undefined)
      if (status) trial.set(status.trial)
    } finally {
      finished = true
      clearTimeout(timer)
      running.set(false)
    }
  }

  const preview = (key: string) => previews()[key] ?? emptyPreview
  const put = (key: string, state: PreviewState) => previews.set({ ...previews(), [key]: state })
  async function render(key: string, kind: string, format: string, path: string) {
    const generation = (generations.get(key) ?? 0) + 1
    generations.set(key, generation)
    put(key, { path, busy: true })
    try {
      const value = await client.specific("imageCompressPreview", { path, kind, format, config: JSON.stringify(config()) })
      if (generations.get(key) === generation) put(key, { path, value })
    } catch (cause) {
      if (generations.get(key) === generation) put(key, { path, error: message(cause) })
    }
  }
  async function pickPreview(key: string, kind: string, format: string) {
    const selection = await choose(() => FlyEnv.chooseImageCompressPaths(false))
    if (selection?.[0]) await render(key, kind, format, selection[0])
  }
  async function exportPreview(value: ImagePreview) {
    const path = await choose(() => FlyEnv.chooseSavePath("flyenv-compress-test." + value.result.format, value.previewId))
    if (!path) return
    try {
      const saved = await savePreview(() => client.specific("imageCompressExport", { path, previewId: value.previewId }))
      if (!saved) return
      void FlyEnv.showImageCompressOutput(path, false).catch(fail)
    } catch (cause) { error.set(message(cause)) }
  }
  async function pickOverlay(key: string) {
    const path = await choose(() => FlyEnv.chooseImageWatermark())
    if (path) edit(key, path)
  }

  return {
    init, edit, config, rows, loading, scanning, running, picking, overwrite, output, backup, error, trial,
    get(key: string) { return key.split(".").reduce<unknown>((value, segment) => object(value)[segment], config()) },
    reveal(path: string) { void FlyEnv.showImageCompressOutput(path, false).catch(fail) },
    scan, pickSources, pickDirectory, run, preview, render, pickPreview, exportPreview, pickOverlay,
    remove(paths: Set<string>) { rows.set(rows().filter(row => !paths.has(row.path))) },
  }
}
export type Controller = ReturnType<typeof createImageController>
