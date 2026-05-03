# Commit Dioxus (Next.js to Dioxus Migration)

这是一个从 **Next.js + TailwindCSS v4** 迁移到 **Dioxus 0.7 + TailwindCSS v4** 的示例项目。它展示了如何利用 Rust 的高性能和类型安全，同时保留现代前端开发（如 TailwindCSS v4 的 CSS-first 体验）的灵活性。

## 🚀 特性

- **Dioxus 0.7 (Fullstack)**: 使用 Rust 编写高性能、跨平台的 Web 应用。
- **TailwindCSS v4**: 采用全新的 CSS-first 配置模型，内置 Lightning CSS 引擎。
- **类型安全路由**: 利用 Dioxus Router 实现编译时检查的路由跳转。
- **SSR/Hydration**: 支持全栈开发模式，提供更快的首屏加载速度。
- **自定义 UI 组件库**: 基于 `dioxus-ui` 的本地扩展（位于 `../dioxus-ui`）。

## 🛠️ 技术栈

- **语言**: [Rust](https://www.rust-lang.org/)
- **Web 框架**: [Dioxus](https://dioxuslabs.com/)
- **样式**: [TailwindCSS v4](https://tailwindcss.com/blog/tailwindcss-v4-alpha) (通过 npx 直接运行)

## 📁 项目结构

```text
.
├── src/                # Rust 源代码 (Dioxus 组件与逻辑)
├── styles/             # TailwindCSS 源码
│   └── globals.css     # 包含 @import "tailwindcss" 和 @source 扫描指令
├── assets/             # 静态资源 (生成的 main.css 存放于此)
├── Dioxus.toml         # Dioxus 项目配置
└── Cargo.toml          # Rust 依赖管理
```

## ⌨️ 本地开发

### 1. 准备工作

确保你已经安装了 Rust 环境和 [Dioxus CLI](https://dioxuslabs.com/learn/0.7/getting_started)。

```bash
# (可选) 确保 Dioxus CLI 是最新版本
cargo install dioxus-cli --force
```

### 2. 运行 TailwindCSS v4 (编译 & 监听)

Tailwind v4 推荐直接使用其 CLI。你无需安装 `node_modules`，直接通过 `npx` 运行：

```bash
npx @tailwindcss/cli -i ./styles/globals.css -o ./assets/main.css --watch
```

### 3. 运行 Dioxus 开发服务器

在另一个终端窗口中启动 Dioxus：

```bash
dx serve
```

访问 `http://localhost:8080` 即可预览项目。

## 🔄 迁移笔记 (Next.js -> Dioxus)

- **无 Node.js 依赖**: 通过 `npx` 运行 Tailwind CLI，使项目保持纯净的 Rust 环境。
- **从 JSX 到 RSX**: 大部分 HTML 标签和类名可以保持不变，但需要将 `className` 改为 `class`。
- **CSS-first Tailwind**: 在 Tailwind v4 中，所有的扫描规则定义在 `globals.css` 的 `@source` 指令中：
  ```css
  @source "../src/**/*.rs";
  ```
- **数据获取**: 将 Next.js 的 `getStaticProps` 或 `getServerSideProps` 逻辑迁移到 Dioxus 的 `use_server_future` 或普通的 Rust 异步函数中。
- **静态资源**: 使用 `asset!()` 宏来引用生成后的 CSS 文件，确保路径正确。

## 📜 许可证

ISC
