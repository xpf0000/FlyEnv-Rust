# SystemEnv 前审

/root/pre 在独立上下文仅接收范围与原版 c39c72df，先独立提取 ENV01–06，再核对主方案。APPROVED。

- SystenEnv/Module.ts 与 main.vue 决定 Development 1 和非 Windows 路径。main 不透传 like，保留目录收藏，详情隐藏星标。原版工具栏、内容区、行宽、按钮和 75% 抽屉按 [实测](../evidence/macos/system-env/original/README.md)。
- Tool/index.ts 按存在性过滤九项。94291e9d 解决短窗滚动。Index.vue 路径定位与编辑独立，丢失需提示。edit.vue 查找、无折行、确认与快捷键同逻辑，取消不写、重复保存、销毁重开都要覆盖。
- 96a8f0bf 扩大 Unix 只读域。Fn.ts 普通写，UnixHosts.ts 禁 hosts，不能从通用写推断可升级权限。审核接受固定路径、拒绝链接、绑定文件身份和版本以及原子发布。系统根先规范化，成功更新身份，失败不得写空。
- 原版 scripts/renderer-operation-boundaries-test.ts 仅约束 IPC，搜索 scripts/tests 无专门 systemEnvFiles 回归。EXT/store 引用 setup 是 Windows 路径。无服务、托盘、下载、安装、取消进程或跨页文档任务。

覆盖 tool.SystemEnv.ENV01 入口、tool.SystemEnv.ENV02 候选、tool.SystemEnv.ENV03 定位、tool.SystemEnv.ENV04 抽屉、tool.SystemEnv.ENV05 保存、tool.SystemEnv.ENV06 文件边界。
