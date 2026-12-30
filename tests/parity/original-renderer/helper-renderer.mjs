import { createApp, h } from "vue"
import ElementPlus, { ElConfigProvider, ElMessage } from "element-plus"
import zh from "element-plus/es/locale/lang/zh-cn"
import en from "element-plus/es/locale/lang/en"
import "element-plus/dist/index.css"
import "element-plus/theme-chalk/dark/css-vars.css"
import "./src/render/components/YbBaseDialog/index.vue?vue&type=style&index=0&lang.css"
import "./src/render/index.scss"
import "./src/render/style/index.scss"
import "./src/render/style/dark.scss"
import "./src/render/style/light.scss"
import Setup from "./src/render/components/Setup/Index.vue"
import { AppStore, I18nT, terminalTrace } from "./helper-adapters.mjs"
import { FlyEnvHelperSetup } from "./src/render/components/FlyEnvHelper/setup.ts"
import { MessageError, MessageSuccess, MessageWarning } from "./src/render/util/Element.ts"
import OriginalStore from "./src/render/store/helper.ts"
import Choice from "./src/render/components/Setup/WindowsElevationMethod/Choice.vue"
import { AsyncComponentShow } from "./src/render/util/AsyncComponent.ts"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import Symbols from "./src/render/components/VueSvgIcon/svg.vue"
const platform = new URLSearchParams(location.search).get("platform") || "macos"
const theme = new URLSearchParams(location.search).get("theme")
document.documentElement.className = theme
document.documentElement.lang = theme === "dark" ? "zh" : "en"
const context = new URLSearchParams(location.search).get("context")
window.Server = { isMacOS:platform === "macos", isWindows:platform === "windows", isLinux:platform === "linux",
  WindowsProcessElevated: context === "elevated" }
window.need = () => OriginalStore.showNeedInstallDialog("helper_pipe_unreachable")
window.selectTerminalPrompt = () => {
  const t = FlyEnvHelperSetup.execXTerm.xterm
  t.select(0, 0, 4)
  return t.getSelection()
}
window.copyTerminalSelection = (select = true, shiftKey = false) => {
  const t = FlyEnvHelperSetup.execXTerm.xterm
  if (select) t.select(0,0,4)
  const selected = t.getSelection()
  t.textarea.dispatchEvent(new KeyboardEvent("keydown", {code:"KeyC", key:shiftKey ? "C" : "c", ctrlKey:true, shiftKey, bubbles:true}))
  t.clearSelection()
  return selected
}
window.copyTerminalRows = (row, length, offset = 0, shiftKey = false) => {
  const t = FlyEnvHelperSetup.execXTerm.xterm
  t.select(offset % t.cols, row + Math.floor(offset / t.cols), length)
  return window.copyTerminalSelection(false, shiftKey)
}
window.copyAcrossWrap = () => {
  const t = FlyEnvHelperSetup.execXTerm.xterm
  // Match the 96 columns measured in the GTK installer. All screenshots
  // and regular copy assertions have already used the original viewport.
  t.resize(96, t.rows)
  return {cols:t.cols, wrapped:t.buffer.active.getLine(2)?.isWrapped,
    text:window.copyTerminalRows(1, 2, 95, true)}
}
window.selectionView = () => {
  const t = FlyEnvHelperSetup.execXTerm.xterm
  const body = document.querySelector(".installing .el-dialog__body")
  const screen = t.element.querySelector(".xterm-screen").getBoundingClientRect()
  return {x:screen.x, y:screen.y, cell:screen.width/t.cols, scroll:body.scrollTop, selected:t.getSelection()}
}
window.helperTerminal = (type = false) => {
  const t = FlyEnvHelperSetup.execXTerm.xterm
  if (type) t.input("x")
  const {fontFamily,fontSize,lineHeight,cursorBlink,cursorWidth,cursorStyle,scrollback,theme} = t.options
  const buffer = t.buffer.active
  const content = Array.from({length:buffer.length},(_,i) => {
    const row = buffer.getLine(i)
    return (row.isWrapped ? "" : "\n") + row.translateToString(!buffer.getLine(i+1)?.isWrapped)
  }).join("").trim()
  const grid = t.element.querySelector(".xterm-screen").getBoundingClientRect()
  return {...terminalTrace, cols:t.cols, rows:t.rows, cell:[grid.width/t.cols,grid.height/t.rows], content,
    fontFamily,fontSize,lineHeight,cursorBlink,cursorWidth,cursorStyle,scrollback,theme}
}
window.method = value => void Object.assign(AppStore().config.setup,{windowsElevationChoiceVersion:1,windowsElevationMethod:value})
window.ask = () => { void AsyncComponentShow(Choice,{operation:"tools/ensureFlyEnvDataDirectory",
  reason:{items:[{kind:"ensureFlyEnvDataDirectory",target:"C:\\Users\\Owner\\AppData\\Local\\FlyEnv-Native-PoC"}]}}) }
