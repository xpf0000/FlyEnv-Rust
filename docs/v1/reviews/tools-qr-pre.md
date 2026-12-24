# QR1–4 前审

独立 reviewer /root/pre（隔离上下文）从 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 的 AppTool.ts、Tools/Index.vue、QRCodeGenerator、NodeFn、AppNodeFn 独立提取后与主清单核对通过。中风险，NEW 四项。原版 0dcb9869 引入，94291e9d 修滚动，afe9faff 改 Promise，41722017 rows 数字。路径历史及 git log -S useQRCode 测试路径未发现专测。Wifi、Host 和 Http Serve 独立。

- QR1 复用 Images 首位、无平台过滤、树/卡搜索、收藏及原图标，离开销毁输入。
- QR2 保留英文标签、双语标题、四级选择及两色 active-change，包括透明度、外点保留和清空回退。原版隔离 Tools 实拍卡高478，标签140，行32+18，图192，间距12。
- QR3 页面持有最新请求，卸载清理计时器并忽略迟到，Rust 纯计算。原版空串不更新、空白和超容拒绝后仍能下载旧结果，改为失效禁存。
- QR4 原版在确认后读取图，改为点击时冻结可见输入，保存期间互斥，原生面板取消无副作用。reviewer 修正了失败路径判断，macOS 写错返回 code 1 仍 resolve 导致错误 reveal。改用受控 media snapshot，写成功才 reveal，定位失败保留文件。无常驻任务。

## Tomcat 宿主注册的 L2 影响 · QR4

/root/review 核对 src/render/components/Tools/QRCodeGenerator/index.vue。QRCodeGenerator.tsx → save_tool_qr → tools.ext.generateQr → export_qr，核对默认名、尺寸、内容、受管根及失败不定位，同 Tomcat 站点图隔离。

历史对照见 docs/v1/evidence/macos/tools-qr/README.md。L13–15、L25 85beec63 原生面板、1024²、中文解码、替换、定位、拒写与重试，f85533bf 错误提示复验。原版确认后取值，起点点击冻结。保护不能因 Tomcat 改成 300px、URL 名或站点路由。

PARITY {"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","platform":"macos","start":"75bc79e825d7acd012b64262f401c29daf0287f3","dirty":{".agents/skills/flyenv-migration/SKILL.md":"68c475b75736379e714f9d5adbc5e3974583dca899ec28f3a61a000016c89b44","AGENTS.md":"1f695f931ff4e6892a3ada3735d53a4a44e310822ef2c04e6c617714ef4bb65f","FlyEnv-Rust-单模块迁移-Goal任务书.md":"7f608dbc082bae5b7bf7e9e287700578f32198202d29d42d05c868c7aaaecaf2","FlyEnv-Rust-Bidirectional-Parity-Goal.md":"b8ed6bd8cdcd33c39fb446d01e5e707a06adf84a83fbfd965d1256a0a83ac315"},"target":"tool.qr-code-generator","behavior":"QR4","reviewer":"/root/review","source":"src/render/components/Tools/QRCodeGenerator/index.vue","categories":["UI","FILESYSTEM","FAILURE"],"expected":"二维码生成器建议 qr-code.png，取消不写，保存当前工具二维码 PNG 后定位。","scope":"QRCodeGenerator.tsx → save_tool_qr → tools.ext.generateQr → export_qr，核对默认名、尺寸、内容、受管根及失败不定位，同 Tomcat 站点图隔离。","forward":"QR4.2","reverse":"QR4.5"}
