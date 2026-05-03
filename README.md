# 🚀 从 Next.js 到 Dioxus FullStack：深度迁移与避坑指南

这份文档总结了将现代 Next.js (React) + TailwindCSS 项目迁移到 Dioxus (Rust) FullStack 0.7 + TailwindCSS v4 的核心转变、技术对标以及在实际迁移过程中最容易遇到的报错陷阱。

---

## 一、 核心概念对照 (Concept Mapping)

| 特性 | Next.js (TypeScript) | Dioxus (Rust) | 说明 |
| :--- | :--- | :--- | :--- |
| **组件定义** | `function App() { ... }` | `#[component] fn App() -> Element` | Dioxus 使用宏处理生命周期 |
| **UI 描述** | JSX / TSX | `rsx!` 宏 | 语法相似，Rust 属性通常使用蛇形命名 |
| **状态管理** | `useState(initial)` | `use_signal(|| initial)` | Dioxus 使用 Signal 进行细粒度更新 |
| **副作用** | `useEffect(() => {}, [])` | `use_effect(move || { ... })` | 必须注意 `move` 处理所有权 |
| **路由系统** | 文件系统路由 (App Router) | `#[derive(Routable)]` 枚举 | 提供编译时类型安全的跳转检查 |
| **后端逻辑** | `'use server'` (Actions) | `#[server]` (Functions) | 原生支持 Bincode，零 API 配置 |
| **样式系统** | Tailwind v3/v4 | **Tailwind v4 (Rust-based)** | 双方底层均为 Rust 引擎，配合极佳 |

---

## 二、 关键架构转变：解耦 UI 库 (Crate 模式)

在 Next.js 中，组件通常散落在 `components/` 文件夹。在 Dioxus 中，为了实现“宏大”的库目标，建议采用 **插槽 (Slot) 模式** 解耦：

### 1. UI 库 (Library Crate)
UI 库中的 `Layout` 不应知道具体的 `Route` 类型。
```rust
// dioxus-commit-ui/src/navigation/layout.rs
#[component]
pub fn Layout(children: Element) -> Element {
    rsx! {
        div { class: "sidebar", /* ... */ }
        main { {children} } // 作为插槽接收内容
    }
}
```

### 2. 业务层 (Binary Crate)
在业务层定义路由，并包裹 UI 库的 Layout。
```rust
// src/main.rs
#[component]
fn MainLayout() -> Element {
    rsx! {
        Layout { // 来自 UI 库
            Outlet::<Route> {} // 业务层填充路由插槽
        }
    }
}
```

---

## 三、 避坑指南：迁移中最常见的报错

### 1. RSX 解析歧义 (The "Unclosed Delimiter" Error)
**报错**：`unclosed delimiter` 或 `block is empty`。
**原因**：在 `rsx!` 属性中直接实例化带大括号的结构体（如 `Link { to: Route::Home {} }`）。
**方案**：**在宏外部预定义变量。**
```rust
let home = Route::Home {};
rsx! { Link { to: home, "Home" } }
```

### 2. 所有权转移 (The "Moved Value" Error)
**报错**：`error[E0382]: use of moved value`。
**原因**：在 `rsx!` 块中调用了 `unwrap_or_default()` 或 `into()` 等消耗所有权的方法。
**方案**：先解包数据，再传入宏。
```rust
let class_str = class.unwrap_or_default();
rsx! { div { class: "{class_str}" } }
```

### 3. SVG 标签解析与“逃生口”
**报错**：`linearGradient` 属性报错或冒号解析失败。
**原因**：Dioxus 对非标 SVG 标签解析严格。
**方案**：使用 **`dangerous_inner_html`**。
```rust
let svg_inner = r#"<linearGradient id="g1">...</linearGradient>"#;
rsx! { svg { dangerous_inner_html: "{svg_inner}" } }
```

### 4. 平台隔离 (Server vs Client)
**报错**：编译服务器端二进制时报 `cannot find function eval`。
**原因**：`eval` (JS 互操作) 仅在浏览器有效。
**方案**：使用编译属性宏隔离。
```rust
#[cfg(target_arch = "wasm32")]
let _ = document::eval("console.log('Browser only')");
```

