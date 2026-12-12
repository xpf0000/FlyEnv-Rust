// Observe the two native shell requests without launching Finder or a browser.
import { shell as closed } from "./fixture-adapters.mjs"
export * from "./fixture-adapters.mjs"
export const shell = {
  ...closed,
  async openExternal(url) { window.requestedWebUI = url },
  async openPath(directory) { window.requestedDataDir = directory },
}
