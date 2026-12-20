# SSLMake 独立后审

审查者 /root/post，按单模块任务书 §5.6 复核 macOS arm64。对照干净的 ../FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 的 src/render/components/Tools/SSLMake/Index.vue、[前审 SSL1–5](tools-ssl-pre.md)、fde13b0aec5d8e5996d2f4dbe2f2be82f92fd541 的实际 git show 和当前工作树。读 tests/ui/verify-ssl.py、packaged-application.swift 的 SSL 分支、[截图与原版度量](../evidence/macos/sslmake/) 和主代理的运行日志，未另起进程重测。原版是隔离 renderer，保留 Tools 祖先，仅加载目标工具。新版是带隔离配置的 App.tsx 正式入口，包含原有未提交 Tools 样式，不能把整窗外观归于单独提交。

## 逐项核对

- tool.SSLMake.SSL1 通过。wide 真实点击 nav-tools → Development 第三项，收藏后回首页从收藏重开，保存路径重置。narrow 搜索 SSLMake 后打开。原版图缺应用左栏且没有其他工具，不能由图推断排序。源码核对注册、收藏共用入口和卸载清空。最初 wide、narrow 均未找到 nav-tools，隔离配置后 /tmp/ssl-{wide,narrow}-2.log 均通过。
- tool.SSLMake.SSL2 对照 1200×800 英浅、800×600 中深各 default、required、filled。两端正文分别自 x=563、88 开始，域名框 y=168 高 136，路径框 y=332、392 高 32。标题、星标、右按钮、三个英文占位、追加目录按钮和 28 间距对应。空提交仅域名、保存路径报红，组合输入取消、两行粘贴后填 /tmp/SSL Demo，红框消失。NSH 使用主题色和原生字重，filled 保留焦点环。两种 AppKit 面板均实际取消保值和确认回填。新建目录、长路径、短高度滚动未单独操作。
- tool.SSLMake.SSL3 通过。/tmp/ssl-issue.log 的 issue 先用不存在目录触发失败并核对无文件、按钮可用，再成功生成 9 项。脚本读真实根与叶，比较公钥和 key 权限 0600、验链、3650 天、2048 位、SHA256、根 critical 与标识、叶用途及按序通配符与裸域、回环 IP。命令参数和配置核对 CN、扩展与命名。固定可执行文件、独立参数、隔离环境、私有临时目录，无密钥回传。
- tool.SSLMake.SSL4 通过。/tmp/ssl-rust.log 两个针对性测试覆盖危险输入、缺根异目录、同名文件、缺失或错配 key、符号链接、锁冲突与重试。/tmp/ssl-panels.log 的 panels 在含空格目录新建指定根，再从另一目录复用，逐字节检查旧文件仅 srl 变化，新目录 4 项，复验链与钥证。进程走 command::isolated_output，单次 20 秒监管，passin 非交互。Tools 持有 running 和结果，提交快照独立于页面字段，清理不会写回新草稿。宿主强退、运行中切页、加密 key 与权限拒绝仅核源码，未作实机断言。
- tool.SSLMake.SSL5 通过。issue 关闭提示并断言消失，源码关闭路径不调用定位。panels 点击确认，Swift 校验 Finder 目录或唯一标记及目标选中项，日志明确确认外部 Development CA.crt 所对应的选择。提示改为纯文本说明手动信任，无安装或自动信任。定位失败分支独立通知，仅核源码。
- 桥接新增 sslMake 请求三字符串、响应根路径。macOS wire 样本走真实请求。前两次 rustc 1.86 不兼容，/tmp/ssl-wire3.log 匹配 81 个 DTO/枚举与 567 个方法。未将其他平台样本当实机通过。

## 发现与处置

1. SSL2 初拍 required 悬停时共享 button 的 hover:bg-accent 覆盖主色，浅色白字近乎不可读。issue-prompt 中亦可见上次失败的 12 秒通知。已反馈主代理并完成下述定向复核。
2. SSL4 使用不覆盖的硬链接逐项发布，crt 最后可见。晚期 I/O 失败可能保留已完成根、已推进的序列或部分新文件。接受该边界，符合不覆盖旧文件和失败不报成功的要求。该机制依赖支持硬链接的文件系统及协作锁，不保证整组原子写入。

## 定向复核与结论

复核 4246bd4f0d22bf24e5bc1e266e80f0df4a8b24d4 及 /tmp/ssl-{wide,narrow,issue}-final.log，三组均通过。重读六张表单与成功提示复拍图，主按钮在 required 悬停时保留可读蓝底，错误色使用 form-error #cc5441，暗色输入底色沿用 form-surface 略深于原版，接受主题差异。有效重试仅清除当前 tools.sslFail，成功时断言 Fail 数为零，截图中旧通知已消失。面板与签发实现未变，沿用 panels、Rust 与 wire 既有结果。SSL1–5 在本轮 macOS 范围后审通过，无剩余阻塞或高优先级发现。上述未实测边界不计为系统验证。

### tool.SSLMake.SSL2 延迟请求补核

核对 tests/ui/SSLMake.test.tsx、SSLMakeProbe.tsx 与 /tmp/ssl-fixture.log，macOS 组件测试 1/1 通过。探针使用生产 createSslTool 和可控延迟客户端，提交后编辑路径并卸载、重挂 Header 和表单，确认按钮提交后及重挂后均禁用，重挂时保存路径为空。完成后关闭提示，已提交参数仍为去空格的 local.test 和 /tmp/original，新草稿 /new 未被覆盖，按钮可用。该证据覆盖界面禁用与状态隔离，未计为重复请求次数断言或正式整窗切页签发。
