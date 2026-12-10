# Redis major 文件与进程独立后审

在独立工作树核对 [前审](redis-major-pre.md) 与实际 product 构造、版本扫描与缓存、偏好锁、文件和服务 provider、标准/专属桥接、模板、测试。**macOS arm64 的 Rust 正式模式本段通过。** 配置卡控件、AppKit 界面、非空认证和 Windows/Linux 运行分别验收。

- 私有测试目录初始有已安装版本而没有明确 current 时，获取目标失败。已确认选择与已扫描版本，以及缓存按二进制文件身份重新校验的实际版本，共同决定目标。来源目录可以不同，同 major 配置/数据共用；不同二进制路径的文档 token 仍有区别。替换已知 bin 后旧选择授权失效。选择非匹配主版本后旧 revision、日志 kind 与文件定位请求均不能操作新文件。验证构造保留原有 instance 和旧数据内容。
- 两个真实二进制分别为 macOS 的 Redis 7.2.1 与 8.6.0。以两个临时回环端口启动，分别读取 INFO SERVER 的 PID 比对受管 PID，同名键分别写 7 与 8，SAVE、关停、新 module 重开，GET 各自正确。禁用 RDB 的定时保存、显式启用 AOF，再写仅此阶段存在的键，真实多段 manifest 和两版重启 GET 通过。新版本的操作保留 7 的 RDB/manifest。受管目录外的文件、链接、替换文本不会因受管初始化或清理而被采纳。历史旧数据的显式导入仍待对应工作包。
- 审查时发现保存后的重启在停止旧服务期间可发生新选择。实施者将实际停止提交与新进程 attach 的选择核对串到同一文件锁。独立交错用例只暂停自己刚启动且已核对 PING 的 7 进程，发起匹配 generation 的 RestartSaved，在 Stopping 时明确选择 8，再放行原 7 结束。修订后旧请求返回错误，未重新拉起 7，也未擅自启动 8。该独立运行 1/1 通过。
- 非空 requirepass 目前显式返回 unsupported_config，由后续认证包验证。旧验证构造仍限制 Redis 参数和实例根。7/8 的真实 RDB、AOF 不能推断跨大版本文件格式双向兼容。

实际验证在 /tmp/flyenv-v1-major 运行。两份真实程序位置通过 FLYENV_TEST_REDIS_7 和 FLYENV_TEST_REDIS_8 注入，使用现有专用 Cargo 目标。cargo test -p flyenv-redis --test major -- --include-ignored --test-threads=1 为 4/4，cargo test -p flyenv-application --test redis_major --test redis_preferences 两项均过；cargo test -p flyenv-redis --lib 为 1/1。另跑上述真实进程交错用例通过。
