// Standalone workers have no access to the desktop extension or its system picker.
export { request, BackendError } from "./transport"
export const FlyEnv = {
  async chooseConfigDirectory(_path: string): Promise<string> {
    throw new Error("Picker unavailable")
  },
}