const app = createApp({render: () => h(ElConfigProvider, {locale:theme === "dark" ? zh : en}, () =>
  h("div",{id:"container",style:{height:"100vh",display:"flex"}},[
    h("div",{style:{width:innerWidth >= 960 && context !== "collapsed" ? "280px" : "45px", flexShrink:0}}),h(Setup),h(Symbols)
  ]))}).component("yb-icon", Icon).use(ElementPlus)
app.config.globalProperties.$t = I18nT
app.mount("#app")
window.measure = () => Object.fromEntries([".el-popper[aria-hidden=false]",".el-popper[aria-hidden=false] span","[role=tablist]",".main-block > .el-scrollbar",".setup-common",".row-2:has(.el-switch)",".row-2:has(.reset-pass button, .windows-elevation-settings)",".el-switch__core",".col:last-child .el-switch__core",".plant-title",".plant-title .fa-icon",".el-switch__action",".el-dialog__title",".el-dialog__body p",".choice-method h4",".main.reset-pass",".reset-pass button",".el-dialog",".el-dialog__header",".el-dialog__body",".el-dialog__footer",".dialog-footer button",".windows-elevation-settings",".el-radio-group",".el-radio-button__inner",".el-radio-button:last-child .el-radio-button__inner",".method-toolbar button",".method-status",".choice-reason",".choice-method",".choice-method + .choice-method",".choice-content > .choice-hint",".choice-footer button",".main-wapper",".el-message-box",".el-message-box__header",".el-message-box__status",".el-message-box__message",".el-message-box__btns",".el-message-box__btns button"].map(sel => {
  const el = document.querySelector(sel)
  if (!el) return [sel,null]
  const r = el.getBoundingClientRect(), css = getComputedStyle(el)
  return [sel,[r.x,r.y,r.width,r.height,css.fontSize,css.backgroundColor,css.color,css.borderColor,css.lineHeight]]
}))

// Use the public original message helpers, including the shared endpoint
// formatter. Never connect the renderer fixture to a real installer.
window.message = state => {
  if (state === "pending") void OriginalStore.repair()
  if (state === "healthy") ElMessage.success(I18nT("setup.flyenvHelperFixSuccess"))
  if (state === "missing") ElMessage.error(I18nT("menu.helperInstallFailTips"))
  if (state === "installed") MessageSuccess(I18nT("menu.helperInstallSuccessTips"))
  if (state === "repaired") MessageSuccess(I18nT("setup.flyenvHelperFixSuccess"))
  if (state === "interrupted") MessageError(I18nT("menu.helperInstallFailTips") + ": Error: Terminal exited with code 1")
  if (state === "sync") MessageError(I18nT("base.hostsSaveFailed") + ": Error: Hosts rejected")
  if (state === "warning") MessageWarning(I18nT("setup.windowsPrivilege.disableFailed") + " Service unavailable")
  if (state === "long") MessageError(I18nT("menu.helperInstallFailTips") + ": Error: " + "Unable to complete installation.\n".repeat(45) + "Last line")
}
window.measureMessage = () => Object.fromEntries([".el-message",".el-message__content",".el-message__icon",".el-message__closeBtn"].map(selector => {
  const el=document.querySelector(selector)
  if (!el) return [selector, null]
  const b=el.getBoundingClientRect(), c=getComputedStyle(el)
  return [selector, [b.x,b.y,b.width,b.height,c.fontSize,c.lineHeight,c.backgroundColor,c.borderColor,c.color,
    c.padding,c.maxWidth,c.maxHeight,c.borderWidth,c.gap,c.margin,el.scrollHeight,el.innerText]]
}))
