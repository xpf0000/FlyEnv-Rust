import { registerMessages, t } from "../../lang"

registerMessages("httpServe", {
  empty: ["Click to upload files or drag to the blank space to upload files", "点击上传文件 or 拖拽到空白处上传文件"],
  links: ["Links", "链接"],
  none: ["None", "无"],
  remove: ["Remove directory", "移除文件夹"],
  warning: ["Warning", "温馨提示"],
  areYouSure: ["Are you sure?", "确定执行此操作?"],
  ok: ["OK", "确定"],
})

export const httpText = (key: string) => t("httpServe." + key)
