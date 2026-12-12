# 正常应用中的 Redis 7 / 8

macOS arm64，正常 App.tsx，FLYENV_ARCH_REDIS=0，NSH 0.8.1。只在临时根持久化。使用本机 Homebrew 的 8.6.0 和从 MacPorts 已下载软件包隔离提取的 7.2.1。未修改系统软件包。

签名 `eae1a62` 的包内追加验收通过。使用本机已安装的 Homebrew 8.6.0 和 MacPorts 已下载归档中的 7.2.1，后者只提取一个 `redis-server` 到临时目录。应用的实际 Redis 页面分别生成按 major 归属的配置，测试从各份私有文件写入空闲回环端口 54158、54159。启动后核对真实版本、PID、`PONG` 及 `CONFIG GET dir`，同名键分别写入和 `SAVE`，独立检查日志和 `db-7`、`db-8` 的 RDB。重开时恢复 8.6.0 选择和原值，运行期间 7.2.1 行的启动禁用。停止 8.6.0 后从 7.2.1 行启动并读回另一值。应用正常退出后各受测 PID、端口及 PID 文件均回收，脚本退出 0。[包内复跑命令](release-preflight-eae1a62.md)

```sh
export PATH="$HOME/.cargo/bin:$PATH"
python3 tests/ui/verify-redis-major.py \
  --redis7 /tmp/flyenv-v1-redis-major-bins/v7/bin/redis-server \
  --redis8 /opt/homebrew/bin/redis-server \
  --screenshots-dir /tmp/flyenv-product-redis-images
nsh test tests/ui/RedisFiles.test.tsx --target macos
node --experimental-transform-types tests/architecture/redis-common.mjs
```

正式入口首次未选版本时显示版本页。从服务列表选中后进入配置页，通过原生表单各自修改端口并保存。对两份完整配置逐字节比较，只有 port 一处变化。PID 文件、实际 RESP INFO 的 PID 与主版本、CONFIG GET dir 的 db-N 路径一致。两个日志页读到对应的 Redis ready 消息。截图记录 [7 配置](redis-7-common.png)、[7 日志](redis-7-log.png)、[8 配置](redis-8-common.png)、[8 日志](redis-8-log.png)。

| 版本 | 服务 PID | 私有回环端口 | 操作结果 |
| --- | --- | --- | --- |
| 7.2.1 | 96642 | 50924 | 空库，SET 7、SAVE、停止，从版本行重新启动并 GET 7 |
| 8.6.0 | 96760 | 50987 | 空库，SET 8、SAVE、停止，从版本行重新启动并 GET 8 |

两次直接点击未选行启动，均由真实偏好持久化确认后运行。两个 dump.rdb 的 SHA-256 不同；应用重开后恢复 8 的选择及实际保存端口。正式根未创建旧验证实例目录。命令退出 0。原生迟到目标用例 1/1 通过；六个配置字段的文本解析与编辑断言 3/3 通过。一个较早测试在从日志页回到服务页时过早点击，等待实际服务行再次出现后完整重跑通过。RDB/AOF 服务级验证与资源归属见 [Rust 测试](redis-major.md)。Finder、Windows、Linux 和 Commander 均另行验证。
