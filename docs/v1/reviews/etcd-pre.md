# etcd 的原版调查

固定原版 `c39c72d` 把 etcd 登记在服务治理分类。页面顺序为服务、版本管理、设置文件、日志、错误日志。原版版本库开放 Static，隐藏 MacPorts，Homebrew 的公式是 `etcd`。Unix 探测 `etcd --version`、Windows 探测 `etcd.exe`。静态安装提平发行归档，须保留实际服务器和发行一同提供的 `etcdctl`、`etcdutl`。

`fork/module/ETCD/index.ts` 生成共享 `etcd.yaml` 及对应 `.default`。默认 etcd 名称为 `etcd-flyenv-test`，原版不写数据路径，实际从 fork 的 `BaseDir/etcd` 工作目录使用相对 `etcd-flyenv-test.etcd`。启动为 `--config-file` 的结构化参数，`4ce79270` 将 Unix 改成与 Windows 同样的启动契约。原版在 2379/2380 对所有网卡监听，公布地址为回环。原生默认应明确限制本地监听，读取现有资料时保留原配置和版本归属，专门验证原数据路径、换版或不可兼容状态。外部集群、TLS 与认证另按真实原版入口核查。

`c9264299` 增加配置文件和两个按完整版本命名的启动日志。原版配置显示默认文件，无常用字段。stdout 和 stderr 是独立标签，默认 etcd 将自身日志写到 stdout。Base 在 Unix 为 etcd 发送 SIGTERM，使用十秒上限，必须核对原 PID/退出而后清理登记。侧栏、公共工具和托盘需要读同一受管实例，版本管理、锁和日志操作使用现有公用契约。

真实 3.6.14 和 3.7.1 通过固定原版 `initConfig()` 生成配置。仅在隔离副本换成私有回环地址和端口，保留原版相对数据目录语义。3.6.14 在进程 98083、98090 持有 55265/55266，3.7.1 在 98100、98109 持有 55283/55284。两组真实 `etcdctl` 都观察到领导者、写入和重启重新读回，`lsof` 核对客户端和 peer 由对应进程持有，SIGTERM 后监听全部释放。首次复跑观察到 3.6.14 完成关闭并写入日志后由信号终止，退出状态为 -15；只看零退出码会把正常停止误判为失败。

```sh
python3 tests/parity/verify-original-etcd.py --original FLYENV --node NODE22 --etcd ETCD_36 ETCD_37
```

独立前审、Rust/NSH 正常入口、同状态原版窗口、软件源及其他平台继续验收。
