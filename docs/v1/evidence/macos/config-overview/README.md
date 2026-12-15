# 公共 Configuration 的原版缩略图与正常窗口

固定原版 Vue c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，实际 Monaco，macOS arm64。正常 AppKit 从同一 724 行 Nginx 配置打开。英文应用与编辑器浅色 1200×800、280 点侧栏，中文深色 900×800、45 点侧栏。

| 状态 | 原版 Vue | 正常 AppKit |
| --- | --- | --- |
| 英文 Code | [首屏](original-nginx-code-en.png) · [尾部](original-nginx-bottom-en.png) | [首屏](native-nginx-code-en.png) · [尾部](native-nginx-scroll-en.png) |
| 中文 Code | [首屏](original-nginx-code-zh-CN.png) · [尾部](original-nginx-bottom-zh-CN.png) | [首屏](native-nginx-code-zh-CN.png) · [尾部](native-nginx-scroll-zh-CN.png) |

两种窗口的轨道宽度均与原版实测一致，为 85 和 78 点。NSH 轨道比原版上伸 2 点，下缘均 y702。原版独立右滚动条占 14 点，NSH 编辑器使用自身滚动条。原版 Monaco 的 Sticky Scroll、缩略字形、行号和语法色与原生实现还有差别。 [原版布局](original-layout.jsonl) · [独立对照](../../../reviews/config-overview-post.md)

正常 Nginx 窗口两种语言中，点击到第 81 行，拖到第 155 行，End 到第 705 行并可见最后一行。Code 切到 Common 再返回仍保持视口，原文件字节不变。长行独立原生探针确认点击不会展开已折叠行或改变 x144 横向偏移，实际键盘、缩略图和编辑器共享同一视口。真实 Nginx Common 保存和默认模板、Redis 设置与 RESP、配置导入导出共享草稿及过期文件选择回执均复验通过。 [运行摘录](verified.txt)

```sh
python3 -B tests/ui/verify-nginx-minimap.py --original-checkout ../FlyEnv --screenshots-dir ORIGINAL_OUTPUT
python3 -B tests/ui/verify-nginx-minimap.py --screenshots-dir APPKIT_OUTPUT
nsh test tests/ui/ConfigurationOverview.test.tsx --target macos
python3 -B scripts/verify-workflow.py --common-fields-only --screenshots-dir NGINX_OUTPUT
python3 -B scripts/verify-redis.py --screenshots-dir REDIS_OUTPUT
nsh test tests/ui/ConfigActionsReview.test.tsx --target macos
```
