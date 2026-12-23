# macOS arm64 · ohmyrust 等价维护复核

基线 b328ff58。以下 revision 为测试工作树父提交 7aff9358d9e872255e9445b9286ea4763c99712c，叠加本批 Rust 改动。以下为实际文件 SHA256，签章另绑定各自实现与证据。

- f43eafad07ad9feec8d36a7e688205fb00fd775903a8278a9d28332388f37152 crates/modules/tools/src/lib.rs
- 57fca7808663fa1dd082b8d0b87d9e54ff7ef9667f7d4fdde3395199c42c994e crates/application/src/composition.rs
- 57a87829ef597517d9eb7249618cf86065e8852491605eadebef944d1999b7e1 crates/modules/postgresql/src/pgadmin/mod.rs
- c3a6682aa150474d9deacaab2a4c0ca189056f677620dd38e57b0575130a9bd9 crates/modules/apache/src/service.rs
- b6021225457b6878cfcd1c17146eececa2cbaec32a7b70fa9a027aa0ebdff408 crates/modules/mongodb/src/dbgate/mod.rs
- e8adb3a81df1fb85115f4a4a416bdda603efffb96b253db3e75a7b9602573507 crates/modules/tools/src/rsa.rs
- e5c55d6c93e54c21d3f7dd04645f5a270b1ec48c1d09df20a48a6a9f0e2cba36 crates/platform/src/process.rs
- 06bd4b6a05bae3f1dd0af4670d79fd0ef8b1fd503739d9e754df92ca95dab5fc crates/modules/hosts/src/store.rs
- 4cfbece7d931282cfa64f59aaa47acb496c5f67f9490740bef241fd539e29062 crates/modules/hosts/src/caddy.rs

运行 cargo check --workspace --tests --locked 通过，受影响库测试 171 通过、6 忽略。先前 382 项 audit 错误清零。测试辅助函数显式标注 cfg(test)，生产代码传播可恢复错误，未新增审计豁免。非阻断提示包括布尔参数、克隆密度、大文件、生成代码 allow、异步文件中的同步引用及 flyenv-git 名称误判。保留现有接口和生成代码。

真实进程以私有数据目录运行 cargo test --locked -p flyenv-application --test NAME -- --ignored --nocapture --test-threads=1。apache_service 过滤 two_servers ordinary_row，Homebrew 与系统 httpd 两例。mongodb_dbgate 用 MongoDB 8.2、mongosh、MacPorts Node，一例。postgresql_pgadmin 用 17、18 与临时目录的 pgAdmin 9.17、Python 3.12，两例。均退出 0。

python3 tests/verify-ohmyrust-tools.py 对 13 项逐文件比对基线，工具分发只有 set_custom 中对已建对象的取值保护变化。其余引用逐字节一致。下列带“比对”的项目为增量静态复核，沿用各自原有平台记录，未重跑对应窗口。RSA 另外执行 tests/ui/verify-rsa.py 的 navigation、controls、layout、layout --width 800 和 swiftc tests/ui/rsa-pasteboard.swift 编译后运行，剪贴板已还原。文本加解密运行 tests/ui/verify-tools-encrypt-decrypt-text.py。图片与 JSON 的旧驱动在面板等待中超时，改为先触发按钮再驱动 AppKit，超时 150 秒。

PARITY tool.JsonParse tools.json-converter tools.json-converter.forward 7aff9358d9e872255e9445b9286ea4763c99712c 800 实窗完成排序、格式化、压缩和切换标签

PARITY tool.JsonParse tools.json-converter tools.json-converter.reverse 7aff9358d9e872255e9445b9286ea4763c99712c 取消打开后第二标签保留，切回原标签可见先前草稿

PARITY module.postgresql postgresql.pgadmin-companion P01 7aff9358d9e872255e9445b9286ea4763c99712c 17 与 18 注册并发打开保留已有凭据，执行 SQL 得到 42

PARITY module.postgresql postgresql.pgadmin-companion P02 7aff9358d9e872255e9445b9286ea4763c99712c 独立监听被拒绝，受管进程退出回收，flight 仍复用同一结果

