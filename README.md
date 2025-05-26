# 2048 Game - Tauri Edition

**[🇨🇳 中文](README.md) | [🇺🇸 English](README_EN.md)**

一个使用 Tauri + Vue 3 + TypeScript 构建的经典2048拼图游戏桌面应用。

## 🎮 游戏简介

2048是一个简单而令人上瘾的数字拼图游戏。通过滑动数字方块，将相同的数字合并，目标是创造出数字2048！

## ✨ 特性

- 🖥️ **跨平台桌面应用** - 支持 Windows、macOS 和 Linux
- ⚡ **高性能** - 基于 Tauri 和 Rust 后端，体积小巧且运行流畅
- 🎨 **现代UI** - 使用 Vue 3 和 TypeScript 构建的响应式界面
- 🎯 **原生体验** - 完整的桌面应用体验
- 🔄 **实时更新** - 流畅的动画和即时反馈

## 🛠️ 技术栈

### 前端
- **Vue 3** - 渐进式 JavaScript 框架
- **TypeScript** - 类型安全的 JavaScript 超集
- **Vite** - 快速的构建工具

### 后端
- **Tauri** - 构建桌面应用的现代框架
- **Rust** - 高性能系统编程语言
- **serde** - 序列化/反序列化框架

## 📋 环境要求

- **Node.js** >= 16
- **Rust** >= 1.70
- **npm** 或 **yarn** 或 **pnpm**

## 🚀 快速开始

### 1. 克隆项目

```bash
git clone https://github.com/zym9863/tauri-2048.git
cd tauri-2048
```

### 2. 安装依赖

```bash
npm install
```

### 3. 开发模式运行

```bash
npm run tauri dev
```

### 4. 构建应用

```bash
npm run tauri build
```

## 📂 项目结构

```
tauri-2048/
├── src/                    # Vue.js 前端源代码
│   ├── App.vue            # 主应用组件
│   ├── main.ts            # 应用入口文件
│   └── assets/            # 静态资源
├── src-tauri/             # Tauri 后端代码
│   ├── src/               # Rust 源代码
│   │   ├── main.rs        # 主程序入口
│   │   └── lib.rs         # 库文件
│   ├── Cargo.toml         # Rust 依赖配置
│   ├── tauri.conf.json    # Tauri 配置文件
│   └── icons/             # 应用图标
├── public/                # 公共资源
├── package.json           # Node.js 依赖配置
└── README.md             # 项目说明文档
```

## 🎮 游戏玩法

1. **移动方块** - 使用方向键（↑↓←→）移动数字方块
2. **合并数字** - 当两个相同的数字相撞时，它们会合并成一个更大的数字
3. **达成目标** - 继续合并直到创造出数字2048
4. **挑战更高** - 即使达到2048，你也可以继续游戏，挑战更高的分数！

## 🔧 可用脚本

- `npm run dev` - 启动 Vite 开发服务器（仅前端）
- `npm run build` - 构建前端应用
- `npm run preview` - 预览构建后的应用
- `npm run tauri dev` - 启动 Tauri 开发模式
- `npm run tauri build` - 构建桌面应用

## 💻 推荐开发环境

- **[VS Code](https://code.visualstudio.com/)** - 代码编辑器
- **[Volar](https://marketplace.visualstudio.com/items?itemName=Vue.volar)** - Vue 3 语言支持
- **[Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode)** - Tauri 开发扩展
- **[rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)** - Rust 语言支持

## 🔄 TypeScript 支持

由于 TypeScript 无法处理 `.vue` 文件的类型信息，项目默认将它们标记为通用 Vue 组件类型。如果需要在 `.vue` 导入中获得实际的属性类型，可以启用 Volar 的接管模式：

1. 在 VS Code 命令面板中运行 `Extensions: Show Built-in Extensions`
2. 找到 `TypeScript and JavaScript Language Features`，右键选择 `Disable (Workspace)`
3. 通过命令面板运行 `Developer: Reload Window` 重新加载窗口

## 📄 许可证

本项目基于 MIT 许可证开源。查看 [LICENSE](LICENSE) 文件了解更多详情。

## 🤝 贡献

欢迎提交 Issues 和 Pull Requests 来改进这个项目！

## 📞 联系

如有任何问题或建议，请通过 Issues 页面联系我们。

---

<div align="center">
  <p>🎮 享受游戏乐趣！</p>
  <p>用 ❤️ 和 Tauri + Vue.js 构建</p>
</div>
