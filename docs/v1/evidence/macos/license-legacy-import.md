# 从用户选中的旧版设置导入离线许可

macOS arm64，原版 c39c72d。ConfigManager 将旧设置写入 Electron userData 下的 user.json，IPCHandler 更新 setup.license，ServerManager 从同一键读取。新版设置页新增明确的系统选取操作。原版共享 license.ts 的签名校验及绑定方式延用既有 Authority。[原版调查](../../reviews/license-offline-independent-pre.md)

- **数据与所有者。** 原生选择器仅将选中的路径交给 Rust。常规 JSON 请求不提供传入路径的导入路由。选择结果只返回既有许可证状态或取消。只读打开 user.json，校验常规文件、大小上限 5 MiB、路径及打开文件的磁盘身份、尺寸和变更时间。按命名字段提取 setup.license，忽略其他设置。签名通过后才在新版受管目录保存规范代码。
- **私有文件。** 实际临时旧设置包含独立测试签名与无关字段。成功导入后重读及重开均有效，目标文件只包含规范化的 code，源文件逐字相同。缺字段、null、错码、错设备、缺身份、截断、非字符串及以数组冒充对象均保留原许可。目录、软链接、超限文件及路径换成另一份同名同长文件均拒绝。故意替换目标许可目录后，写入失败保留旧源和既有许可，替换目录中没有新记录。
- **交互。** 将实际设置组件的回调连接到模拟选择结果，覆盖取消、缺码、错码、身份不可用、读取失败及成功，手动输入草稿保留。正常窗口用例新增导入按钮可用断言。本次未启动 AppKit，系统选择器的实际打开、选择及取消将单独验收。
- **边界。** 测试均用测试签名、模拟机器身份及临时配置。未访问真实 Electron 用户目录、账户或许可证服务器。Linux 真机和 Windows 许可存储仍待核验。

许可证 Rust 9/9，wire 39 个 DTO/枚举及 63 个模块方法。原生扩展构建并生成无路径参数的 importLegacyLicense 声明，TypeScript、Clippy、格式及架构反例检查通过。

```sh
cargo test --locked -p flyenv-application --lib licensing::
cargo clippy --locked -p flyenv-application --lib -- -D warnings
cargo check --locked -p flyenv-native
nsh check
python3 scripts/check-wire.py --self-test
python3 scripts/check-architecture.py --self-test
```