PARITY module.apache apache.foreground-service S1 7aff9358d9e872255e9445b9286ea4763c99712c 双 httpd 前台实例独立响应 HTTP，站点根父目录仍由原路径推导

PARITY module.apache apache.foreground-service diagnostics.stderr 7aff9358d9e872255e9445b9286ea4763c99712c ordinary_row 检查本轮 stderr 与早退码，旧记录没有冒充启动结果

PARITY module.mongodb mongodb.dbgate D1 7aff9358d9e872255e9445b9286ea4763c99712c MongoDB 8.2 私有 DBGate 认证后查到目标数据库并停止

PARITY module.mongodb mongodb.dbgate D2 7aff9358d9e872255e9445b9286ea4763c99712c 比对原有进程身份拒绝分支，owner 初始化后读取增加空值错误传播，未放宽接管条件

PARITY tool.FileInfo tool.FileInfo.FI01 FI01.1 7aff9358d9e872255e9445b9286ea4763c99712c 比对 FI01.1「1200 英文浅色目录、图标与标题」调用入口与工具分发保持一致

PARITY tool.FileInfo tool.FileInfo.FI01 FI01.3 7aff9358d9e872255e9445b9286ea4763c99712c 比对 FI01.3「收藏回首页后从收藏重开」实现与基线逐字节相同，未经过修改的自定义工具写入路径

PARITY tool.FileInfo tool.FileInfo.FI02 FI02.1 7aff9358d9e872255e9445b9286ea4763c99712c 比对 FI02.1「系统单文件选择并产生结果」调用入口与工具分发保持一致

PARITY tool.FileInfo tool.FileInfo.FI02 FI02.2 7aff9358d9e872255e9445b9286ea4763c99712c 比对 FI02.2「回滚后取消面板保留结果」实现与基线逐字节相同，未经过修改的自定义工具写入路径

PARITY tool.FileInfo tool.FileInfo.FI03 FI03.1 7aff9358d9e872255e9445b9286ea4763c99712c 比对 FI03.1「路径、字节与四组本地 ISO 和原始毫秒」调用入口与工具分发保持一致

PARITY tool.FileInfo tool.FileInfo.FI03 FI03.3 7aff9358d9e872255e9445b9286ea4763c99712c 比对 FI03.3「缺失清旧、同路径恢复与目录保留属性」实现与基线逐字节相同，未经过修改的自定义工具写入路径

PARITY tool.FileInfo tool.FileInfo.FI04 FI04.1 7aff9358d9e872255e9445b9286ea4763c99712c 比对 FI04.1「abc 和空文件五项与独立实现相同」调用入口与工具分发保持一致

PARITY tool.FileInfo tool.FileInfo.FI04 FI04.2 7aff9358d9e872255e9445b9286ea4763c99712c 比对 FI04.2「262400 字节跨块摘要及源字节不变」实现与基线逐字节相同，未经过修改的自定义工具写入路径

PARITY tool.FileInfo tool.FileInfo.FI05 FI05.1 7aff9358d9e872255e9445b9286ea4763c99712c 比对 FI05.1「完成滚底、回滚看属性与重选」调用入口与工具分发保持一致

PARITY tool.FileInfo tool.FileInfo.FI05 FI05.2 7aff9358d9e872255e9445b9286ea4763c99712c 比对 FI05.2「128 MiB 转空文件、退出重开无旧结果」实现与基线逐字节相同，未经过修改的自定义工具写入路径

PARITY tool.rsa-key-generator tool.rsa-key-generator.R1 R1.1 7aff9358d9e872255e9445b9286ea4763c99712c Crypto 入口实窗进入 RSA 生成页

PARITY tool.rsa-key-generator tool.rsa-key-generator.R1 R1.2 7aff9358d9e872255e9445b9286ea4763c99712c 收藏与重开仍指向原工具入口

PARITY tool.rsa-key-generator tool.rsa-key-generator.R2 R2.1 7aff9358d9e872255e9445b9286ea4763c99712c controls 初始位数 2048，调整按既有步进

