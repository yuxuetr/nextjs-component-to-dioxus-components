use dioxus::prelude::*;

#[component]
pub fn Button(
    children: Element,
    href: Option<String>,
    #[props(default = false)]
    arrow: bool,
    class: Option<String>,
    onclick: Option<EventHandler<MouseEvent>>,
    r#type: Option<String>,
) -> Element {
    let base_class = "group relative isolate flex-none rounded-md py-1.5 text-[0.8125rem]/6 font-semibold text-white";
    let padding = if arrow { "pl-2.5 pr-[calc(9/16*1rem)]" } else { "px-2.5" };
    let full_class = format!("{} {} {}", base_class, padding, class.unwrap_or_default());

    let inner = rsx! {
        span { class: "absolute inset-0 rounded-md bg-linear-to-b from-white/80 to-white opacity-10 transition-opacity group-hover:opacity-15" }
        span { class: "absolute inset-0 rounded-md opacity-7.5 shadow-[inset_0_1px_1px_white] transition-opacity group-hover:opacity-10" }
        {children}
        if arrow {
             span { "aria-hidden": "true", " →" }
        }
    };

    if let Some(url) = href {
        rsx! {
            a { 
                href: "{url}", 
                class: "{full_class}", 
                onclick: move |evt| {
                    if let Some(handler) = onclick {
                        handler.call(evt);
                    }
                },
                {inner} 
            }
        }
    } else {
        let btn_type = r#type.unwrap_or_else(|| "button".to_string());
        rsx! {
            button { 
                r#type: "{btn_type}",
                class: "{full_class}", 
                onclick: move |evt| {
                    if let Some(handler) = onclick {
                        handler.call(evt);
                    }
                },
                {inner} 
            }
        }
    }
}
