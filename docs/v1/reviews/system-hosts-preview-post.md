# 系统 hosts 预览后审

行为项 `hosts.system-file-preview`，审查人 visual，macOS arm64。最初审查点 `286447f`，修复复验点 `0ca0b34`。原版 `c39c72d` 的 Host/Hosts.vue 从 Site 打开占窗宽 75% 的抽屉，带系统文件编辑、打开、保存及摘要冲突处理。本段产品为只读预览，提供当前文件、站点条目及预计合并结果。[原版及 Helper 前审](helper-hosts-pre.md) · [正常入口与截图](../evidence/macos/system-hosts-preview.md)

**结论**：macOS 只读预览通过。两项独立失例在冻结版本均已修复。

## 真实入口与读取范围

- 独立从空应用根打开正常 App.tsx 的 Site → Open Hosts，实际读取 `/private/etc/hosts`。1200×800 点窗口中抽屉从 x=300 开始，按钮、只读说明、路径、视图切换及等宽带行号正文可读。截图仅显示专门创建的 .invalid 站点条目。Tomcat 的历史登记及别名各产生 IPv4、IPv6 行，排除 sub.localhost。切到合并预览后故意损坏私有登记，仍能切回当前系统原文；修复登记后刷新、关闭再打开均成功。前后真实系统文件的设备、inode、mtime 和 SHA-256 完全一致。
- 独立 AppContext 路由检查读取结果与系统文件字节相等。注入输入路径或自定义条目均被拒绝。应用私有的 host.json 如指向外部临时文件，仍可读系统原文，不能生成合并结果；恢复登记后返回初始预览，外部文件字节保持。回归只对两份显式创建的临时文件做更改，诊断不打印系统原文。
- 组件回归实测系统读取失败、刷新重试、只读粘贴、关闭后旧请求返回与重开后的新响应。固定的应用读取路径只按普通用户打开，拒绝重定向、硬链接、非常规文件、二进制及超限内容。Rust 用例覆盖 CRLF、BOM、第三方同名条目、无末尾换行、重复和残缺标记。系统文件发布和 DNS 刷新均留给后续 Helper。
- 新增受控失例一：两个行内注释分别把托管标记当例子，中间第三方映射会在 `286447f` 的预计结果中消失。同样影响把标记写在现有映射尾部的两行。原版 Go 也是按子串索引；完整标记行才表明 FlyEnv 管理该区域。
- 新增受控失例二：当登记成功而标记合并失败，旧版 Site entries 因判定 `merged != null` 而隐藏已生成的映射。在 520×420 的独立窗口中切到该页持续只见错误，原文仍可读。两项失例均使用临时数据，实际系统文件保持只读。

## 红测与修订复验

初版 Rust 既有用例 7/7，而新增的行内注释回归在初版失败。修订版分别按整行识别起止标记，文件起始 BOM 原样保留，CRLF 与 LF 均可作为标记边界。同一个独立回归现已通过，模块共 8/8；该回归同时验证增加与移除方案时保留两条行尾有标记的普通映射。原版 Go 1.26.11 的 `TestManagedHosts` 组在固定原版运行 9/9，它的测试没有覆盖行内例子。

修订的桥分别表达缺少站点条目和缺少合并结果。520×420 点的独立 AppKit 案例在旧版本红、在此版本绿：切换到 Site entries 能读到 `127.0.0.1     healthy.invalid`，错误仍可见；切换到 Preview changes 无伪造正文，回到 Current file 仍有原文。[窄窗部分失败截图](../evidence/macos/system-hosts-partial-narrow.png)使用临时注入的路径、正文与错误。正式组件用例也从拒读经刷新、关闭旧请求到重开，再验证当前文件及已生成条目均能显示。

修订后的正常应用窗口、真实系统路径检查和组件用例分别再次通过；验证过程中没有向系统 hosts 发布任何内容。

## 复验命令

```sh
cargo test --locked -p flyenv-hosts
cargo test --locked -p flyenv-application --test system_hosts_preview -- --include-ignored
nsh test tests/ui/SystemHosts.test.tsx --target macos
python3 tests/ui/verify-system-hosts.py --screenshot "$TMPDIR/flyenv-system-hosts-review.png"
```

Windows、Linux、签名 Helper 授权与实际系统文件写入不在本轮验证范围。打开操作系统编辑器与 DNS 刷新也未在本段实现。