PARITY tool.rsa-key-generator tool.rsa-key-generator.R2 R2.2 7aff9358d9e872255e9445b9286ea4763c99712c 非法位数校验与后续重试逻辑未变，validation 测试通过

PARITY tool.rsa-key-generator tool.rsa-key-generator.R3 R3.1 7aff9358d9e872255e9445b9286ea4763c99712c 生成更新后公私钥仍配对，替换测试通过

PARITY tool.rsa-key-generator tool.rsa-key-generator.R3 R3.2 7aff9358d9e872255e9445b9286ea4763c99712c 比对 PKCS#1 标签拼接与原字符串一致，拒绝逻辑未变

PARITY tool.rsa-key-generator tool.rsa-key-generator.R4 R4.1 7aff9358d9e872255e9445b9286ea4763c99712c controls 和位数校验测试覆盖参数边界

PARITY tool.rsa-key-generator tool.rsa-key-generator.R4 R4.2 7aff9358d9e872255e9445b9286ea4763c99712c 更新合并与失败清空路径比对未改，替换测试通过

PARITY tool.rsa-key-generator tool.rsa-key-generator.R5 R5.1 7aff9358d9e872255e9445b9286ea4763c99712c 原生复制公钥和公钥字段一致，已恢复原剪贴板

PARITY tool.rsa-key-generator tool.rsa-key-generator.R5 R5.2 7aff9358d9e872255e9445b9286ea4763c99712c 原生复制私钥与对应 PEM 一致

PARITY tool.rsa-key-generator tool.rsa-key-generator.R6 R6.1 7aff9358d9e872255e9445b9286ea4763c99712c 800 窄窗 layout 实测单列布局，中文深色见原验收

PARITY tool.rsa-key-generator tool.rsa-key-generator.R6 R6.2 7aff9358d9e872255e9445b9286ea4763c99712c 默认宽窗 layout 校验双列布局，英文浅色见原验收

PARITY tool.SSLMake tool.SSLMake.SSL3 SSL3.1 7aff9358d9e872255e9445b9286ea4763c99712c 比对 SSL3.1「新建根与叶九文件、命名和权限」调用入口与工具分发保持一致

PARITY tool.SSLMake tool.SSLMake.SSL3 SSL3.2 7aff9358d9e872255e9445b9286ea4763c99712c 比对 SSL3.2「链、钥证、公钥位数、签名与有效期」实现与基线逐字节相同，未经过修改的自定义工具写入路径

PARITY tool.SSLMake tool.SSLMake.SSL4 SSL4.1 7aff9358d9e872255e9445b9286ea4763c99712c 比对 SSL4.1「跨目录复用、仅变 srl、四项新文件」调用入口与工具分发保持一致

PARITY tool.SSLMake tool.SSLMake.SSL4 SSL4.2 7aff9358d9e872255e9445b9286ea4763c99712c 比对 SSL4.2「无效目录无输出，复位重试」实现与基线逐字节相同，未经过修改的自定义工具写入路径

PARITY tool.ImageCompress image-compress.batch image-compress.batch.forward 7aff9358d9e872255e9445b9286ea4763c99712c 私有目录两份 64×32 图分别输出 32×16

PARITY tool.ImageCompress image-compress.batch image-compress.batch.reverse 7aff9358d9e872255e9445b9286ea4763c99712c 坏文件不阻止独立项，原图尺寸保留，覆盖备份字节测试通过

PARITY tool.SystemEnv tool.SystemEnv.ENV01 ENV01.1 7aff9358d9e872255e9445b9286ea4763c99712c 比对 ENV01.1「Development 1、两种入口、标题无星」调用入口与工具分发保持一致

PARITY tool.SystemEnv tool.SystemEnv.ENV01 ENV01.2 7aff9358d9e872255e9445b9286ea4763c99712c 比对 ENV01.2「目录收藏重开」实现与基线逐字节相同，未经过修改的自定义工具写入路径

PARITY tool.SystemEnv tool.SystemEnv.ENV02 ENV02.1 7aff9358d9e872255e9445b9286ea4763c99712c 比对 ENV02.1「只显示存在路径」调用入口与工具分发保持一致

