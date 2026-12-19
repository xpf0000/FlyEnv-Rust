import base64 from './src/render/components/Tools/Base64StringConverter/Module.ts'
import escapeHtml from './src/render/components/Tools/EscapeHTML/Module.ts'
import chmod from './src/render/components/Tools/ChmodCalculator/Module.ts'
import token from './src/render/components/Tools/TokenGenerator/Module.ts'

export const AppToolModules = [base64, escapeHtml, chmod, token].sort((a, b) => a.index - b.index)
const outside = () => { throw Error('Outside the local Tools capture') }
export const AsyncComponentShow = outside, uuid = outside
export const MessageSuccess = text => { window.proofSuccess = text }
export default { _Confirm: outside }
