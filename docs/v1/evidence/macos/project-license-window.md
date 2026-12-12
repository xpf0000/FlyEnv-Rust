# 语言项目新增入口及限额提示

macOS arm64。先对照固定版 c39c72d 的 LanguageProjects/index.vue、Project.ts、Setup/store.ts 和原版 Bun 组件渲染结果。实测 1200×800，英文浅色，三条登记。过滤为一条前后，锁按钮起点 (1135,93)，30×30，图标框 24×24，内边距 2，提示高度 32，向左避开窗口边界。点击进入 Setup 的 licenses 页。原版用隔离数据与导航记录器，不验证线上账号。

新界面先通过 `python3 tests/ui/verify-node-projects.py --screenshots-dir <private-dir>`。批次 hTmGZRwj 的四个正常窗口早于 Rust 授权接线。实际过滤出第二条时仍显示锁。悬停、跳到许可证、返回项目、过滤并取消编辑、确认删除后重新打开均通过，跳转不改变项目。提示文字明确写三个项目，原版沿用三个站点。此组 Node 窗口仅验操作。激活、失效和存储故障见[受控签名回归](project-license-authority.md)，未使用真实发行凭据，未验证在界面激活后返回。

同数据复拍使用此前 jncKxtvi 的两条 Bun HTTP 记录，另加不匹配的第三条，在两边搜索 Private Bun HTTP 2 并悬停。对照[固定版](original/bun-deno/original-bun-filtered-tip.png)和[原生窗口](project-license/bun-filtered.png)，只比较共享项目内容。版本 1.2.23，端口 57439。原版是单独业务组件，左侧留白。新版 WUpLzfjT 点击锁、进入许可证、返回后仍锁定，项目文件逐项一致。[独立后审](../../reviews/project-license-post.md)列出色值、箭头和焦点差异。原版 Path、Comment 表头显示省略号，原生文字宽度和留白仍有差别。

回归 `node --experimental-transform-types tests/architecture/project-license.mjs` 使用内存桥及页面回调。旧版保存时授权丢失，关闭后还能再打开新增。首次修复后直接关闭通过，重新载入再关闭复现。第二次修复后两路径同时通过。模拟测试未验证真实设备绑定、授权响应延迟及 AppKit 信号调度。
