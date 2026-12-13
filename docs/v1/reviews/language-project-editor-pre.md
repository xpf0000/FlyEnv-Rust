# 编辑抽屉再次前审

project_editor_vue 先盲查固定原版、历史、脚本和中英文截图，随后核对 [LPE1–6](../modules/language-project-editor.md)。原版 UI 顺序直接映射，重点复查系统占位和选择的区别、旧端口原文、环境文件对话框、保存 busy 和运行中失败。历史全表单重启与快编不同，保留已验证的仅改备注不换服务。此前 PE 已有同组件的 Bun/Deno 结果，本次需实际走 Node、Python、Go。

交叉核对通过。按差异补选择期间互斥、Esc、保存图标、原版 Plus/Delete、附加端口 aria-label 和抽屉内错误。停服前验证已知无法运行的配置，实际重启仍复核。原版 043533fa 的 site-data-directory-test.ts:38–46 与 flyenv-shell-integration-test.ts:88–94 核对门禁顺序及 shell 初始化。NSH 0.8.1 的 macOS file_requests.rs 对目录选择启用创建，OpenDialog 未暴露默认显示隐藏项，未在真实个人文件上测试。
