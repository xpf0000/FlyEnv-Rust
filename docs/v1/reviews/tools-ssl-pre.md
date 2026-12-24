# SSLMake 独立前审

审查者 /root/pre，macOS arm64，按单模块任务书 §5.2 对凭证与进程做完整前审。先独查原版、发出清单，再对照主清单 SSL1–5。两仓 git status -sb 与 git rev-parse HEAD 基线为 ../FlyEnv master c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 干净，FlyEnv-Rust main 85394a5fa7c8d99930a82e3a8d5c1615a2e3ca20 已有未提交改动，Tools 未见该入口。共享图标的 MkCert 与站点自动 SSL 不是这里的消费者。Windows 专用 Tool.win IPC 不进本次 macOS 路径。

## 独立提取

以下路径相对原版 src/render。以正式窗口 Tools 为起点，核对 components/Tools/Index.vue、SSLMake/{Module.ts,Index.vue}、style/{index,light,dark}.scss、util/Index.ts、core/Base.ts 及 src/lang/{en,zh}。

1. tool.SSLMake.SSL1　Development index 2，SSLMake，sslmake.svg，中文「SSL证书」英文「SSL Certificate Generator」。Tools 外层 p-5、卡片内 p-3、可折叠树 w-60、右区 p-4、工具条 pb-4。树、首页、搜索、收藏均走同一动态组件，like 插槽。切换工具卸载，表单初始三空、错误与 running 为假，未见草稿持久化。核对宽 800 与 1200、中英深浅、折叠和重开。共享外框复用现有证据，新增实际入口需同状态截图。
2. tool.SSLMake.SSL2　host-edit tools 纵排，固定 55px nav 左 text-xl 标题与收藏，右主按钮生成。下方 flex-1 滚动，main-wapper 内 gap-7 pt-7；六行不可缩放域名、可编辑根路径和保存路径，保留三个英文占位符，后两项追加目录图标。根单选 crt，保存选目录可新建，取消或空结果不改值。只有 trim 域名和非空保存路径必填，空显 #cc5441，任一字段改变清全部。检查粘贴、输入法、焦点、长路径、窄窗可滚动和编辑后重试。通过才 loading，字段原版仍可编辑。
3. tool.SSLMake.SSL3　域名换行分割逐项 trim 去空保序，首项去首个 *. 拼为「6位字母数字.域名」叶文件 stem 和 CN。空根在输出目录新建另一随机「6位.RootCA」，CN 为 Dev Root CA 加空格和根 stem。根 key/csr/cnf/crt，critical CA:TRUE、critical keyCertSign/cRLSign、SKI hash、AKI keyid:always,issuer。叶 ext/key/csr/crt，AKI keyid,issuer、CA:FALSE、digitalSignature/nonRepudiation/keyEncipherment/dataEncipherment，SAN 逐行 DNS.1 起含通配符，另加 IP.1 127.0.0.1。两者 RSA 2048 SHA256 3650 天。用隔离含空格目录实查链、扩展、有效期、钥证配对及产物。
4. tool.SSLMake.SSL4　已有根从所选路径取同 stem crt/key，根旁创建或更新 srl，独立输出目录仅写叶文件。重复签发核对序列变化及原根、旧叶不变。原版不存在根时在 cwd 按 basename 创建却从指定路径签发，异目录可能残留文件且失败。缺 key、错配、不可写、进程失败或最终缺叶 crt 均不得报成功；原版 catch 通用失败，finally 清 loading。无取消按钮；跨页工作需封存本次参数，避免重复提交、迟到回写和遗留进程。
5. tool.SSLMake.SSL5　原版 Base.Alert 使用 base.prompt、含根 stem 的 base.sslMakeAlert 与单确定按钮，finally 不等确认。关闭不定位，确定经 shell.showItemInFolder 定位根 crt，复用外部根时尤其注意目的地。原文提钥匙串和始终信任，实际不打开钥匙串、不自动信任、不安装。定位失败不撤销证书生成。

## 历史与差异核销

git log --follow 查 SSLMake/Index.vue、git log -S sslMakeAlert --all 查渲染层并读 git show。710cf43e 修复带空格路径，94291e9d 加滚动，9c39a143 补根 critical 和标识扩展，8e825927 显式 CAserial。git grep 与 git log --all -i -G 'sslMake|Dev Root CA' -- test 未找到专项回归，未运行原版测试。

