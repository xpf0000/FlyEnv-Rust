# macOS 旧版站点登记前审

固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。`legacy_sites_pre` 独立追踪原版 `HostFile.ts`、`Host/Index.vue`、`Host/index.ts`、`siteRuntime.ts`、模板和历史修复，然后与主侧的源码核对。范围为用户选中的旧站点登记副本和普通 PHP 站点的恢复归属。

| 行为 | 原版与验收边界 |
| --- | --- |
| LHOST01 来源和损坏处理 | fork 正常保存 `server/host.json` 会补默认 `php` 类型，再按原版 NodeRSA 逐块编码为 Base64。排序或导入后的明文数组会由正常 fork 读取转写，损坏时另写 `host.back.json`。原版页面接受 `hosts-custom.json` 明文，5 MiB 及以下通过大小检查。副本迁移需要两种格式兼容及明确的损坏结果，两类输入均应保持逐字节不变。 |
| LHOST02 站点身份及应用 | 编辑器通常写时间戳数值 ID，停放站点有字符串 ID。`#700` 把生成配置、日志、自动证书归属到 ID。同主域按各引擎及协议端口核冲突，非冲突站点允许共享主域。别名按换行切分、去空，渲染时去重。PHP 使用数值主次版本标识绑定安装，FrankenPHP 缺端口时承接 Caddy。恢复合同要核对既有目标、重复运行及旧源类型，Tomcat、Java、Node、Go、Python 的命令与 Cron 由各自拥有者处理。 |
| LHOST03 用户文件和系统边界 | 页面导入会整体替换数组，空数组会清空。旁车以域名为导出名，以站点 ID 为还原名。旁车还在异步复制时即可请求系统 Hosts 同步，同步失败不会撤回已写入的登记。导入旧资料副本须由用户预览确认，目标已有记录需明确处理冲突。系统 hosts、证书私钥、证书信任、服务重载、站点目录权限和旁车恢复要分别验证实际所有权和授权。 |

原版 `f1b87081` 引入站点导入导出及损坏备份。`26f18f30` 与 `909a48de` 分别提供 ID 命名和 FrankenPHP 旧端口行为依据。原版 `Host/Index.vue` 的页面导入可接受非必填字段省略，但当前实现对非数组、数组包含 null 等输入抛出未捕获异常。迁移应把这些输入处理成可见错误。

```sh
python3 -B tests/parity/legacy-sites/run.py --original ../FlyEnv
```

macOS arm64 已实际运行两段固定原版所有者代码。fork 夹具覆盖缺失、空文件、明文转换、多块 Base64、损坏文件、Unicode、两类 ID、别名和 PHP 版本匹配。renderer 夹具从原版 Vue 提取 `doImport`，验证取消、边界大小、错误形状、整体替换、旁车 ID 与同步失败。文件均位于临时资料目录，系统写入用可控同步回执验证顺序。原版源树未改。
