# Dioxus UI (基于 Tailwind CSS v4)

这是一个基于 **Dioxus 0.7.4** 和 **Tailwind CSS v4** 构建的高质量组件库。本项目提供了一系列现代化、响应式且易于访问的 UI 组件，设计灵感源自 Commit 和 Catalyst UI 模板。

## ✨ 特性

- 🦀 **Rust 驱动**: 基于 Dioxus 0.7.4，兼具高性能与类型安全。
- 🎨 **Tailwind CSS v4**: 深度集成 Tailwind CSS v4 的最新特性（如 `bg-linear-to-b` 等）。
- 🌓 **深色模式**: 内置 `ThemeToggle` 主题切换组件，所有组件均原生支持深色模式。
- 📱 **响应式设计**: 采用移动端优先策略，适配各种屏幕尺寸。
- 🧩 **模块化架构**: 易于使用、扩展及自定义。

## 📦 组件概览

### 基础元素 (Elements)
- `Button`: 通用按钮组件，支持链接模式、箭头图标及自定义样式。
- `Badge`: 彩色状态标签，内置 18 种预设颜色变体。
- `Logo`: 可自定义样式的 SVG Logo 组件。

### 导航与布局 (Navigation & Layout)
- `Layout`: 应用主框架，包含侧边栏/页眉和内容区域。
- `Intro`: 品牌展示及介绍性内容组件。
- `FormattedDate`: 统一日期渲染工具。

### 反馈 (Feedback)
- `Dialog`: 符合无障碍标准的模态对话框，包含标题、描述、主体及操作区。

### 表单 (Forms)
- `SignUpForm`: 预置的订阅/注册表单，支持校验逻辑。

### 特效 (Effects)
- `StarField`: 精美的 SVG 星空背景效果。
- `ThemeToggle`: 交互式深/浅色模式切换器。

## 🚀 快速开始

### 1. 安装

在你的 `Cargo.toml` 中添加 `dioxus-ui` 依赖：

```toml
[dependencies]
dioxus-ui = { path = "../path-to-dioxus-ui" }
dioxus = { version = "0.7.4", features = ["fullstack", "router"] }
```

### 2. Tailwind CSS v4 配置

确保你的项目已配置好 Tailwind CSS v4。在你的主 CSS 文件中：

```css
@import "tailwindcss";

/* 可在此添加自定义配置 */
```

### 3. 使用示例

通过导入 `prelude` 即可快速访问所有组件：

```rust
use dioxus::prelude::*;
use dioxus_ui::prelude::*;

fn App() -> Element {
    rsx! {
        Layout {
            div { class: "max-w-3xl mx-auto px-4",
                h1 { class: "text-3xl font-bold text-white", "欢迎使用 Dioxus UI" }
                Badge { color: BadgeColor::Blue, "新功能" }
                Button { 
                    href: "https://github.com",
                    arrow: true,
                    "在 GitHub 上查看"
                }
            }
        }
    }
}
```

## 🛠 项目结构

```text
src/
├── effects/       # 视觉特效 (StarField, ThemeToggle)
├── elements/      # 基础 UI 原子 (Button, Badge, Logo)
├── feedback/      # 反馈组件 (Dialog)
├── forms/         # 表单组件 (SignUpForm)
├── layouts/       # 布局工具 (FormattedDate)
├── navigation/    # 结构性组件 (Layout, Intro)
└── lib.rs         # 库入口及 Prelude 导出
```

## 📄 许可证

本项目采用 MIT 许可证。
