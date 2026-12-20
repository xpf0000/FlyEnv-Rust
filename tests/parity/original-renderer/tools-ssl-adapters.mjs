import ssl from './src/render/components/Tools/SSLMake/Module.ts'

export const AppToolModules = [ssl]
const outside = () => { throw Error('Outside the local SSLMake capture') }
export const AsyncComponentShow = outside, uuid = outside
export const MessageSuccess = outside, MessageError = outside
export default { _Confirm: outside }
