# 离线许可验证

2026-12-11，macOS arm64。原版 c39c72d 的 RSA 回放仅使用一次性合成身份和测试密钥。新版生产 AppContext 的私有测试使用 cfg(test) 注入的另一套合成签名与身份，实际走设置协议、Cron 和启动组。生产公钥拒绝合成代码。整个测试过程没有查询本机真实标识，也没有接触真实授权和账户。

```sh
/opt/homebrew/opt/node@22/bin/node --experimental-transform-types tests/parity/verify-original-license.mjs ../FlyEnv
cargo test --locked -p flyenv-application --lib licensing
python3 scripts/check-wire.py --write --self-test
```

原版回放通过同机、异机、坏码和身份不可用。首次 Rust 5 项通过。独立后审补上文件锁和真实消费失败，后续七项重复并行 100 轮通过。错码与空状态禁止第二条，错误输入不触发身份读取，合成有效码同时解锁 Cron 与启动组的第二条并在进程重开后保持。失败的重新激活保留原有代码。夹具拒绝损坏文件、软链、同名替换目录和重发的锁文件，磁盘上的代码文件权限为 0600。Wire 比对 39 个 DTO/枚举与 63 个模块方法，激活的成功和身份缺失分支还通过实际夹具路由，发布私钥从未加载。

正常窗口已实测无效代码和重新读取。旧设置的显式导入通过了私有副本、失败保留及合成签名重开的真实后端测试。系统选择器、Windows 全链与在线状态继续验收。[窗口证据](setup-local.md) · [导入记录](license-legacy-import.md)

[原版前审](../../reviews/license-offline-independent-pre.md) · [草稿审查](../../reviews/license-offline-draft.md) · [独立后审](../../reviews/license-offline-post.md)
