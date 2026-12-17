// Standalone entry. The packaged host supplies only this installation's worker.
type Invoke = (input: unknown) => Promise<{ build: string; reply: { error?: string; value?: unknown } }>
let invoke: Invoke | undefined
export function attach(call: Invoke) {
  invoke = call
}
export class BackendError extends Error {
  constructor(readonly code: string) {
    super(code)
  }
}
export async function request<T>(route: string, input: unknown): Promise<T> {
  if (route !== "plugins.shortcuts" || !invoke) throw new Error("Inactive")
  const { build, reply } = await invoke(input)
  if (build !== "__BUILD__") throw new Error("Wrong worker version")
  if (reply.error) throw new BackendError(reply.error)
  return reply.value as T
}
