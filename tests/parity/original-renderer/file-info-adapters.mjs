import converter from './src/render/components/Tools/FileInfo/Module.ts'
export const AppToolModules = [converter]
const outside = () => { throw Error('Outside the local Tools capture') }
export const AsyncComponentShow = outside, uuid = outside
export const MessageSuccess = text => { window.proofSuccess = text }
export default { _Confirm: outside }
export const MessageError = outside, fileSelect = outside
export {formatBytes} from './src/render/util/Index.ts'
import {fs,dialog} from './fixture-adapters.mjs'
dialog.showOpenDialog = async () => ({filePaths:[window.fixture.path]})
fs.stat = async () => window.fixture.stat
fs.getFileHash = async (_, id) => window.fixture[id]
