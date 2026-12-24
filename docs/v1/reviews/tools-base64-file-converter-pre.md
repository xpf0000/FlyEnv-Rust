# Base64 文件转换器前审

/root/pre 独立调查 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，交换清单后通过 F1–F6。中风险，490c8b01 工作树缺入口，6 NEW。F1 注册、星标和退出，F2 94291e9d 内容滚动、双卡和 xl，F3 规范尾位与本地预览，F4 取消、覆盖、失败、定位，F5 单选及拖入首项，F6 含空值复制。原始观测来自 tools-small-probe.py --scenario base64-file。
独立发现 VueUse 非 ref 重复读，旧保存正则漏 octet-stream 和 svg+xml，afe9faff 后 NodeFn 可能 resolve 错误对象。采纳一次读取、统一去头、坏输入拒绝覆盖、原子写后才 reveal。禁止任意远程预览。页面持有草稿和读代次，离开失效，读错和取消保留前值。原生面板互斥，确认后的写入使用固定快照，写成功和 Finder 失败分开。无后台服务或长期任务。未见目标专属历史测试。

主清单对应 B64F1、B64F2、B64F3、B64F4、B64F5、B64F6。正式外框沿用现有 Tools 导航及标题星标，240 树、55 标题，工具内容留在标题下方，原版夹具省略全局导航。校验共享 Base64StringConverter，写入同类为 QR、WiFi、Host 和 ImageCompress，未修改它们。只在 Windows 有 Helper 降级路径。历史检索覆盖目录 log、-S base64-file-converter、-S isValidBase64、全部分支 test/spec 文件与 94291e9d、afe9faff diff。

增量 B64F3.5–6，/root/pre 从 c39c72df 的 flex、el-image 和 94291e9d 核对宽度约束、居中、小图不放大及长图内容滚动。采纳按容器宽度与原图比例计算尺寸。

## Tomcat 宿主注册的 L2 影响 · B64F4

/root/review 核对 src/render/components/Tools/Base64FileConverter/index.vue。Base64FileConverter.tsx → export_base64_file → export_media_snapshot → reveal_path。隔离受管目录拒写、取消覆盖及失败不定位。

历史对照见 docs/v1/evidence/macos/base64-file-converter/README.md。16927b2a L40–47 的 52634 实测读回 00 ff fe 80、Finder 选中，52761 取消覆盖保留旧值，52806 受管目录拒写后仍为 protected。前两整轮失败，只可沿用明确分段。原版无默认名，起点 base64.bin、严格解码、点击快照、受管路径保护均为存量，不应写成原版要求。

PARITY {"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","platform":"macos","start":"75bc79e825d7acd012b64262f401c29daf0287f3","dirty":{".agents/skills/flyenv-migration/SKILL.md":"68c475b75736379e714f9d5adbc5e3974583dca899ec28f3a61a000016c89b44","AGENTS.md":"1f695f931ff4e6892a3ada3735d53a4a44e310822ef2c04e6c617714ef4bb65f","FlyEnv-Rust-单模块迁移-Goal任务书.md":"7f608dbc082bae5b7bf7e9e287700578f32198202d29d42d05c868c7aaaecaf2","FlyEnv-Rust-Bidirectional-Parity-Goal.md":"b8ed6bd8cdcd33c39fb446d01e5e707a06adf84a83fbfd965d1256a0a83ac315"},"target":"tool.base64-file-converter","behavior":"B64F4","reviewer":"/root/review","source":"src/render/components/Tools/Base64FileConverter/index.vue","categories":["UI","FILESYSTEM","FAILURE"],"expected":"保存有效 Base64 时由面板选择路径，取消不写，写成后在 Finder 定位结果。","scope":"Base64FileConverter.tsx → export_base64_file → export_media_snapshot → reveal_path。隔离受管目录拒写、取消覆盖及失败不定位。","forward":"B64F4.1","reverse":"B64F4.3"}

## Tomcat 宿主注册的 L2 影响 · B64F5

/root/review 核对 src/render/components/Tools/Base64FileConverter/index.vue。Base64FileConverter.tsx → import_base64_file；单选、拖放首项、取消和路径读取失败。

历史对照见 docs/v1/evidence/macos/base64-file-converter/README.md。16927b2a L36 的 52457 选择 FlyEnv-Input.bin 得 data:application/octet-stream;base64,AP/+gA==，再取消未改。L21 的 52247 多文件取首项、失效路径保留、重试空文件成功，未模拟物理 Finder 拖放。

PARITY {"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","platform":"macos","start":"75bc79e825d7acd012b64262f401c29daf0287f3","dirty":{".agents/skills/flyenv-migration/SKILL.md":"68c475b75736379e714f9d5adbc5e3974583dca899ec28f3a61a000016c89b44","AGENTS.md":"1f695f931ff4e6892a3ada3735d53a4a44e310822ef2c04e6c617714ef4bb65f","FlyEnv-Rust-单模块迁移-Goal任务书.md":"7f608dbc082bae5b7bf7e9e287700578f32198202d29d42d05c868c7aaaecaf2","FlyEnv-Rust-Bidirectional-Parity-Goal.md":"b8ed6bd8cdcd33c39fb446d01e5e707a06adf84a83fbfd965d1256a0a83ac315"},"target":"tool.base64-file-converter","behavior":"B64F5","reviewer":"/root/review","source":"src/render/components/Tools/Base64FileConverter/index.vue","categories":["UI","FILESYSTEM","FAILURE"],"expected":"选择或拖入文件只读取首项并展示完整 data URL，取消选择保持原结果。","scope":"Base64FileConverter.tsx → import_base64_file；单选、拖放首项、取消和路径读取失败。","forward":"B64F5.1","reverse":"B64F5.2"}
