# 语言项目新增入口及限额提示

macOS arm64。先对照固定版 c39c72d 的 LanguageProjects/index.vue、Project.ts、Setup/store.ts 和原版 Bun 组件渲染结果。实测 1200×800，英文浅色，三条登记。过滤为一条前后，锁按钮起点 (1135,93)，30×30，图标框 24×24，内边距 2，提示高度 32，向左避开窗口边界。点击进入 Setup 的 licenses 页。原版用隔离数据与导航记录器，不验证线上账号。

新界面先通过 `python3 tests/ui/verify-node-projects.py --screenshots-dir <private-dir>`。批次 hTmGZRwj 的四个正常窗口早于 Rust 授权接线。实际过滤出第二条时仍显示锁。悬停、跳到许可证、返回项目、过滤并取消编辑、确认删除后重新打开均通过，跳转不改变项目。提示文字明确写三个项目，原版沿用三个站点。此组 Node 窗口仅验操作。激活、失效和存储故障见[受控签名回归](project-license-authority.md)，未使用真实发行凭据，未验证在界面激活后返回。
