# Caddy 切换的失败回执

macOS arm64 的正式路由使用 Caddy 2.8.4 与 2.11.2。在私有测试目录内，一个启动门只延后第二套真实 Caddy 的 run，版本识别、adapt、validate、HTTP 服务和实际争用端口的错误均由真实引擎处理。新装的测试应用根与发布安装互相隔离。

初始 3050fb0 的测试在具名组启动另一个安装时失败，错误目标实际获得 PID 83900。修改后相同请求返回 inUse，原 PID 和主页继续服务。正常行请求在候选端口通过预检后才遇到新的回环监听，Caddy 启动失败。旧运行快照恢复为新的自有 PID，并继续按旧程序和旧端口提供原首页。磁盘保留用户刚保存的候选配置，偏好保持原值。如果旧监听也被占用，回执 recovery 同时包含候选身份、目标端口与旧程序恢复失败的原因，此时不再显示运行 PID。

另在自动重启的候选已生成但尚未就绪时，通过具名 stop 发出更新的意图。重启回执 superseded，停止回执 stopped，端口释放。正常普通行切换成功时由 ServiceManager 收到新 PID/身份后再提交偏好。

```sh
FLYENV_TEST_CADDY_BINS="/opt/homebrew/bin/caddy:$HOME/Library/PhpWebStudy/env/caddy/caddy" cargo test --locked -p flyenv-application --test caddy_service -- --ignored --nocapture --test-threads=1
cargo clippy --locked -p flyenv-caddy --all-targets -- -D warnings
tsc --noEmit --skipLibCheck -p tsconfig.json
```

三条命令退出 0；真实应用路由 2/2。正常 AppKit 的初始两套引擎图与最初后审记录见[后审](../../reviews/caddy-service-post.md)，本修订的窗口操作另交独立复核。
