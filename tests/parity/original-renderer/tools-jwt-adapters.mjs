import jwt from './src/render/components/Tools/JWT/Module.ts'

export const AppToolModules = [jwt]
const outside = () => { throw Error('Outside the local JWT capture') }
export const AsyncComponentShow = outside, uuid = outside
export const MessageSuccess = text => { window.proofSuccess = text }
export default { _Confirm: outside }
