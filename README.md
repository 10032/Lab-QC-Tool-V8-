# Lab QC Tool V8 (实验室质控助手)

[![Rust](https://img.shields.io/badge/language-Rust-orange.svg)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

一款基于 Rust 开发的高性能实验室质控数据生成与 Westgard 规则分析工具。专为 LIS (实验室信息系统) 调试与质控管理流程优化设计。

## 🌟 核心特性

- **Westgard 多规则自动分析**: 内置 1-3s, 2-2s, R-4s, 10x, 7t 等经典质控规则检查。
- **高性能数据模拟**: 支持正态分布 (Normal) 与对数正态分布 (Log-Normal) 的数据生成，模拟真实质控场景。
- **智能化录入**: 集成 F6 全局快捷键，支持自动模拟键盘录入，大幅提升数据进入 LIS 系统的效率。
- **配置持久化**: 自动记忆用户设置，实现“随开随用”。
- **精美可视化**: 提供实时质控图表 (Levey-Jennings Plot)，支持异常点自动标记。
- **标准导出**: 支持一键导出详细的质控数据与分析报告至 CSV。

## 🚀 快速开始

### 预编译版本
1. 前往 [Releases](../../releases) 页面下载最新的 `exe` 文件。
2. 双击运行即可（无需安装 Rust 环境）。

### 自行编译
确保您的系统中已安装 Rust (1.75+):

```bash
git clone https://github.com/YourUsername/qc_tool_v8.git
cd qc_tool_v8
cargo run --release
```

## 🛠️ 技术架构

项目采用了清晰的模块化设计：
- `models`: 数据模型与序列化。
- `logic`: 质控算法核心引擎。
- `automation`: 自动化录入与监听逻辑。
- `ui`: 基于 `egui` 的高性能响应式界面。
- `app`: 应用状态与生命周期管理。

## 📄 开源协议

本项目采用 [MIT License](LICENSE) 协议。

---
*Developed with ❤️ for Medical Laboratory Engineers.*
