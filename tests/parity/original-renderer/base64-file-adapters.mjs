import converter from './src/render/components/Tools/Base64FileConverter/Module.ts'
export const AppToolModules = [converter]
const outside = () => { throw Error('Outside the local Tools capture') }
export const AsyncComponentShow = outside, uuid = outside
export const MessageSuccess = text => { window.proofSuccess = text }
export default { _Confirm: outside }
export const MessageError = outside, fileSelect = outside
