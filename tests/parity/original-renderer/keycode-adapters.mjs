import keycode from './src/render/components/Tools/KeycodeInfo/Module.ts'
export const AppToolModules = [keycode]
const outside = () => { throw Error('Outside the local Tools capture') }
export const AsyncComponentShow = outside, uuid = outside
export const MessageSuccess = text => { window.proofSuccess = text }
export default { _Confirm: outside }
