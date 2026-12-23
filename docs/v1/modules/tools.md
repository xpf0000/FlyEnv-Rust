# 工具箱与文本转换

正式 Tools 模块的首页、分类、搜索和收藏使用同一份注册目录。首段接入 Base64 String Converter、URL Parser、URL Encode and Decode。原版注册、工具字段及回归样本见[前审](../reviews/tools-converters-pre.md)和[独立后审](../reviews/tools-converters-post.md)。

- 对照原版 `c39c72dfa` 的 `Tools/Index.vue` 和 `like.vue`，工具栏按展开或收起、首页、搜索、添加排列，详情页的收藏星标紧邻标题。按用户要求从工具栏移除旧版导入入口。首页的「我的收藏」和「全部工具」共用等宽网格，卡片高 107 点、间距 16 点，末行按列宽对齐。macOS 使用 `python3 tests/ui/verify-tools.py` 核对 800、1200、1464 和 1536 点下的卡片宽度、收藏持久化及工具栏操作。
- 工具箱首页和详情共用原版卡片外框，框内留 12 点，240 点分类栏贴合右侧内容区。分类标题居中，分类和工具行均高 30 点。分类可独立展开收起，左栏与右侧内容各自滚动，详情标题行高 55 点。沿用 NSH 在 1000 点以下初始折叠工具箱侧栏的适配，工具栏开关在窄窗也可操作。macOS 实窗通过 `python3 tests/ui/verify-tools.py` 和 `python3 tests/ui/verify-tools-encrypt-decrypt-text.py`，另在调试窗口核对 1519×900 中文浅色首页和详情、800×600 初始收起及手动展开收起。独立前后审均核对固定原版布局。

- 首页和收藏支持工具标签与查询的双向包含，按固定原版规则处理大小写。收藏以工具 ID 保存在私有 `tools/app.tools.json`，原文件中的未知 ID、自定义数组和其他属性会保留。修改使用修订检查，冲突会提示重新读取。
- Base64 标准与 URL 安全模式独立选择，UTF-8 文本按原版转换。无效输入清除旧结果，再编辑或切换模式可恢复。URL Parser 保留 URL 字段的原样与解码后查询值，重复键取最后项，规范数字键排在其他属性之前。解析过程没有网络请求。
- URL Encode and Decode 使用 URI component 语义处理百分号编码、加号、多字节字符和无效 UTF-8。结果复制在原生页面上由用户显式触发。
- 旧版工具偏好支持从用户选择的 `server/app.tools.json` 副本显式导入。预览绑定源文件摘要和当前修订，确认前再次读取源文件，取消不会创建目标文件。自定义链接按 ID、顺序和收藏关系合并，历史 ID 保留，当前内置 ID 冲突会跳过并显示计数。源文件不写回，目标通过原子配置写入。macOS 原生导入仍以 AppKit 验收脚本为准，证据见[工具旧数据导入](../evidence/macos/tools-legacy-import.md)。
- 自定义工具验收覆盖旧文件显式导入、稳定 ID、有序收藏、编辑后保存、删除后移除收藏、取消和重开。原版实际 store 已用私有副本复跑，正式接入待独立前审。[原版自定义工具调查](../reviews/tools-custom-links-pre.md)
- 时间戳已接入正式 Tools 页面。macOS 1200×800 纽约与 UTC、800×600 中文深色已跑两向转换、单位、日期输入、历史秒级时区、日历导航、嵌套时间选择、清空和重开。当前时间双击复制的系统剪贴板、弹层外点击及剩余视觉差异仍需复核。[迁移条目](../migration/tools/timestamp.json) · [复现记录](../evidence/macos/tools-timestamp.md) · [独立后审](../reviews/tools-timestamp-post.md)
- Hash Text 保留 Crypto 分类、原版八种算法和共同编码选择，`SHA3` 标签按历史实现计算 Keccak-512。四种编码在 Rust 中依据输入 UTF-8 字节生成，单行复制调用原生剪贴板。macOS 800×600 与 1200×600 实窗已验证空输入、八种算法、四种编码、滚动及系统剪贴板。标签内容区按原版 `w-16` 为 64px，外层 prepend 槽保留左右各 20px 内边距。固定原版源码与运行结果已核对，原版隔离 Electron 同状态截图仍待宿主挂载恢复。[原版调查](../reviews/tools-hash-text-pre.md) · [macOS 证据](../evidence/macos/tools-hash-text/README.md) · [独立后审](../reviews/tools-hash-text-post.md)
- EncryptDecryptText 保留 Crypto 分类和原版默认值，通过现有 Tools 路由支持 AES、TripleDES、Rabbit、RC4 的 CryptoJS 4.2 口令格式。Unicode、换行及 NUL 固定盐向量已与生产 wire 往返验证。macOS arm64 页面及失败、窄宽状态通过目标 UI 与正常入口验收。[目标记录](tools-encrypt-decrypt-text.md) · [行为矩阵](../migration/tools-encrypt-decrypt-text/encrypt-decrypt-text.json) · [证据](../evidence/macos/encrypt-decrypt-text/README.md)
- 2026-12-19 用户明确取消代码图书馆（CodeLibrary）、代码演练场（CodePlay）及网站抓取（SiteSucker）。原版仍有这三个注册入口；新版 V1 移除专属页面、桥接操作、存储及导入实现。已有用户数据保留在原位置，旧收藏仅展示当前注册工具，显式旧版工具导入跳过上述三个已取消的收藏 ID。[范围记录](../migration/tools/excluded.json)
- JSON Parse 在 800 与 1200 点正常入口通过双编辑器、实际文件选择与取消、保存字节和 Finder 选中。数字键顺序、同格式输出和 720 点分隔条重开待修。[实机](../evidence/macos/tools-json.md) · [独立后审](../reviews/tools-json-post.md)
- HTTP 和 MIME 在 1200 点和 800 点正常入口通过查询。Git 和正则备忘录共用 Markdown 渲染，Git 每个代码块一个复制按钮。HTML、Chmod、Token 的六项夹具通过，原生窗口验收待跑。[参考工具实测](../evidence/macos/tools-references.md) · [三个工具夹具](../evidence/macos/tools-basic-fixture.md)
