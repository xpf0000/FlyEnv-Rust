import base64 from './src/render/components/Tools/Base64StringConverter/Module.ts'
import capturer from './src/render/components/Tools/Capturer/Module.ts'
import { reactive } from 'vue'
export const AppToolModules = [base64, capturer]
export const reactiveBind = reactive
export const SetupStore = () => ({ isActive: false })
const outside = () => { throw Error('Outside the local Tools capture') }
export const AsyncComponentShow = outside, uuid = outside, MessageSuccess = outside
export default { _Confirm: outside, send: outside }
