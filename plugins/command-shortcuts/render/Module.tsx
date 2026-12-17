import { ShortcutsPage } from "./Index"
import { attach } from "./transport"
import { releaseShortcuts } from "./manager"

export default function mountShortcuts(call: Parameters<typeof attach>[0]) {
  attach(call)
  releaseShortcuts()
  return <ShortcutsPage />
}
