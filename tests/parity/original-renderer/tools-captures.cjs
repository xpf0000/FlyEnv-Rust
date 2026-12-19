const assert = require('node:assert/strict')
const fs = require('node:fs')
const path = require('node:path')
module.exports = async ({root,w,js,until,wait}) => {
  w.setContentSize(1200,800)
  async function open(tool,selector){
    await w.loadFile(path.join(root,'capture-build/index.html'),{query:{tool}})
    await until(`!!document.querySelector(${JSON.stringify(selector)})`)
  }
  async function type(selector,index,value){
    await js(`{const f=document.querySelectorAll(${JSON.stringify(selector)})[${index}];f.value=${JSON.stringify(value)};f.dispatchEvent(new Event('input',{bubbles:true}));}`)
  }
  async function shot(name){
    await wait(350)
    const boxes=await js(`['.el-tree','.host-edit.tools','.host-edit.tools .el-card','.host-edit.tools textarea','.host-edit.tools input'].map(s=>{const n=document.querySelector(s);if(!n)return null;const {x,y,width,height}=n.getBoundingClientRect();return [s,x,y,width,height]})`)
    console.log(name,JSON.stringify(boxes))
    fs.writeFileSync(path.join(root,'original-tools-'+name+'.png'),(await w.webContents.capturePage()).toPNG())
  }
  const boxes='.host-edit.tools textarea'
  await open('base64-string-converter',boxes)
  await type(boxes,0,'😀');await type(boxes,2,'Z#g==')
  await js("document.querySelectorAll('.host-edit.tools .el-switch')[0].click();document.querySelectorAll('.host-edit.tools .el-switch')[1].click()")
  await until("Array.from(document.querySelectorAll('.host-edit.tools textarea'),n=>n.value).join('|') === '😀|8J-YgA|Z#g==|f'")
  await shot('base64')
  await open('url-encode',boxes);await type(boxes,2,'a%2Bb')
  await until("Array.from(document.querySelectorAll('.host-edit.tools textarea'),n=>n.value).join('|') === 'Hello world :)|Hello%20world%20%3A)|a%2Bb|a+b'")
  await shot('uri')
  const inputs='.host-edit.tools input'
  await open('url-parse',inputs)
  await type(inputs,0,'https://user:pass@[::1]:3000/a?tag=one&tag=two&space=a+b')
  await until("Array.from(document.querySelectorAll('.host-edit.tools input'),n=>n.value).includes('a b')")
  const values=await js("Array.from(document.querySelectorAll('.host-edit.tools input'),n=>n.value)")
  for (const value of ['https:','user','pass','[::1]','3000','/a','tag','two','space','a b']) assert.ok(values.includes(value),value)
  await shot('url')
  await require('./tools-timestamp-captures.cjs')({root,w,js,until,wait})
}
