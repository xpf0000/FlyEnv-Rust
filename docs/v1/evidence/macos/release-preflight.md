# macOS arm64 打包预检

依据源码提交 78029b1eb8af81f29aff188800a86727582587f8 在独立工作树打包。应用标识和版本沿用仓库的 FlyEnv Native PoC、com.flyenv.native.poc、0.1.0 build 1。NSH 0.8.1 的 arm64 Release runner 采用本地 ad hoc 签名。归档包含原版许可和 Rust 运行依赖声明。该构建用于验打包路径，PHP、Host 及后续工作使用各自的集成提交。

- 本地文件 `dist/v1-preflight-78029b1/FlyEnv-Native-PoC-macOS-arm64.zip`，19,289,231 字节，SHA-256 为 `cfbc1a2ede7c0cfb521ac1a2c8b9ce766fd00698b0d009142827ece425b7c99b`。
- ZIP 完整性通过。解包后 `codesign --verify --deep --strict` 通过，`file` 实际返回 Mach-O 64-bit executable arm64。同一隔离数据目录连续三次启动均看到真实窗口，启动采样为 683.0、201.6 和 210.0 ms；编译与测试并行期间的三次启动只用于冒烟检查。
- 本次以干净临时根启动并终止。完整的数据迁移、配置保存、重开、运行服务之后的正常退出、性能比较及各系统权限路径仍属于 V1 候选验证。

复现时在该 SHA 的工作树以内运行以下命令，使用 rustup 的工具链和独有 Cargo 目标目录。

```sh
nsh package --target macos --arch arm64 -o dist/v1-preflight-78029b1
python3 scripts/archive-macos.py --dist dist/v1-preflight-78029b1
unzip -tq dist/v1-preflight-78029b1/FlyEnv-Native-PoC-macOS-arm64.zip
```