---

## 四、 资产管理与 Tailwind v4 联动

### 1. 强制扫描指令
在 `globals.css` 中必须显式添加 `@source`，否则 Tailwind v4 CLI 无法识别 Rust 代码中的类名：
```css
@import "tailwindcss";
@source "../src/**/*.rs"; /* 关键：指向你的 Rust 源码 */
```

### 2. 编译时资源检查
Dioxus 的 `asset!` 宏在**编译期**检查文件是否存在。
**注意**：必须先启动 Tailwind CLI 生成 CSS 文件，`dx serve` 才能编译通过。

---

## 五、 实战案例重要代码深度解析

以下是我们在迁移 `commit-ts` 项目时使用的核心代码片段及其设计初衷。

### 1. 真正的“零配置”前后端通信 (Server Functions)
**对比**：Next.js 需要 `fetch` 或 `axios`。Dioxus 像调用本地函数一样调用后端。
```rust
// 定义在 forms/sign_up_form.rs
#[server]
pub async fn subscribe_email(email: String) -> Result<(), ServerFnError> {
    // 逻辑仅在服务器端执行（如数据库写入）
    println!("Backend received: {}", email);
    Ok(())
}

// 客户端调用逻辑
let handle_submit = move |_| async move {
    // 自动处理序列化、HTTP 请求和反序列化
    let _ = subscribe_email(email()).await; 
};
```

### 2. 复杂 SVG 的高性能还原
**设计初衷**：Commit 模板包含大量精细的 CSS 梯度和遮罩。为了避开 Rust 宏对 SVG 的解析开销和报错，我们使用了“混合渲染”模式。
```rust
// 定义在 elements/logo.rs
let svg_content = r##"
    <defs>
        <linearGradient id="logo-g" x1="15.88" y1="0" x2="15.88" y2="32" gradientUnits="userSpaceOnUse">
            <stop stop-color="#AAE4FF" />
            <stop offset="1" stop-color="#38BDF8" />
        </linearGradient>
    </defs>
    <path fill="url(#logo-g)" d="..." />
"##;

rsx! {
    svg { dangerous_inner_html: "{svg_content}" }
}
```

### 3. 多颜色原子组件 (Enum Props)
**设计初衷**：利用 Rust 的 `enum` 替代 TypeScript 的字符串字面量联合类型，实现更强的类型安全。
```rust
// 定义在 elements/badge.rs
#[derive(Clone, PartialEq, Default)]
pub enum BadgeColor {
    #[default] Zinc,
    Sky, // 对应 Tailwind 的 sky 颜色
}

// 内部逻辑根据 Enum 映射类名
let color_class = match color {
    BadgeColor::Sky => "bg-sky-500/15 text-sky-300",
    _ => "bg-zinc-500/10 text-zinc-400",
};
```

### 4. 解决 Fixed 布局遮挡问题
**设计初衷**：Next.js 模板常使用 `lg:fixed` 侧边栏。在 Dioxus 中，必须在主内容区精准同步该计算公式。
```rust
// 定义在 navigation/layout.rs
div { 
    // 公式必须与侧边栏的 position 完全匹配，确保内容被“推开”
    class: "relative flex-auto lg:pl-[calc(max(2rem,50%-38rem)+40rem)]",
    Outlet {} 
}
```

---

## 六、 推荐开发工作流

建议开启两个终端窗口：

**窗口 A (Tailwind 实时编译)**:
```bash
npx @tailwindcss/cli -i ./styles/globals.css -o ./assets/main.css --watch
```

**窗口 B (Dioxus 全栈服务)**:
```bash
dx serve
```

---

## 七、 结论
从 Next.js 迁移到 Dioxus，不仅仅是语言的切换，更是从 **“松散的脚本组合”** 向 **“严谨的工程化架构”** 的演进。利用 Rust 的类型系统，您可以构建出性能更强、几乎零运行时崩溃的现代 Web 应用。

**本指南基于 `commit-ts` 与 `Catalyst` 模板的实战迁移经验整理。**
