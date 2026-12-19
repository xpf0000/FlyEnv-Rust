# 原版 HTML 转义、Chmod 计算器与 Token 生成器

以原版 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 为基准。macOS arm64 的隔离 Electron 窗口运行原版 Tools Index、三个工具的原始 Vue 组件和 store、Element Plus、样式及中英文词典。Tools 目录提供三个测项和一项基准收藏。剪贴板、成功回调使用内存记录，页面切换经原版 Tools 状态。宿主仅加载本地构建及内嵌资源。

```sh
python3 -B tests/parity/original-renderer/tools-small-probe.py \
  --screenshots-dir /tmp/flyenv-original-small-tools
```

退出码 0。[断言与尺寸记录](renderer.log)包括 HTML 五个实体、保留其他实体、Unicode、复制和切页保留，Chmod 的默认态、754、复制和重新进入清空，以及 Token 的默认字符集、刷新、全关闭、空复制、符号、长度上下限和切页保留选项。

| 工具 | 800 × 800 中文深色 | 1200 × 800 英文浅色 | 额外状态 |
| --- | --- | --- | --- |
| HTML 转义 | [纵排](original-tools-escape-html-800.png) | [纵排](original-tools-escape-html-1200.png) | [1519 × 800 横排](original-tools-escape-html-1519.png) |
| Chmod | [754](original-tools-chmod-800-754.png) | [754](original-tools-chmod-1200-754.png) | — |
| Token | [默认](original-tools-token-800.png) | [默认](original-tools-token-1200.png) | [长度 512](original-tools-token-1200-512.png) |

HTML 卡片间距 12 点，卡内文本区高度 73 点，窗宽达到 Tailwind xl 断点后分两列。Chmod 表格从页面边缘内缩 12 点，表格高约 203 点，两个结果各占 75 点，间隔 24 点。Token 开关分两列，每列宽 180 点，行间距由 32 点控件和 18 点表单底距构成。长度为 512 的示例文本区约 136 点，每次生成的字符会影响换行位置。
