# 设置许可证与离线判断前审

固定原版 c39c72d。原版在线查询与本地验证分开，授权码和账户信息不应进入应用日志、原生 Bridge 合约样本或运行证据。测试使用内存生成的独立 RSA 密钥及模拟身份。

| 原版入口与历史 | 验收 |
| --- | --- |
| `src/shared/license.ts::verifyLicenseCode`、`src/shared/machineId.ts` | 原版私钥产生的代码只能由发布公钥恢复，明文必须与本机标识一致。无代码、格式异常、不同机器和不可读身份均不授权。机器 ID 不因某模块读取授权状态而在 UI 暴露。 |
| `src/fork/module/App/index.ts::licensesInit`、`licensesState`，历史 92e6d432、f80bef84 | 正常账户状态从后台查询；断网时使用已有代码在本机验证。在线申请和登录、绑定、转移、撤销有独立授权和网络边界。 |
| `src/main/plugins/PluginManager.ts`、`Setup/store.ts`、Cron 与 Startup Group | 许可证参与部分插件的运行资格和新增任务限制，其他平台/架构与用户开关仍然各自决定。已有多任务配置必须可读，待验许可时不能误判其已激活或清空。 |

运行 `node --experimental-transform-types tests/parity/verify-original-license.mjs` 调用原版函数。夹具以真正的 RSA 运算代替发布密钥，模拟本机、异机和不可用的身份。未加载真实设置、读取当前机器 ID、接触账户、签发服务器、付费或有效的真实许可证。
