import {createApp,h,nextTick} from 'vue'
import ElementPlus from 'element-plus'
import 'element-plus/dist/index.css'
import './src/render/index.scss'
import './src/render/style/index.scss'
import './src/render/style/light.scss'
import Tools from './src/render/components/Tools/Index.vue'
import Icon from './src/render/components/VueSvgIcon/use.vue'
import Symbols from './src/render/components/VueSvgIcon/svg.vue'
import {I18nT} from './fixture-adapters.mjs'
import {AppToolStore} from './src/render/components/Tools/store.ts'

document.documentElement.className = 'light'
document.documentElement.lang = 'en'
window.Server = {isMacOS:true,isWindows:false,BaseDir:'/private-tools-proof'}
const app = createApp({render:()=>h('div',{id:'container',style:{height:'100vh',paddingLeft:'280px'}},[h(Symbols),h(Tools)])})
app.config.globalProperties.$t = I18nT
app.use(ElementPlus)
app.component('YbIcon',Icon)
app.mount('#app')
await nextTick()
const id = new URLSearchParams(location.search).get('tool')
if (id !== 'base64-string-converter') AppToolStore.like = ['base64-string-converter']
AppToolStore.id = id