对照主清单五组覆盖上述范围，前审通过。认可同目录缺根仍建、异目录缺根提前拒绝以免误写、完成根保留而叶暂存的适配。原版 shell 字符串和 HTML 提示不宜继承，固定 /usr/bin/openssl 参数调用，文件名单作文本，互斥、防覆盖和链接检查含 srl，拒绝危险输入，加密 key 不得交互卡死。后审核实失败后保留内容、重试、进程回收及 Finder 实际目标。本记录为源码与历史调查，未执行系统写入、生成或截图验收。

## Tomcat 宿主注册的 L2 影响 · tool.SSLMake.SSL2

/root/review 核对 src/render/components/Tools/SSLMake/Index.vue。SSLMake.tsx → choose_certificate_path(rootCA) 和 choose_project_directory。分开验证两种面板及空值提交无生成动作。

历史对照见 docs/v1/evidence/macos/sslmake/README.md。L8 fde13b0a panels 真实面板各取消和选择，L7、L23 4246bd4f 重拍空提交与输入恢复。创建新目录只核源码，延迟客户端测试不充当真机。

PARITY {"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","platform":"macos","start":"75bc79e825d7acd012b64262f401c29daf0287f3","dirty":{".agents/skills/flyenv-migration/SKILL.md":"68c475b75736379e714f9d5adbc5e3974583dca899ec28f3a61a000016c89b44","AGENTS.md":"1f695f931ff4e6892a3ada3735d53a4a44e310822ef2c04e6c617714ef4bb65f","FlyEnv-Rust-单模块迁移-Goal任务书.md":"7f608dbc082bae5b7bf7e9e287700578f32198202d29d42d05c868c7aaaecaf2","FlyEnv-Rust-Bidirectional-Parity-Goal.md":"b8ed6bd8cdcd33c39fb446d01e5e707a06adf84a83fbfd965d1256a0a83ac315"},"target":"tool.SSLMake","behavior":"tool.SSLMake.SSL2","reviewer":"/root/review","source":"src/render/components/Tools/SSLMake/Index.vue","categories":["UI","FILESYSTEM","FAILURE"],"expected":"根证书使用 .crt 文件选择，输出位置使用目录选择，取消不改值，域名或输出为空时阻止提交。","scope":"SSLMake.tsx → choose_certificate_path(rootCA) 和 choose_project_directory。分开验证两种面板及空值提交无生成动作。","forward":"SSL2.3","reverse":"SSL2.2"}

## Tomcat 宿主注册的 L2 影响 · tool.SSLMake.SSL5

/root/review 核对 src/render/components/Tools/SSLMake/Index.vue。SSLMake.tsx → reveal_ssl_root，核对所选外部根、关闭提示、旧失败提示恢复及无自动导入。

历史对照见 docs/v1/evidence/macos/sslmake/README.md。L8 fde13b0a Swift AX 确认 Finder 选中外部根，L10 4246bd4f 失败重试、旧提示消失、关闭且未安装。定位失败仅核源码。

PARITY {"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","platform":"macos","start":"75bc79e825d7acd012b64262f401c29daf0287f3","dirty":{".agents/skills/flyenv-migration/SKILL.md":"68c475b75736379e714f9d5adbc5e3974583dca899ec28f3a61a000016c89b44","AGENTS.md":"1f695f931ff4e6892a3ada3735d53a4a44e310822ef2c04e6c617714ef4bb65f","FlyEnv-Rust-单模块迁移-Goal任务书.md":"7f608dbc082bae5b7bf7e9e287700578f32198202d29d42d05c868c7aaaecaf2","FlyEnv-Rust-Bidirectional-Parity-Goal.md":"b8ed6bd8cdcd33c39fb446d01e5e707a06adf84a83fbfd965d1256a0a83ac315"},"target":"tool.SSLMake","behavior":"tool.SSLMake.SSL5","reviewer":"/root/review","source":"src/render/components/Tools/SSLMake/Index.vue","categories":["UI","FILESYSTEM","FAILURE"],"expected":"签发成功后提示，确认才定位根证书，关闭不定位，不自动安装证书。","scope":"SSLMake.tsx → reveal_ssl_root，核对所选外部根、关闭提示、旧失败提示恢复及无自动导入。","forward":"SSL5.2","reverse":"SSL5.1"}
