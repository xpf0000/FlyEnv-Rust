# Hash Text macOS 实测

2026-12-19，macOS arm64，原版固定提交 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。

- `node tests/parity/verify-original-hash-text.cjs ../FlyEnv` 退出 0，空串及中文与 CRLF 输入的八个摘要和四种编码逐项一致。
- `cargo test -p flyenv-tools --lib --offline` 退出 0，6 项通过，其中两个摘要回归覆盖空串、abc、中文与 CRLF、算法顺序以及四种编码。
- `nsh test tests/ui/HashText.test.tsx` 退出 0，覆盖所选 Base64 编码复制及反馈，先等旧请求开始、再输入新值并等结果、最后释放旧请求，验证迟到结果不会覆盖。错误时禁用复制，重试恢复。
- `python3 tests/ui/verify-tools-hash-text.py --width 800 --screenshots-dir docs/v1/evidence/macos/tools-hash-text` 与 `--width 1200` 均退出 0，分别在 800×600、1200×600 的正常 AppKit 窗口以实际后端完成七段检查，包括初始空摘要、abc 八种算法、四种编码、滚动到底及系统 pasteboard 的 Base64url 值。脚本会恢复原有文本剪贴板内容。

截图：[800 Hex](hash-text-800-hex-abc.png)、[800 Binary 滚动到底](hash-text-800-binary-abc.png)、[1200 Hex](hash-text-1200-hex-abc.png)、[1200 Binary 滚动到底](hash-text-1200-binary-abc.png)。UI 按原版 Vue 源码迁移。摘要算法前缀保留原版 `w-16` 的 64px 内容区，并复刻 Element Plus prepend 槽左右各 20px 的内边距，总宽 104px。结果行保持原版 32px 高度及上下 5px 间距。原版 Vue 源码与运行结果已经核对，原版隔离 Electron 单组件复拍仍因宿主挂载超时未产出截图，同状态图像对照仍待复拍。
