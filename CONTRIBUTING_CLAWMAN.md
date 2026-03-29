# Contributing to ClawMan

感谢您对 ClawMan 项目的关注！我们欢迎所有形式的贡献。

Thank you for your interest in ClawMan! We welcome all forms of contribution.

## 🤝 | 如何贡献 | How to Contribute

### 报告问题 | Reporting Issues

如果您发现了 bug 或有功能请求，请在 GitHub 上创建一个 issue：

If you find a bug or have a feature request, please create an issue on GitHub:

- [创建新 Issue](https://github.com/your-username/clawman/issues/new)
- 请提供详细的描述和复现步骤
- Please provide detailed descriptions and reproduction steps

### 提交代码 | Submitting Code

1. **Fork 本仓库 | Fork this repository**

   ```bash
   git clone https://github.com/your-username/clawman.git
   ```

2. **创建功能分支 | Create a feature branch**

   ```bash
   git checkout -b feature/amazing-feature
   ```

3. **提交更改 | Commit your changes**

   ```bash
   git commit -m 'Add some amazing feature'
   ```

4. **推送到分支 | Push to the branch**

   ```bash
   git push origin feature/amazing-feature
   ```

5. **创建 Pull Request | Create a Pull Request**

## 🛠️ | 开发环境设置 | Development Setup

### 前置要求 | Prerequisites

- Node.js 22.12+
- Rust 1.70+
- pnpm 10.18+ (推荐 | recommended)

### 设置步骤 | Setup Steps

1. **安装依赖 | Install dependencies**

   ```bash
   pnpm install
   cd src-tauri
   cargo build
   cd ..
   ```

2. **构建 OpenClaw UI | Build OpenClaw UI**

   ```bash
   pnpm ui:build
   ```

3. **运行开发模式 | Run development mode**
   ```bash
   npm run tauri:dev
   ```

## 📝 | 代码规范 | Code Standards

### Rust 代码 | Rust Code

- 遵循 Rust 官方样式指南
- 使用 `cargo fmt` 格式化代码
- 使用 `cargo clippy` 检查代码质量

### TypeScript/JavaScript 代码

- 使用 ESLint 和 Prettier
- 遵循项目现有的代码风格

### 提交信息 | Commit Messages

使用约定式提交格式：

Use conventional commit format:

```
type(scope): description

feat: add new feature
fix: fix bug
docs: update documentation
style: code style changes
refactor: code refactoring
test: add tests
chore: build process or auxiliary tool changes
```

## 🧪 | 测试 | Testing

### 运行测试 | Run Tests

```bash
# 运行所有测试 | Run all tests
pnpm test

# 运行 Rust 测试 | Run Rust tests
cd src-tauri
cargo test

# 运行类型检查 | Run type checks
pnpm tsc
```

### 测试覆盖率 | Test Coverage

我们鼓励为新功能编写测试。请确保测试覆盖率不会降低。

We encourage writing tests for new features. Please ensure test coverage does not decrease.

## 📚 | 文档 | Documentation

### 更新文档 | Updating Documentation

- 如果您添加了新功能，请更新相关文档
- README.md 应该反映最新的安装和使用说明
- API 文档应该保持最新

### 文档语言 | Documentation Languages

本项目支持中英文文档。请确保：

This project supports both Chinese and English documentation. Please ensure:

- 重要信息提供中英文版本
- 代码注释使用英文
- README 保持双语格式

## 🔍 | 代码审查 | Code Review

### 审查流程 | Review Process

所有提交都需要通过代码审查：

All submissions require code review:

1. 自动化检查必须通过
2. 至少需要一个维护者的批准
3. 解决所有审查意见

### 审查标准 | Review Criteria

- 代码质量和风格
- 测试覆盖率
- 文档完整性
- 性能影响
- 安全考虑

## 🚀 | 发布 | Releases

### 版本管理 | Version Management

我们使用语义化版本控制：

We use semantic versioning:

- MAJOR.MINOR.PATCH
- 破坏性更改会增加 MAJOR 版本
- 新功能会增加 MINOR 版本
- 错误修复会增加 PATCH 版本

### 发布流程 | Release Process

1. 更新版本号
2. 更新 CHANGELOG
3. 创建 Git 标签
4. 自动构建和发布

## 💬 | 社区 | Community

### 沟通渠道 | Communication Channels

- [GitHub Discussions](https://github.com/your-username/clawman/discussions)
- [Discord 社区](https://discord.gg/clawd)

### 行为准则 | Code of Conduct

请尊重所有社区成员，遵循友好、包容的交流方式。

Please respect all community members and follow friendly, inclusive communication practices.

## 🙏 | 致谢 | Acknowledgments

感谢所有为 ClawMan 项目做出贡献的开发者！

Thanks to all developers who contribute to the ClawMan project!

---

<p align="center">
  <strong>🦾 让我们一起构建更好的 OpenClaw 桌面体验！</strong>
  <br>
  <strong>🦾 Let's build a better OpenClaw desktop experience together!</strong>
</p>
