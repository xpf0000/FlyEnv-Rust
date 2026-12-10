const fs = require("node:fs")
const path = require("node:path")
const assert = require("node:assert/strict")

module.exports = async ({root,w,until,js,wait}) => {
  const group=JSON.parse(fs.readFileSync(path.join(root,"startup-fixture.json"))).groups[0]
  w.setContentSize(1200,800)
  await w.loadFile(path.join(__dirname,"capture-build/index.html"))
  await until('document.querySelector("input")?.value === '+JSON.stringify(group.name))
  const snap=async name=>fs.writeFileSync(path.join(root,"original-startup-group-"+name+".png"),(await w.webContents.capturePage()).toPNG())
  const button = async label => js('Array.from(document.querySelectorAll(".el-dialog__footer button")).find(b=>b.textContent.trim()==='+JSON.stringify(label)+')?.click()')
  await until('document.querySelector(".el-dialog").getBoundingClientRect().width > 500')
  await wait(500)
  await snap("information")
  await button("Next")
  await until('document.querySelector(".el-collapse")')
  await button("Next")
  await until('document.querySelectorAll(".startup-group-drag-handle").length===2')
  await wait(150)
  await snap("order")
  const order = ()=>js('Array.from(document.querySelectorAll(".startup-group-drag-handle"),e=>e.parentElement.innerText)')
  const before=await order()
  const boxes=await js('Array.from(document.querySelectorAll(".startup-group-drag-handle"),e=>{const r=e.getBoundingClientRect();return {x:Math.floor(r.x+r.width/2),y:Math.floor(r.y+r.height/2)}})')
  const [a,b]=boxes
  const mouse=(type,x,y)=>w.webContents.sendInputEvent({type,x,y,...(type==="mouseMove"?{modifiers:["leftButtonDown"]}:{button:"left",clickCount:1})})
  mouse("mouseMove",b.x,b.y);mouse("mouseDown",b.x,b.y);await wait(120)
  for(let n=1;n<=14;n++){mouse("mouseMove",b.x,Math.round(b.y+(a.y-8-b.y)*n/14));await wait(30)}
  mouse("mouseUp",a.x,a.y-8)
  await wait(300)
  let input = "Electron mouse events"
  if ((await order())[0].includes("MongoDB")) {
    input = "DOM HTML5 DragEvent and DataTransfer to the original Sortable handlers"
    // Offscreen Chromium does not always synthesize the HTML5 payload for a host mouse drag.
    // Drive the same live Sortable handlers with a DragEvent and DataTransfer in that case.
    await js(`(async()=>{
      const pause=ms=>new Promise(done=>setTimeout(done,ms))
      const handles=[...document.querySelectorAll(".startup-group-drag-handle")]
      const [dest,source]=handles.map(e=>e.parentElement)
      const from=handles[1].getBoundingClientRect(), to=handles[0].getBoundingClientRect()
      const point=(r)=>({clientX:r.x+r.width/2,clientY:r.y+r.height/2})
      const dataTransfer=new DataTransfer()
      const event=(target,type,xy)=>target.dispatchEvent(new DragEvent(type,{bubbles:true,cancelable:true,dataTransfer,...xy}))
      handles[1].dispatchEvent(new PointerEvent("pointerdown",{bubbles:true,pointerType:"mouse",isPrimary:true,button:0,buttons:1,...point(from)}))
      event(source,"dragstart",point(from));await pause(120)
      for(let i=0;i<5;i++){event(dest,"dragenter",point(to));event(dest,"dragover",point(to));await pause(55)}
      event(dest,"drop",point(to));event(source,"dragend",point(to));await pause(150)
    })()`)
  }
  const after=await order()
  assert.ok(before[0].includes("MongoDB") && after[0].includes("Redis"),JSON.stringify({before,after}))
  await button("Save")
  await until("!!window.savedGroup")
  const saved=await js("window.savedGroup")
  assert.deepEqual(saved.items.map(i=>i.id),group.items.map(i=>i.id).reverse())
  assert.equal(saved.name,group.name)
  console.log("Original GroupEditor valid draft and saved reversed persisted IDs",JSON.stringify({input,name:saved.name,items:saved.items.map(i=>i.module)}))
}
