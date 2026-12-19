# HTML 转义、Chmod 计算器与 Token 生成器夹具

在 macOS arm64 运行 `RUSTC="$HOME/.cargo/bin/rustc" nsh test tests/ui/SmallTools.test.tsx`，6 项通过。夹具通过真实工具组件切页，使用 NSH headless 剪贴板。覆盖 HTML 默认样本、五实体单次转换、Unicode、换行、草稿保留、窄窗滚动与 1280 点横排。Chmod 覆盖全部 512 组值、表格交互、复制和切页重置。Token 覆盖开关、默认字符集、长度 1 与 512 的计算、刷新、空结果复制及切页保留选项。

初次运行遇到默认 PATH 中的 MacPorts rustc 1.86，指定已安装的 rustup 工具链后恢复。夹具试跑发现 headless 的按压与拖动无法驱动 Slider。长度上下限在计算层独立断言，原生滑块操作、长文本自动增高和同态截图由 AppKit 工作流复核。原版同状态截图和 Vue 交互见[原版证据](original/tools-basic/README.md)。

类型检查 `node ../FlyEnv/node_modules/typescript/bin/tsc --noEmit --pretty false` 退出 0。
