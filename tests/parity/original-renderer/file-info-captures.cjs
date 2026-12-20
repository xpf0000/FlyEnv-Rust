const fs = require('node:fs')
const path = require('node:path')
const crypto = require('node:crypto')
module.exports = async ({root,w,js,until,wait}) => {
  const file = fs.readFileSync(path.join(root,'source.txt'),'utf8').trim()
  const fixture = {path:file,stat:fs.statSync(file)}
  const bytes = fs.readFileSync(file)
  for (const name of ['md5','sha1','sha256','sha512','sha512Base64'])
    fixture[name] = crypto.createHash(name.replace('Base64','')).update(bytes).digest(name.endsWith('Base64')?'base64':'hex')
  for (const [width,theme,lang,title] of [[1200,'light','en','File Info'],[800,'dark','zh','文件信息']]) {
    w.setContentSize(width,800)
    await w.loadFile(path.join(root,'capture-build/index.html'),{query:{tool:'home',width:String(width),theme,lang}})
    await until('document.body.innerText.includes('+JSON.stringify(title)+')')
    await js(`window.fixture=${JSON.stringify(fixture)};[...document.querySelectorAll('*')].reverse().find(n=>n.textContent.trim()==='${title}').click()`)
    await until("!!document.querySelector('#selectDir')")
    for (const state of ['empty','result','top']) {
      if(state==='result') {
        await js("document.querySelector('#selectDir').click()")
        await until("document.body.innerText.includes(window.fixture.md5)")
      }
      if(state==='top') await js("document.querySelector('#FileInfoDroper').scrollTop=document.querySelector('#FileInfoDroper').clientHeight")
      await wait(750)
      console.log(width,state,await js(`JSON.stringify([...document.querySelectorAll('#FileInfoDroper,#selectDir,.info-wapper,.el-descriptions__title,tr:nth-child(-n+2) td,tr:first-child th')].map(n=>[n.className,n.getBoundingClientRect()]))`))
      fs.writeFileSync(path.join(root,`original-tools-file-info-${width}-${state}.png`),(await w.webContents.capturePage()).toPNG())
    }
  }
}
