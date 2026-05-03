use dioxus::prelude::*;
use crate::elements::button::Button;

#[component]
pub fn Intro() -> Element {
    rsx! {
        div { class: "max-w-md",
            h1 { class: "text-4xl font-bold tracking-tight text-white sm:text-5xl",
                "Insights for people who build."
            }
            p { class: "mt-6 text-base text-zinc-400",
                "A journal about the tools and techniques that help us build high-quality software."
            }
        }
    }
}

#[component]
pub fn IntroFooter(mut show_dialog: Signal<bool>) -> Element {
    rsx! {
        div { class: "flex flex-col gap-y-4",
            div { class: "flex gap-x-4",
                Button { 
                    onclick: move |_| show_dialog.set(true),
                    "Subscribe" 
                }
            }
            p { class: "text-sm text-zinc-500",
                "Join 10,000+ developers getting our weekly insights."
            }
        }
    }
}
