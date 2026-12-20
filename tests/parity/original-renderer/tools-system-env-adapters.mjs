import env from './src/render/components/Tools/SystenEnv/Module.ts'
import IPC, {fs, I18nT as t} from './fixture-adapters.mjs'
import {ElMessageBox} from 'element-plus'
export {AsyncComponentSetup, AsyncComponentShow} from './src/render/util/AsyncComponent.ts'
export const AppToolModules = [env]
export const uuid = () => {throw Error('Outside SystemEnv')}
export const MessageError = uuid, MessageSuccess = uuid
const files = ['/tmp/flyenv-system-env-proof/.zshrc', '/etc/paths', '/etc/profile']
IPC.send = (channel,method) => {
  if (method !== 'systemEnvFiles') throw Error(method)
  return {then:fn=>fn('fixture',{data:files})}
}
IPC.off = () => {}
fs.existsSync = file => files.includes(file)
fs.readFile = async file => file === files[0] ? 'export SAMPLE=one\n' : '/usr/local/bin\n/System/Cryptexes/App/usr/bin\n/usr/bin\n/bin\n/usr/sbin\n/sbin\n'
export default {
  ConfirmWarning: content => ElMessageBox.confirm(content,t('base.delAlertTitle'),{
    type:'warning',confirmButtonText:t('base.confirm'),cancelButtonText:t('base.cancel'),closeOnClickModal:false
  })
}
