import {createApp,h,nextTick} from 'vue'
import ElementPlus, {ElConfigProvider} from 'element-plus'
import zhCN from 'element-plus/es/locale/lang/zh-cn'
import 'element-plus/dist/index.css'
import 'element-plus/theme-chalk/dark/css-vars.css'
import './src/render/index.scss'
import './src/render/style/index.scss'
import './src/render/style/light.scss'
import './src/render/style/dark.scss'
import Tools from './src/render/components/Tools/Index.vue'
import Icon from './src/render/components/VueSvgIcon/use.vue'
import Symbols from './src/render/components/VueSvgIcon/svg.vue'
import {I18nT} from './fixture-adapters.mjs'
import {AppToolStore} from './src/render/components/Tools/store.ts'

const query = new URLSearchParams(location.search)
document.documentElement.className = query.get('theme') ?? 'light'
document.documentElement.lang = query.get('lang') ?? 'en'
window.Server = {isMacOS:true,isWindows:false,BaseDir:'/private-tools-proof'}
const locale = document.documentElement.lang === 'zh' ? zhCN : undefined
const app = createApp({render:()=>h(ElConfigProvider,{locale},()=>h('div',{id:'container',style:{height:'100vh',paddingLeft:query.get('width')==='800'?'45px':'280px'}},[h(Symbols),h(Tools)]))})
app.config.globalProperties.$t = I18nT
app.use(ElementPlus)
app.component('YbIcon',Icon)
app.mount('#app')
await nextTick()
const id = query.get('tool')
if (query.get('width') === '800') AppToolStore.expand = false
if (id !== 'base64-string-converter') AppToolStore.like = ['base64-string-converter']
AppToolStore.id = id
