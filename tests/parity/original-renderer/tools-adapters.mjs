import urlEncode from './src/render/components/Tools/UrlEncode/Module.ts'
import base64 from './src/render/components/Tools/Base64StringConverter/Module.ts'
import urlParse from './src/render/components/Tools/URLParse/Module.ts'

// Register the same three built-ins present in this native delivery.
export const AppToolModules = [urlEncode, base64, urlParse].sort((a,b) => a.index-b.index)
const outside = () => {throw Error('Outside the read-only converter capture')}
export const AsyncComponentShow = outside, MessageSuccess = outside, uuid = outside
export default {_Confirm:outside}
