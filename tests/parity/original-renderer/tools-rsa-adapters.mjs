import encryption from './src/render/components/Tools/RSAKeyGenerator/Module.ts'

export const AppToolModules = [encryption]
const outside = () => { throw Error('Outside the local RSA capture') }
export const AsyncComponentShow = outside, uuid = outside
export const MessageSuccess = text => { window.proofSuccess = text }
export default { _Confirm: outside }
