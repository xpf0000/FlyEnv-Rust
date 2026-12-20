import assert from 'node:assert/strict'
import {registerHooks} from 'node:module'
const responses=[]
globalThis.testWrites = []
globalThis.testNotices = responses
registerHooks({
  resolve(specifier,ctx,next) {
    if (specifier.endsWith("/ModuleClient")) return {shortCircuit:true,url:"data:text/javascript,export class ModuleClient {}"}
    if (specifier==='nsh') return {shortCircuit:true,url:'data:text/javascript,export const Clipboard={writeText:()=>globalThis.testWrites.shift()},effect=()=>{}'}
    if (specifier.endsWith('/Notification')) return {shortCircuit:true,url:'data:text/javascript,export const notify=(...args)=>globalThis.testNotices.push(args),fail=e=>globalThis.testNotices.push(e.message)'}
    return next(specifier,ctx)
  },
})
const {copyValue}=await import('file://'+process.cwd()+'/src/modules/Tools/Client.ts')
globalThis.testWrites.push(Promise.resolve('failed'))
copyValue('KeyA','success')
await Promise.resolve()
assert.deepEqual(responses,[['clipboardError',undefined,true]])
globalThis.testWrites.push(Promise.reject(new Error('denied')))
copyValue('','success')
await Promise.resolve()
assert.equal(responses[1],'denied')
assert.equal(responses.length,2)
console.log("K.D3 failed and rejected writes never report success")
