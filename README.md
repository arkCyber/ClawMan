# 🦞 ClawMan - OpenClaw Desktop Wrapper

<p align="center">
    <picture>
        <source media="(prefers-color-scheme: light)" srcset="https://raw.githubusercontent.com/openclaw/openclaw/main/docs/assets/openclaw-logo-text-dark.svg">
        <img src="https://raw.githubusercontent.com/openclaw/openclaw/main/docs/assets/openclaw-logo-text.svg" alt="ClawMan" width="500">
    </picture>
</p>

<p align="center">
  <strong>🦾 Native Desktop Experience for OpenClaw</strong>
</p>

<p align="center">
  <a href="https://github.com/your-username/clawman/actions/workflows/ci.yml?branch=main"><img src="https://img.shields.io/github/actions/workflow/status/your-username/clawman/ci.yml?branch=main&style=for-the-badge" alt="CI status"></a>
  <a href="https://github.com/your-username/clawman/releases"><img src="https://img.shields.io/github/v/release/your-username/clawman?include_prereleases&style=for-the-badge" alt="GitHub release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-blue.svg?style=for-the-badge" alt="MIT License"></a>
</p>

## 🌟 | 项目简介

**ClawMan** 是一个基于 Tauri 2.0 的桌面应用程序，为 OpenClaw AI 助手提供原生桌面体验。它将 OpenClaw Gateway 包装为独立模块，提供系统托盘集成、后台运行和原生桌面功能。

**ClawMan** is a desktop application based on Tauri 2.0 that provides a native desktop experience for the OpenClaw AI assistant. It wraps the OpenClaw Gateway as an independent module, providing system tray integration, background operation, and native desktop features.

## ✨ | 主要特性

- 🖥️ **原生桌面体验** - 基于 Tauri 2.0 的现代化桌面应用
- 🔄 **独立模块更新** - OpenClaw Gateway 可独立更新，无需重装应用
- 🎯 **系统托盘集成** - 最小化到系统托盘，后台持续运行
- 🚀 **自动启动** - 应用启动时自动启动 OpenClaw Gateway
- 🛡️ **进程管理** - 智能监控和管理 Gateway 进程状态
- 🌐 **多渠道支持** - 完整支持 OpenClaw 的所有通信渠道

### Key Features

- 🖥️ **Native Desktop Experience** - Modern desktop app based on Tauri 2.0
- 🔄 **Independent Module Updates** - OpenClaw Gateway can be updated independently
- 🎯 **System Tray Integration** - Minimize to system tray, runs in background
- 🚀 **Auto-start** - Automatically starts OpenClaw Gateway when app launches
- 🛡️ **Process Management** - Intelligent monitoring and management of Gateway processes
- 🌐 **Multi-channel Support** - Full support for all OpenClaw communication channels

## 🏗️ | 技术架构

### Core Technologies

- **Frontend**: Tauri 2.0 + OpenClaw WebUI (Lit + Vite)
- **Backend**: Rust + Tokio async runtime
- **IPC**: Tauri Commands for Gateway control
- **Process Management**: Rust std::process with health monitoring

### Architecture

```
┌─────────────────┐    IPC Commands    ┌──────────────────┐
│   ClawMan UI    │ ◄─────────────────► │  OpenClaw Gateway│
│  (Tauri Window) │                    │   (Node.js)      │
└─────────────────┘                    └──────────────────┘
         │                                     │
         │                                     │
    System Tray                           WebUI (Port 18789)
         │                                     │
         ▼                                     ▼
    Native OS                        AI Assistant Services
```

## 🚀 | 快速开始

### Prerequisites

- Node.js 22.12+
- Rust 1.70+
- pnpm 10.18+ (recommended)

### Installation

1. **Clone the repository**

   ```bash
   git clone https://github.com/your-username/clawman.git
   cd clawman
   ```

2. **Install dependencies**

   ```bash
   # Install OpenClaw dependencies
   pnpm install

   # Install Tauri dependencies
   cd src-tauri
   cargo build
   cd ..
   ```

3. **Build OpenClaw WebUI**

   ```bash
   pnpm ui:build
   ```

4. **Run the application**

   ```bash
   # Development mode
   npm run tauri:dev

   # Or build for production
   npm run tauri:build
   ```

### Quick Start (English)

1. **Clone the repository**

   ```bash
   git clone https://github.com/your-username/clawman.git
   cd clawman
   ```

2. **Install dependencies**

   ```bash
   # Install OpenClaw dependencies
   pnpm install

   # Install Tauri dependencies
   cd src-tauri
   cargo build
   cd ..
   ```

3. **Build OpenClaw WebUI**

   ```bash
   pnpm ui:build
   ```

4. **Run the application**

   ```bash
   # Development mode
   npm run tauri:dev

   # Or build for production
   npm run tauri:build
   ```

## 📁 | 项目结构

```
clawman/
├── src-tauri/              # Tauri 应用程序
│   ├── src/
│   │   ├── lib.rs         # 主要应用程序逻辑
│   │   ├── commands.rs    # Tauri 命令
│   │   ├── gateway.rs     # Gateway 进程管理
│   │   └── tray.rs        # 系统托盘
│   ├── Cargo.toml         # Rust 依赖
│   └── tauri.conf.json    # Tauri 配置
├── dist/control-ui/        # 构建的 OpenClaw WebUI
├── ui/                     # OpenClaw WebUI 源码
├── src/                    # OpenClaw 核心源码
├── scripts/                # 构建和工具脚本
├── docs/                   # 文档
└── README.md              # 本文件
```

