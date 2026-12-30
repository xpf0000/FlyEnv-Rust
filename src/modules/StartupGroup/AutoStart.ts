// The first eligible state owns startup. Neither a failed check nor a later
// settings change should start another check loop during this app lifetime.
export function createAutoStart(deps: {
  windows: boolean
  check(): Promise<boolean>
  start(interactive: boolean): Promise<boolean>
  schedule(callback: () => void, ms: number): () => void
}) {
  let handled = false
  let disposed = false
  let cancel: (() => void) | undefined

  const attempt = async () => {
    if (disposed) return
    if (!deps.windows) {
      let healthy = false
      try {
        healthy = await deps.check()
      } catch {
        // A background check never opens an installation prompt.
      }
      if (disposed) return
      if (!healthy) {
        cancel = deps.schedule(() => {
          cancel = undefined
          void attempt()
        }, 2000)
        return
      }
    }
    await deps.start(!deps.windows)
  }

  return {
    handled: () => handled || disposed,
    observe(enabled: boolean, ready: boolean, running: boolean) {
      if (handled || disposed || !enabled || !ready) return
      handled = true
      if (!running) void attempt()
    },
    dispose() {
      disposed = true
      cancel?.()
      cancel = undefined
    },
  }
}
