import { FlyEnv } from "flyenv-native"
import { type BackendError, nativeFailure } from "./index"

type Resume = (ticket: string, cancel: boolean) => Promise<string | null>
type Choose = (error: BackendError, resume: Resume) => Promise<string | null>

let choose: Choose | undefined
export function onSelectedFileChoice(owner: Choose) {
  choose = owner
}

// Resume is intentionally separate from the picker. A denied operation
// has exactly one target and never presents a second selection dialog.
export const resumeNative: Resume = async (ticket, cancel) => {
  try { return await FlyEnv.resumeSelectedFile(ticket, cancel) }
  catch (failure) { throw nativeFailure(failure) }
}

async function resumeSelection(cause: unknown, resume: Resume) {
  const error = nativeFailure(cause)
  if (error.code !== "windowsPickedFileChoice" || !choose) throw error
  return choose(error, async (ticket, cancel) => {
    try { return await resume(ticket, cancel) }
    catch (failure) { throw nativeFailure(failure) }
  })
}

export async function importSelected(pick: () => Promise<string | null>, resume = resumeNative) {
  try { return await pick() } catch (error) { return resumeSelection(error, resume) }
}

export async function exportPreview(write: () => Promise<boolean>, resume = resumeNative) {
  try { return await write() } catch (error) {
    return (await resumeSelection(error, resume)) !== null
  }
}
