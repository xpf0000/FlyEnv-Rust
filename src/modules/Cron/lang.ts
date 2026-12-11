import { registerMessages, t } from "../../lang"

registerMessages("cron", {
  add: ["Add Task", "添加任务"],
  edit: ["Edit Task", "编辑任务"],
  name: ["Task name", "任务名称"],
  command: ["Command", "命令"],
  description: ["Description", "描述"],
  editAction: ["Edit", "编辑"],
  workDir: ["Working directory", "工作目录"],
  schedule: ["Schedule", "执行计划"],
  run: ["Run Now", "立即执行"],
  history: ["Run History", "执行记录"],
  output: ["Output", "输出"],
  noHistory: ["No runs yet", "暂无执行记录"],
  noJobs: ["No scheduled tasks", "暂无定时任务"],
  confirmRemove: ["Remove {name}?", "删除 {name}？"],
  selectSite: ["Site {id}", "站点 {id}"],
  global: ["Global", "全局"],
  last: ["Last run", "上次执行"],
  next: ["Next run", "下次执行"],
  exit: ["Exit code {code}", "退出码 {code}"],
  duration: ["{ms} ms", "{ms} 毫秒"],
  scheduler: ["System scheduler setup is unavailable", "系统调度器暂不可设置"],
})

export const cronText = (key: string, values?: Record<string, string | number>) => t("cron." + key, values)
