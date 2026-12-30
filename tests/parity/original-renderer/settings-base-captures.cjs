const fs = require("node:fs"), path = require("node:path"), assert = require("node:assert/strict")
module.exports = async ({root,w,js,until,wait}) => {
  for (const [width,height,theme,lang] of [[1200,800,"light","en"],[800,600,"dark","zh"],[959,720,"light","zh"],[960,720,"light","en"],[1519,934,"dark","en"]]) {
    w.setContentSize(width,height)
    await w.loadFile(path.join(root,"capture-build","index.html"),{query:{theme,lang}})
    const capture = async state => {
      await wait(360)
      console.log("general",width,state,JSON.stringify(await js("inspectBase()")))
      fs.writeFileSync(path.join(root,"original-general-"+width+"-"+state+".png"),(await w.webContents.capturePage()).toPNG())
    }
    const help = async (selector, state) => {
      const [x,y] = await js(`(() => {
        const box = document.querySelector(${JSON.stringify(selector)}).getBoundingClientRect()
        return [Math.floor(box.x+box.width/2), Math.floor(box.y+box.height/2)]
      })()`)
      w.webContents.sendInputEvent({type:"mouseMove",x,y})
      await until('document.querySelector(".el-popper[aria-hidden=false]")')
      await wait(400)
      const tip = await js(`(() => {
        const node = document.querySelector(".el-popper[aria-hidden=false]")
        const {x,y,width,height} = node.getBoundingClientRect()
        const css = getComputedStyle(node)
        return {x,y,width,height,text:node.textContent.trim(), placement:node.dataset.popperPlacement,
          color:css.color,background:css.backgroundColor,lineHeight:css.lineHeight}
      })()`)
      console.log("help",width,state,JSON.stringify(tip))
      fs.writeFileSync(path.join(root,"original-general-"+width+"-"+state+".png"),(await w.webContents.capturePage()).toPNG())
      w.webContents.sendInputEvent({type:"mouseMove",x:2,y:2})
      await wait(650)
    }
    const menu = async (index, state) => {
      const toggle = 'document.querySelectorAll(".setup-common .el-select__wrapper")['+index+'].click()'
      await js(toggle)
      await until('document.querySelector(".el-popper[aria-hidden=false] .el-select-dropdown__item")')
      await wait(400)
      const popup = await js(`(() => {
        const node = document.querySelector(".el-popper[aria-hidden=false]")
        const {x,y,width,height} = node.getBoundingClientRect()
        const items = [...node.querySelectorAll(".el-select-dropdown__item")]
        const options = items.map(el => el.innerText.trim())
        const selected = items.findIndex(el => el.classList.contains("is-selected"))
        const row = items[selected].getBoundingClientRect()
        return {x,y,width,height,options,selected,row:[row.x,row.y,row.width,row.height]}
      })()`)
      console.log("menu",width,state,JSON.stringify(popup))
      fs.writeFileSync(path.join(root,"original-general-"+width+"-"+state+".png"),(await w.webContents.capturePage()).toPNG())
      await js(toggle)
      await until('!document.querySelector(".el-popper[aria-hidden=false]")')
      await wait(350)
    }
    await until('document.querySelector(".setup-menu li")')
    await js('document.querySelector(".setup-menu li").click()')
    await until('document.querySelectorAll(".el-switch").length === 8 && document.querySelectorAll(".app-ai-btn").length === 2')
    await capture("top")
    if (width === 1200 || width === 800) {
      await help(".plant-title button","settings-language-refresh")
      await help(".plant-title > button","settings-language-folder")
      for (const [i, field] of ["use-proxy","fast-proxy","proxy"].entries()) {
        await help(".proxy-set .el-form-item:nth-child("+(i+1)+") .el-form-item__label span","settings-"+field+"-label")
      }
      await menu(0,"language-menu")
      await menu(1,"theme-menu")
      const scroll = y => js('document.querySelector(".main-block .el-scrollbar__wrap").scrollTop=' + y)
      await scroll(432)
      await capture("middle")
      await menu(2,"brew-menu")
      await menu(3,"macports-menu")
      await help(".force-start-plant svg","force-start-help")
      await scroll(0)
      const button = n => js('document.querySelectorAll(".proxy-set button")['+n+'].click()')
      await button(0)
      await button(3)
      await capture("both")
      await button(2)
      await js('var quick = document.querySelector(".proxy-set .el-input input");quick.value = " 127.0.0.1:8090 ";quick.dispatchEvent(new Event("input"))')
      await button(1)
      await button(1)
      assert.ok((await js("window.copied")).startsWith('export https_proxy="http://127.0.0.1:8090" http_proxy='))
      await capture("quick")
    }
    await js('document.querySelector(".main-block .el-scrollbar__wrap").scrollTop=3000;document.querySelector(".setup-common").scrollTop=3000')
    await capture("bottom")
    if (width === 800 || width === 1200) {
      await help(".setup-common > .row-2:nth-last-child(3) .col:first-child .plant-title svg","auto-launch-help")
      await help(".setup-common > .row-2:nth-last-child(3) .col:last-child .plant-title svg","auto-start-help")
      await help(".row-2:has(.el-radio-group) .col:first-child .plant-title svg","auto-hide-help")
      await help(".row-2:has(.el-radio-group) .col:last-child .plant-title svg","tray-style-help")
      await js('[...document.querySelectorAll(".setup-common .brew-src > button")].at(-1).click()')
      await until('document.querySelectorAll(".setup-common textarea[readonly]").length === 2')
      await js('document.querySelector(".main-block .el-scrollbar__wrap").scrollTop=595')
      await wait(450)
      const boxes = await js(`(() => {
        const panel = document.querySelector(".setup-common textarea").closest(".mt-4")
        const nodes = [...panel.querySelectorAll("p, textarea, button"), panel.nextElementSibling]
        return nodes.map(node => {
          const {x,y,width,height} = node.getBoundingClientRect()
          const style = getComputedStyle(node)
          return {x,y,width,height,text:node.innerText.trim(),font:style.fontSize,line:style.lineHeight,
            resize:style.resize,minHeight:style.minHeight,
            color:style.color,background:style.backgroundColor,padding:style.padding}
        })
      })()`)
      console.log("preview",width,"preview",JSON.stringify(boxes))
      fs.writeFileSync(path.join(root,"original-general-"+width+"-preview.png"),(await w.webContents.capturePage()).toPNG())
      const drag = async (index, dy) => {
        const area = 'document.querySelectorAll(".setup-common textarea")['+index+']'
        const [x,y] = await js(`(() => {
          const box = ${area}.getBoundingClientRect()
          // The outer Element Plus scroll thumb covers the last few pixels.
          return [Math.floor(box.right-12), Math.floor(box.bottom-12)]
        })()`)
        w.webContents.sendInputEvent({type:"mouseMove",x,y})
        w.webContents.sendInputEvent({type:"mouseDown",x,y,button:"left",clickCount:1})
        await wait(90)
        for (let i=1; i<=8; i++) {
          w.webContents.sendInputEvent({type:"mouseMove",x,y:y+dy*i/8,button:"left",clickCount:1,modifiers:["leftButtonDown"]})
          await wait(40)
        }
        w.webContents.sendInputEvent({type:"mouseUp",x,y:y+dy,button:"left",clickCount:1})
        await wait(120)
        return js('[...document.querySelectorAll(".setup-common textarea")].map(el=>el.getBoundingClientRect().height)')
      }
      console.log("resize",width,"preview",JSON.stringify([await drag(0,32), await drag(1,-120)]))
    }
  }
}
