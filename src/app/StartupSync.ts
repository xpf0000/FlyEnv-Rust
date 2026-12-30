import { signal } from "nsh"

// App.vue initializes modules first and waits for the hosts attempt before
// considering automatic startup. A failed hosts write does not cancel startup.
export function createStartupSync(required: boolean) {
  const ready = signal(!required)
  let operation: Promise<void> | undefined
  return {
    ready,
    opened(synchronize: () => Promise<unknown>, report: (error: unknown) => void) {
      if (!required) return Promise.resolve()
      return operation ??= Promise.resolve().then(synchronize).catch(report).then(() => ready.set(true))
    },
  }
}
