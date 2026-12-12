# A8.6 与主线的版本发现同机复验

macOS arm64、Rust 1.100.1。将 A8.6 `b65459a` 与主线 `81ecbdd` 分别从 Git 归档编译到独立 Cargo 目标，实际执行应用层查询。共 60 个独立 PID，三种查询方式各五轮交替，每版每轮先使用空私有数据根，再在同根重启。每次都得到同一个 Homebrew Nginx 1.27.5 行和同一个 Redis 8.6.0 行。可执行文件、版本、来源、PATH 标识、别名和安装目录完全一致。[直接顺序查询](sequential.jsonl) · [环境就绪后查询](after-ready.jsonl) · [环境就绪后批量查询](batch.jsonl)

| 当轮中位数，毫秒 | A8.6 冷 / 重开 | 主线冷 / 重开 |
| --- | ---: | ---: |
| 进程创建至首份 Nginx 列表 | 93.2 / 73.0 | 92.1 / 75.3 |
| 进程创建至第二份 Redis 列表 | 162.9 / 111.5 | 162.4 / 112.1 |
| 等待环境后，进程创建至第二份列表 | 162.5 / 109.2 | 152.7 / 112.3 |
| 等待环境后，首次实际批量查询 | 56.7 / 32.4 | 55.5 / 35.7 |

正常顺序查询冷启动的首份列表介于 92.5–503.5 ms（A8.6）和 88.4–596.5 ms（主线）。首轮较慢也保留在样本。每个进程都只运行一次 Homebrew `shellenv`，冷根执行两条真实版本命令，同根重开执行零条。两版每次单模块读取数均为 Nginx 8、Redis 52。批量刷新各有 54 次目录读取、15 次共享命中、11 次跳过已检查路径。环境复用与扫描工作量保持在同一计数上。

当前 `cache_capacity` 两项通过。300 个候选在冷进程执行 300 次版本命令，两种顺序重开均保留 300 项、执行零命令。加入大条目并删除一个普通条目后仅重做一项，持久文件为 2,181,260 字节、301 项，再次重开执行零条版本命令。64 个入口的调度复验也通过，首次仅构造、扫描和查询一个模块，退出后定时器为零。

```sh
python3 scripts/measure-version-discovery.py --revision b65459a --revision 81ecbdd \
  --verify-revision 81ecbdd --rounds 5 --compare-items --target-dir ISOLATED_TARGET \
  --output sequential.jsonl --settled-output after-ready.jsonl --batch-output batch.jsonl
cargo test --locked --offline -p flyenv-platform --test cache_capacity -- --nocapture
node --experimental-transform-types tests/architecture/scheduling.mjs
```

冷指应用数据根为空，操作系统文件页缓存保留。本轮覆盖后端版本发现的两个真实模块与同机子进程。另有从发行包观察 Nginx 可选版本行的对照。完整产品与原版的对照、空闲资源和长时间运行有各自验收。[A8.6 测量口径](../../../architecture/a8/A8.6-PERFORMANCE.md) · [发行包窗口测量](../window-fd793df/README.md)