PARITY tool.SystemEnv tool.SystemEnv.ENV02 ENV02.2 7aff9358d9e872255e9445b9286ea4763c99712c 比对 ENV02.2「七用户与二系统顺序、拒绝未知路径」实现与基线逐字节相同，未经过修改的自定义工具写入路径

PARITY tool.SystemEnv tool.SystemEnv.ENV03 ENV03.1 7aff9358d9e872255e9445b9286ea4763c99712c 比对 ENV03.1「原版行布局与按钮」调用入口与工具分发保持一致

PARITY tool.SystemEnv tool.SystemEnv.ENV03 ENV03.3 7aff9358d9e872255e9445b9286ea4763c99712c 比对 ENV03.3「Finder 选中临时 .zshrc」实现与基线逐字节相同，未经过修改的自定义工具写入路径

PARITY tool.SystemEnv tool.SystemEnv.ENV04 ENV04.1 7aff9358d9e872255e9445b9286ea4763c99712c 比对 ENV04.1「75% 抽屉、关闭销毁」调用入口与工具分发保持一致

PARITY tool.SystemEnv tool.SystemEnv.ENV04 ENV04.2 7aff9358d9e872255e9445b9286ea4763c99712c 比对 ENV04.2「实际查找替换、Esc 丢弃重开」实现与基线逐字节相同，未经过修改的自定义工具写入路径

PARITY tool.SystemEnv tool.SystemEnv.ENV05 ENV05.2 7aff9358d9e872255e9445b9286ea4763c99712c 比对 ENV05.2「连续确认保存、重开字节正确」调用入口与工具分发保持一致

PARITY tool.SystemEnv tool.SystemEnv.ENV05 ENV05.1 7aff9358d9e872255e9445b9286ea4763c99712c 比对 ENV05.1「Cmd+S 警告、取消不写」实现与基线逐字节相同，未经过修改的自定义工具写入路径

PARITY tool.SystemEnv tool.SystemEnv.ENV06 ENV06.1 7aff9358d9e872255e9445b9286ea4763c99712c 比对 ENV06.1「只读提示与禁保存、系统文件不变」调用入口与工具分发保持一致

PARITY tool.SystemEnv tool.SystemEnv.ENV06 ENV06.2 7aff9358d9e872255e9445b9286ea4763c99712c 比对 ENV06.2「Rust 拒绝链接、外部替换和系统写，保留 BOM、换行和权限位」实现与基线逐字节相同，未经过修改的自定义工具写入路径

PARITY tool.EncryptDecryptText ENC-01 ENC-01.forward 7aff9358d9e872255e9445b9286ea4763c99712c 实窗从工具目录打开加解密页，入口仍可达

PARITY tool.EncryptDecryptText ENC-01 ENC-01.reverse 7aff9358d9e872255e9445b9286ea4763c99712c 离开后再次进入能定位同一工具的两张卡片

PARITY tool.EncryptDecryptText ENC-02 ENC-02.forward 7aff9358d9e872255e9445b9286ea4763c99712c 800 与宽窗口实测卡片纵排及横排

PARITY tool.EncryptDecryptText ENC-02 ENC-02.reverse 7aff9358d9e872255e9445b9286ea4763c99712c 单侧输入后另一侧的独立字段仍保持原值

JSON 800 实窗首次重测通过空文件 Parse failed、删除第二标签后首标签仍为原值、取消另存不写入。另存完成后才连接测试导致 Saved 提示等待超时。改为确认前监听，python3 -Bu tests/ui/verify-tools-json.py --width 800 --screenshots-dir OUTPUT --export-only 已捕获 Saved 并核对文件内容。此处仅计上述覆盖范围。图片命令 python3 -Bu tests/ui/verify-tools-image-compress.py --same-directory 返回 0。

python3 scripts/check-migration.py --probe module.neo4j --only ConfigScrollbar --output docs/v1/evidence/macos/module.neo4j-probes.json 以及 module.rustfs 对应命令均退出 0。两份历史索引引用的另十项两向沿用原实测，复核影响仅为公共探针刷新。
