import { registerMessages } from "../../lang/index"

export const descriptions = ["consul", "etcd", "rnacos", "temporal", "temporal-cli"]
registerMessages("setup", {
  "consul": [
    "Service discovery and configuration for distributed applications.",
    "为分布式应用提供服务发现和配置。"
  ],
  "etcd": [
    "Distributed key-value store for service configuration and state.",
    "用于服务配置和状态的分布式键值存储。"
  ],
  "rnacos": [
    "Service discovery and centralized configuration management.",
    "服务发现和集中式配置管理。"
  ],
  "temporal": [
    "Reliable orchestration of application workflows and long-running processes.",
    "可靠地编排应用工作流和长时间运行的进程。"
  ],
  "temporal-cli": [
    "Command-line tool for managing and interacting with Temporal.",
    "用于管理和操作 Temporal 的命令行工具。"
  ],
  "base": [
    "Setting",
    "通用"
  ],
  "module": [
    "Module",
    "模块"
  ],
  plugins: ["Plugins", "插件"],
  trayStyle: ["Tray Popup Style", "托盘弹窗样式"],
  classic: ["Classic", "经典"],
  modern: ["Modern", "现代"],
})
