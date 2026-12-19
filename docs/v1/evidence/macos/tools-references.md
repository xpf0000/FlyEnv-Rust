# HTTP、MIME、Git 与 Regex 参考工具 macOS 证据

固定原版 Vue/Element Plus 夹具通过数据和典型交互断言，在 1200 点英文浅色及 800 点中文深色留下截图。这些图使用真实原版组件，桌面外壳和系统端口由隔离适配器提供。[原版复跑命令和截图](original/reference-tools/README.md)

macOS arm64 普通入口两次运行以下命令。1200×800 英文浅色均通过 HTTP 全表、WebDav 102/207/208、无匹配与清空，以及 MIME 双向搜索、实际选择与结果显隐。Git 页面和逐行按钮可见，两次均在自动化定位第一个复制按钮时超时，退出码为 1。剪贴板与 Regex 后续步骤未执行，800 点新版尚未运行。[新版原生截图](tools-references/)

```sh
PATH="$HOME/.cargo/bin:$PATH" python3 -B tests/ui/verify-tools-reference.py --width 1200 --screenshots-dir /tmp/flyenv-reference-checkpoint
```

`cargo test --locked -p flyenv-tools --lib` 在 macOS arm64 通过 15 项，包含 MIME 的 1015 个类型对应列表、1239 个扩展及首选类型校验。原版包数据的两份 MIT 许可已通过 `collect_notices` 真实输出逐字节核对，最终 macOS ZIP 待重建和复验。独立后审发现 MIME 多行扩展在固定行高下裁切，以及 Git 代码对比度和行高差异。[独立后审](../../reviews/tools-references-post.md)
