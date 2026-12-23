# Tools 旧数据导入 macOS 证据

状态：macOS `OS_VERIFIED`。

这是工具栏入口移除前的历史验收。该复现命令需要检出仍提供导入按钮的 `dd78e39b`。

范围固定为 macOS arm64 主窗有效宽度 1200×800。来源是固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 生成的 `app.tools.json` 副本。导入使用 AppKit Open 面板，目标数据根与来源副本位于不同临时目录。

已完成的自动化回归：

- 预览读取旧版 `custom` 和 `like`，保留原始自定义 ID、顺序和收藏顺序。
- 取消预览后目标文件与来源文件字节不变。
- 确认导入后目标文件按旧版内容合并，来源文件字节不变。
- 同一来源再次预览显示没有新增项目，不重复写入。
- 目标重启后仍能看到导入的可解析收藏。
- Rust 单元测试覆盖源文件变化、目标修订变化、空目标文件、内置 ID 冲突、重复自定义 ID、未知收藏 ID和源文件字节保留。

复现命令：

```sh
RUSTUP_TOOLCHAIN=stable python3 -B tests/ui/verify-legacy-tools-import.py \
  --original ../FlyEnv \
  --screenshots-dir /tmp/flyenv-tools-legacy-import
```

实际结果：命令于 2026-12-19 在 macOS arm64 退出 0。AppKit 选择器、预览、取消、确认、重复导入和重启读回均通过。预览截图保存在 [tools-legacy-import-preview.png](tools-legacy-import-preview.png)。
