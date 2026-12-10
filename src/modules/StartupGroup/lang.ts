import { registerMessages, t } from "../../lang/index"

registerMessages("startupGroup", {
  title: ["Startup Groups", "启动组"],
  add: ["Add startup group", "新增启动组"],
  edit: ["Edit startup group", "编辑启动组"],
  default: ["Default startup group", "默认启动组"],
  basicInfo: ["Basic information", "基础信息"],
  selectServices: ["Select services", "选择服务"],
  startOrder: ["Startup order", "启动顺序"],
  previous: ["Previous", "上一步"],
  next: ["Next", "下一步"],
  color: ["Color", "颜色"],
  continueOnFailure: [
    "Continue starting remaining members if one fails",
    "某个成员启动失败后，继续启动其余成员",
  ],
  nameRequired: ["Enter a startup group name.", "请输入启动组名称。"],
  noGroups: [
    "Create a startup group to start related services in order.",
    "创建启动组后，可以按顺序启动相关服务。",
  ],
  noCandidates: [
    "No independently runnable installed services or projects were found.",
    "未找到已安装且支持独立启停的服务或项目。",
  ],
  emptyMembers: ["No members selected", "尚未选择成员"],
  samePortWarning: ["Selected services use the same known port", "所选服务使用相同的已知端口"],
  sameModuleWarning: ["Multiple versions of this module may conflict", "同一模块的多个版本可能发生冲突"],
  deleteConfirm: [
    "Delete startup group {name}? Running services will not be stopped.",
    "确定删除启动组 {name}？正在运行的服务不会被停止。",
  ],
  licenseTips: [
    "Without a license, only one startup group can be created.",
    "未获得许可证，只能创建一个启动组。",
  ],
  "state-stopped": ["Stopped", "已停止"],
  "state-running": ["Running", "运行中"],
  "state-partial-running": ["Partially running", "部分运行"],
  "state-executing": ["Executing", "执行中"],
  "state-invalid": ["Configuration invalid", "配置异常"],
  "outcome-started": ["Started", "已启动"],
  "outcome-stopped": ["Stopped", "已停止"],
  "outcome-skipped": ["Skipped", "已跳过"],
  "outcome-failed": ["Failed", "失败"],
  "outcome-not-run": ["Not run", "未执行"],
  "outcome-invalid": ["Configuration invalid", "配置异常"],
  name: ["Name", "名称"],
  description: ["Description", "说明"],
  earlier: ["Move earlier", "前移"],
  later: ["Move later", "后移"],
  order: ["Change order", "调整顺序"],
  discard: ["Discard unsaved group changes?", "放弃未保存的启动组修改？"],
  invalidRemoved: ["Unavailable members will be removed when you save.", "保存后将移除已失效的成员。"],
})

export const groupText = (key: string, params?: Record<string, string | number>) =>
  t("startupGroup." + key, params)
