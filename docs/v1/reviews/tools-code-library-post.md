# Code Library 后置审查

**历史记录。2026-12-19 用户已取消该工具，相关新版实现及专用测试已移除。**

## 结论

CHANGES_REQUIRED / IN_PROGRESS。当前实现已经接入独立 Rust 文件、修订检查和基本 TSX 页面，但还没有通过 macOS 原生回归。`verify-tools-code-library.py --width 1200` 在 `live_window` 启动等待阶段没有进入页面，随后为避免悬挂而中断。Rust 验证还受本机 Rust 1.86.0 与锁定依赖最低 Rust 版本不匹配阻塞。

## 已核对

- `tools/code-library.json` 与旧版 `app.tools.json` 分离。
- 语言、分组、片段、选中状态和修订字段通过 `codeLibrary`/`setCodeLibrary` 桥持久化。
- 语言设置、按语言分组、未分组片段、编辑、删除、置顶和选择持久化入口已存在。
- Code Library 注册为 Tools 的 `code` 分类，使用独立图标。

## 未关闭项

- macOS 800/1200 主窗原生创建、重启读回仍未验证。
- 原版批量移动、批量删除和 CodeResult 转换字段尚未完整迁移。
- 原版 IndexedDB 旧数据没有导入通道。
- 当前 TSX 还需要同状态原版截图对照。
