# Log 三态与固定原版对照后审

visual 独立复核，macOS arm64 的英文浅色阅读器增量通过。原版固定 c39c72d，依据同一文本和 1200 × 800 点窗口的真实 Vue/Monaco 面板；新版以 App.tsx 的正常 Nginx 入口读隔离目录。逐张并排复看三组最终面板，并重跑下列检查。

- `nsh test tests/ui/LogReader.test.tsx --target macos`，2/2 通过。缺失、创建零字节、增加内容、拒读与恢复、清空确认以及删除后返回缺失均覆盖；向缺失态编辑器粘贴不改变模型。另一个测试检查带非 BMP 字符、中文、字符串的 UTF-16 装饰范围。
- `python3 tests/ui/verify-log-files.py --screenshots-dir /tmp/flyenv-log-final-renderer`，生产 AppKit 交互 1/1 通过，退出后确认 error.log 已截断，access.log 的独立内容保留。缺文件的第一行显示 No Logs，三个原文件动作禁用；创建零字节文件后第 1 行与缩略图保留，三按钮均启用。非空时读取两行含中英文字样、括号、数字与末尾换行的真实文件，行号与文本选择继续由原生只读 Editor 提供。代码检查确认缺失提示未写入实际文件或增量读取缓冲。
- 逐图核对了首行数字的绿、方括号的蓝、其间原色标点、正文系统字体和 32 点行距。实测新版面板 884 × 702，原版 884 × 700，起点相差 2 点。同一长行的首个折行容纳 repeated 次数为原版 3、新版 6，含末行空行共 7/6 个可视行。NSH 0.8.1 的 Editor 根据实际字体及可用宽度 softWrap，未暴露单独控制测量字体或换行列的设置。按 UTF-16 片段采样的小图也与 Monaco 自身的缩略渲染不同。底部第四个阅读工具是新版已有增强。
- 独立截图与收录的最终证据均来自 AppKit 内部绘制。当前验收覆盖这三态和正常文件动作；Windows/Linux、暗色同态图以及真实桌面合成、Monaco 完整编辑能力保持单独记录。

[原版运行测量与三态对应截图](../evidence/macos/original/README.md) · [工作包约束和后续差异](../modules/log-reader.md)
