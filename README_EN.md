# 2048 Game - Tauri Edition

**[🇨🇳 中文](README.md) | [🇺🇸 English](README_EN.md)**

A classic 2048 puzzle game desktop application built with Tauri + Vue 3 + TypeScript.

## 🎮 Game Introduction

2048 is a simple yet addictive number puzzle game. Slide numbered tiles to merge identical numbers and aim to create the number 2048!

## ✨ Features

- 🖥️ **Cross-platform Desktop App** - Supports Windows, macOS, and Linux
- ⚡ **High Performance** - Built with Tauri and Rust backend, lightweight and smooth
- 🎨 **Modern UI** - Responsive interface built with Vue 3 and TypeScript
- 🎯 **Native Experience** - Complete desktop application experience
- 🔄 **Real-time Updates** - Smooth animations and instant feedback

## 🛠️ Tech Stack

### Frontend
- **Vue 3** - Progressive JavaScript framework
- **TypeScript** - Type-safe JavaScript superset
- **Vite** - Fast build tool

### Backend
- **Tauri** - Modern framework for building desktop applications
- **Rust** - High-performance systems programming language
- **serde** - Serialization/deserialization framework

## 📋 Requirements

- **Node.js** >= 16
- **Rust** >= 1.70
- **npm** or **yarn** or **pnpm**

## 🚀 Quick Start

### 1. Clone the Repository

```bash
git clone https://github.com/zym9863/tauri-2048.git
cd tauri-2048
```

### 2. Install Dependencies

```bash
npm install
```

### 3. Run in Development Mode

```bash
npm run tauri dev
```

### 4. Build Application

```bash
npm run tauri build
```

## 📂 Project Structure

```
tauri-2048/
├── src/                    # Vue.js frontend source code
│   ├── App.vue            # Main application component
│   ├── main.ts            # Application entry point
│   └── assets/            # Static assets
├── src-tauri/             # Tauri backend code
│   ├── src/               # Rust source code
│   │   ├── main.rs        # Main program entry
│   │   └── lib.rs         # Library file
│   ├── Cargo.toml         # Rust dependencies configuration
│   ├── tauri.conf.json    # Tauri configuration file
│   └── icons/             # Application icons
├── public/                # Public resources
├── package.json           # Node.js dependencies configuration
└── README.md             # Project documentation
```

## 🎮 How to Play

1. **Move Tiles** - Use arrow keys (↑↓←→) to move numbered tiles
2. **Merge Numbers** - When two identical numbers collide, they merge into a larger number
3. **Reach the Goal** - Keep merging until you create the number 2048
4. **Challenge Higher** - Even after reaching 2048, you can continue playing for higher scores!

## 🔧 Available Scripts

- `npm run dev` - Start Vite development server (frontend only)
- `npm run build` - Build frontend application
- `npm run preview` - Preview built application
- `npm run tauri dev` - Start Tauri development mode
- `npm run tauri build` - Build desktop application

## 💻 Recommended Development Environment

- **[VS Code](https://code.visualstudio.com/)** - Code editor
- **[Volar](https://marketplace.visualstudio.com/items?itemName=Vue.volar)** - Vue 3 language support
- **[Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode)** - Tauri development extension
- **[rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)** - Rust language support

## 🔄 TypeScript Support

Since TypeScript cannot handle type information for `.vue` files, the project defaults to marking them as generic Vue component types. If you need to get actual property types in `.vue` imports, you can enable Volar's Takeover Mode:

1. Run `Extensions: Show Built-in Extensions` in the VS Code command palette
2. Find `TypeScript and JavaScript Language Features`, right-click and select `Disable (Workspace)`
3. Run `Developer: Reload Window` from the command palette to reload the window

## 📄 License

This project is open-sourced under the MIT License. See the [LICENSE](LICENSE) file for more details.

## 🤝 Contributing

Issues and Pull Requests are welcome to improve this project!

## 📞 Contact

For any questions or suggestions, please contact us through the Issues page.

---

<div align="center">
  <p>🎮 Enjoy the game!</p>
  <p>Built with ❤️ and Tauri + Vue.js</p>
</div>
