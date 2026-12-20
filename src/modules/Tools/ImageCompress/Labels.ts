import { locale } from "../../../lang"
import en from "./en.json"
import zh from "./zh.json"

const extras: Record<string, [string, string]> = {
  path: ["Path", "路径"], noData: ["No Data", "暂无数据"], add: ["Add images", "添加图片"],
  remove: ["Remove selected images", "移除选中图片"], run: ["Start batch processing", "开始批量处理"],
  pickFolder: ["Choose folder", "选择目录"], selectAll: ["Select all", "全选"],
  scanning: ["Reading images…", "正在读取图片…"], processing: ["Processing…", "正在处理…"],
  drop: ["Drag the file here, or click to select the file", "将文件拖至此处，或点击选择文件"],
  save: ["Save image", "保存图片"], refresh: ["Refresh preview", "刷新预览"],
  trial: ["Currently without a license, you can try for three days", "当前未获得许可证, 可试用三天"],
  expired: ["The trial has expired. To continue using this feature, please obtain a license", "试用已到期, 如需继续使用此功能, 请获取许可证"],
  textSize: ["Font size", "字体大小"], left: ["Left", "左"], right: ["Right", "右"], center: ["Center", "居中"],
  top: ["Top", "顶端"], middle: ["Middle", "居中"], bottom: ["Bottom", "底端"],
  horizontal: ["Horizontal", "水平"], vertical: ["Vertical", "垂直"], tile: ["Grid", "网格"],
  spacing: ["Grid spacing (pixels)", "网格间距 (像素)"], grid: ["Grid", "网格"], over: ["None", "无"],
  previous: ["Previous tab", "上一个标签"], next: ["Next tab", "下一个标签"],
}

export function tr(key: string): string {
  const chinese = locale() === "zh-CN"
  if (extras[key]) return extras[key][chinese ? 1 : 0]
  const value = key.split(".").reduce<unknown>((value, segment) => {
    return value && typeof value === "object" ? (value as Record<string, unknown>)[segment] : undefined
  }, chinese ? zh : en)
  return typeof value === "string" ? value : key
}