### Project Structure (English)

```
clawman/
├── src-tauri/              # Tauri application
│   ├── src/
│   │   ├── lib.rs         # Main application logic
│   │   ├── commands.rs    # Tauri commands
│   │   ├── gateway.rs     # Gateway process management
│   │   └── tray.rs        # System tray
│   ├── Cargo.toml         # Rust dependencies
│   └── tauri.conf.json    # Tauri configuration
├── dist/control-ui/        # Built OpenClaw WebUI
├── ui/                     # OpenClaw WebUI source
├── src/                    # OpenClaw core source
├── scripts/                # Build and utility scripts
├── docs/                   # Documentation
└── README.md              # This file
```

## 🔧 | 开发指南

### Development Commands

```bash
# 开发模式运行
npm run tauri:dev

# 构建生产版本
npm run tauri:build

# 构建 OpenClaw UI
pnpm ui:build

# 开发 OpenClaw UI
pnpm ui:dev

# 运行测试
pnpm test

# 代码检查
pnpm check
```

### Building from Source

1. **Ensure dependencies are installed**

   ```bash
   # Check Node.js version
   node --version  # Should be 22.12+

   # Check Rust version
   rustc --version  # Should be 1.70+
   ```

2. **Build all components**

   ```bash
   # Build OpenClaw WebUI
   pnpm ui:build

   # Build Tauri app
   npm run tauri:build
   ```

3. **Run the application**
   ```bash
   # The built executable will be in:
   # - macOS: src-tauri/target/release/bundle/macos/ClawMan.app
   # - Linux: src-tauri/target/release/bundle/deb/clawman_*.deb
   # - Windows: src-tauri/target/release/bundle/msi/ClawMan_*.msi
   ```

## 🎯 | 使用说明

### Basic Usage

1. **启动应用** - 运行 ClawMan 桌面应用
2. **自动连接** - 应用会自动启动并连接到 OpenClaw Gateway
3. **配置助手** - 在 WebUI 中配置 AI 模型和通信渠道
4. **后台运行** - 关闭窗口后，程序会在系统托盘中继续运行

### System Tray Features

- **显示/隐藏** - 点击托盘图标显示/隐藏主窗口
- **重新应用本地模型** - 重新配置本地 AI 模型设置
- **完全退出** - 停止 Gateway 并退出应用

## 🔌 | API 参考

### Tauri Commands

| Command                        | Description              | Parameters | Returns                                     |
| ------------------------------ | ------------------------ | ---------- | ------------------------------------------- |
| `start_gateway`                | 启动 OpenClaw Gateway    | None       | `Result<String, String>`                    |
| `stop_gateway`                 | 停止 OpenClaw Gateway    | None       | `Result<String, String>`                    |
| `gateway_status`               | 获取 Gateway 状态        | None       | `Result<GatewayStatus, String>`             |
| `gateway_health`               | 检查 Gateway 健康状态    | None       | `Result<bool, String>`                      |
| `reapply_local_model_defaults` | 重新应用本地模型默认设置 | None       | `Result<String, String>`                    |
| `local_model_bootstrap_status` | 获取本地模型引导状态     | None       | `Result<LocalModelBootstrapStatus, String>` |

### Data Structures

```rust
pub struct GatewayStatus {
    pub running: bool,
    pub uptime_seconds: Option<u64>,
    pub last_error: Option<String>,
}

pub struct LocalModelBootstrapStatus {
    pub marker_present: bool,
    pub default_model_target: String,
    pub configured_primary_model: Option<String>,
    pub ollama_base_url: String,
    pub ollama_cli_available: bool,
    pub ollama_model_ready: bool,
    pub ollama_endpoint_reachable: bool,
}
```

## 🤝 | 贡献指南

### Contributing

我们欢迎所有形式的贡献！请遵循以下步骤：

1. Fork 本仓库
2. 创建功能分支 (`git checkout -b feature/AmazingFeature`)
3. 提交更改 (`git commit -m 'Add some AmazingFeature'`)
4. 推送到分支 (`git push origin feature/AmazingFeature`)
5. 创建 Pull Request

### Development Guidelines

- 遵循 Rust 和 TypeScript 的最佳实践
- 确保所有测试通过
- 更新相关文档
- 保持代码风格一致

## 📄 | 许可证

本项目采用 MIT 许可证 - 查看 [LICENSE](LICENSE) 文件了解详情。

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🔗 | 相关链接

### Links

- [OpenClaw 官方仓库](https://github.com/openclaw/openclaw)
- [OpenClaw 官方文档](https://docs.openclaw.ai)
- [Tauri 官方文档](https://tauri.app/)
- [Discord 社区](https://discord.gg/clawd)

### Acknowledgments

- 感谢 [OpenClaw](https://github.com/openclaw/openclaw) 项目提供的优秀 AI 助手框架
- 感谢 [Tauri](https://tauri.app/) 团队提供的跨平台桌面应用框架
- 感谢所有贡献者和社区成员的支持

---

<p align="center">
  <strong>🦾 Made with ❤️ for the OpenClaw community</strong>
</p>
