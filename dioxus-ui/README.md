# Dioxus UI (Tailwind CSS v4)

A high-quality Dioxus component library built with **Dioxus 0.7.4** and **Tailwind CSS v4**. This library provides a collection of modern, accessible, and responsive UI components inspired by the Commit and Catalyst UI templates.

## ✨ Features

- 🦀 **Rust Powered**: Built with Dioxus 0.7.4 for performance and type safety.
- 🎨 **Tailwind CSS v4**: Leveraging the latest features of Tailwind CSS v4 for styling.
- 🌓 **Dark Mode Support**: Built-in theme toggle and dark-ready components.
- 📱 **Responsive Design**: Mobile-first components that look great on any screen.
- 🧩 **Modular Architecture**: Easy to use, extend, and customize.

## 📦 Component Overview

### Elements
- `Button`: Versatile button component with link support and arrow icons.
- `Badge`: Colorful status indicators with 18+ predefined color variants.
- `Logo`: Customizable SVG logo component.

### Navigation & Layout
- `Layout`: The main application shell including a sidebar/header and content area.
- `Intro`: Branding and introductory content components.
- `FormattedDate`: Utility for consistent date rendering.

### Feedback
- `Dialog`: Accessible modal dialogs with title, description, and action areas.

### Forms
- `SignUpForm`: A pre-built subscription/sign-up form with validation support.

### Effects
- `StarField`: A beautiful SVG-based star field effect.
- `ThemeToggle`: Interactive dark/light mode switcher.

## 🚀 Getting Started

### 1. Installation

Add `dioxus-ui` to your `Cargo.toml`:

```toml
[dependencies]
dioxus-ui = { path = "../path-to-dioxus-ui" }
dioxus = { version = "0.7.4", features = ["fullstack", "router"] }
```

### 2. Tailwind CSS v4 Setup

Ensure your project is configured for Tailwind CSS v4. In your main CSS file:

```css
@import "tailwindcss";

/* Optional: Custom configurations */
```

### 3. Usage

Import the prelude to access all components:

```rust
use dioxus::prelude::*;
use dioxus_ui::prelude::*;

fn App() -> Element {
    rsx! {
        Layout {
            div { class: "max-w-3xl mx-auto px-4",
                h1 { class: "text-3xl font-bold text-white", "Welcome to my App" }
                Badge { color: BadgeColor::Blue, "New Feature" }
                Button { 
                    href: "https://github.com",
                    arrow: true,
                    "View on GitHub"
                }
            }
        }
    }
}
```

## 🛠 Project Structure

```text
src/
├── effects/       # Visual effects (StarField, ThemeToggle)
├── elements/      # Basic UI atoms (Button, Badge, Logo)
├── feedback/      # User feedback components (Dialog)
├── forms/         # Form components (SignUpForm)
├── layouts/       # Layout utilities (FormattedDate)
├── navigation/    # Structural components (Layout, Intro)
└── lib.rs         # Library entry point & prelude
```

## 📄 License

This project is licensed under the MIT License.
