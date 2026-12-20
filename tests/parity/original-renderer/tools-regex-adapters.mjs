import regex from './src/render/components/Tools/RegexTester/Module.ts'

export const AppToolModules = [regex]
const outside = () => { throw Error('Outside the local RegexTester capture') }
export const AsyncComponentShow = outside, uuid = outside
export const MessageSuccess = text => { window.proofSuccess = text }
export default { _Confirm: outside }
