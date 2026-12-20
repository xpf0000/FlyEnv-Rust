import {createApp} from 'vue'
import {createPinia} from 'pinia'
import ElementPlus from 'element-plus'
import 'element-plus/dist/index.css'
import 'element-plus/theme-chalk/dark/css-vars.css'
import App from './src/render/capturer/App.vue'
import './src/render/index.scss'
import Icon from './src/render/components/VueSvgIcon/use.vue'
import {CapturerStore, ScreenStore} from './src/render/capturer/store/app'
document.documentElement.lang = 'en'
window.Server = {isMacOS:true,isWindows:false}
const app = createApp(App)
app.component('YbIcon',Icon)
app.use(ElementPlus)
app.use(createPinia())
app.mount('#app')
const canvas = document.createElement('canvas')
canvas.width = 1600
canvas.height = 1200
const ctx = canvas.getContext('2d')
ctx.fillStyle = '#d8e6ef'
ctx.fillRect(0, 0, canvas.width, canvas.height)
const store = CapturerStore()
store.screenImage = canvas.toDataURL()
store.screenRect = {x:0,y:0,width:canvas.width,height:canvas.height}
store.scaleFactor = 2
window.ready = () => !!ScreenStore.canvas
