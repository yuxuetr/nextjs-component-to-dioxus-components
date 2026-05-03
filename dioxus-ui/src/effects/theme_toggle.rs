use dioxus::prelude::*;

#[component]
pub fn ThemeToggle() -> Element {
    let mut theme = use_signal(|| "dark".to_string());

    // 仅在 WASM (客户端) 初始化主题
    #[cfg(target_arch = "wasm32")]
    use_effect(move || {
        spawn(async move {
            // 显式使用 document::eval 确保在 0.7 中正确解析
            let mut eval_handle = document::eval(r#"
                const theme = localStorage.getItem('theme') || (window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light');
                document.documentElement.classList.toggle('dark', theme === 'dark');
                dioxus.send(theme);
            "#);
            
            if let Ok(t) = eval_handle.recv::<String>().await {
                theme.set(t);
            }
        });
    });

    let toggle_theme = move |_| {
        let new_theme = if theme() == "dark" { "light" } else { "dark" };
        theme.set(new_theme.to_string());
        
        #[cfg(target_arch = "wasm32")]
        {
            let _ = document::eval(&format!(r#"
                localStorage.setItem('theme', '{new_theme}');
                document.documentElement.classList.toggle('dark', '{new_theme}' === 'dark');
            "#));
        }
    };

    let other_theme = if theme() == "dark" { "light" } else { "dark" };

    rsx! {
        button {
            r#type: "button",
            class: "group absolute top-4 right-4 z-50 -m-2.5 p-2.5",
            onclick: toggle_theme,
            span { class: "sr-only", "Switch to {other_theme} theme" }
            svg {
                view_box: "0 0 24 24",
                "aria-hidden": "true",
                class: "h-6 w-6 fill-white opacity-50 transition-opacity group-hover:opacity-100 lg:fill-zinc-900 lg:dark:fill-white",
                path {
                    fill_rule: "evenodd",
                    clip_rule: "evenodd",
                    d: "M12 20a8 8 0 1 0 0-16 8 8 0 0 0 0 16Zm-5-8a5 5 0 0 0 5 5V7a5 5 0 0 0-5 5Z"
                }
            }
        }
    }
}
