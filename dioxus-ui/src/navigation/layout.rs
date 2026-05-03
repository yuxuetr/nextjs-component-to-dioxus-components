use dioxus::prelude::*;
use crate::elements::logo::Logo;
use crate::navigation::intro::{Intro, IntroFooter};
use crate::effects::star_field::StarField;
use crate::elements::button::Button;
use crate::feedback::dialog::*;
use crate::effects::theme_toggle::ThemeToggle;
use crate::forms::sign_up_form::SignUpForm;

#[component]
fn Timeline() -> Element {
    let svg_content = r##"
        <defs>
            <pattern id="timeline-pattern" width="6" height="8" patternUnits="userSpaceOnUse">
                <path d="M0 0H6M0 8H6" class="stroke-sky-900/10 xl:stroke-white/10 dark:stroke-white/10" fill="none" />
            </pattern>
        </defs>
        <rect width="100%" height="100%" fill="url(#timeline-pattern)" />
    "##;

    rsx! {
        div { class: "pointer-events-none absolute inset-y-0 left-0 z-50 w-1.5 overflow-hidden lg:left-[calc(max(2rem,50%-38rem)+40rem)] lg:ml-1 xl:right-1 xl:left-auto xl:ml-0",
            svg {
                class: "h-full w-1.5",
                "aria-hidden": "true",
                dangerous_inner_html: "{svg_content}"
            }
        }
    }
}

#[component]
fn Glow() -> Element {
    let svg_content = r##"
        <defs>
            <radialGradient id="glow-desktop" cx="100%">
                <stop offset="0%" stop-color="rgba(56, 189, 248, 0.3)" />
                <stop offset="53.95%" stop-color="rgba(0, 71, 255, 0.09)" />
                <stop offset="100%" stop-color="rgba(10, 14, 23, 0)" />
            </radialGradient>
            <radialGradient id="glow-mobile" cy="100%">
                <stop offset="0%" stop-color="rgba(56, 189, 248, 0.3)" />
                <stop offset="53.95%" stop-color="rgba(0, 71, 255, 0.09)" />
                <stop offset="100%" stop-color="rgba(10, 14, 23, 0)" />
            </radialGradient>
        </defs>
        <rect width="100%" height="100%" fill="url(#glow-desktop)" class="hidden lg:block" />
        <rect width="100%" height="100%" fill="url(#glow-mobile)" class="lg:hidden" />
    "##;

    rsx! {
        div { class: "absolute inset-0 -z-10 overflow-hidden bg-zinc-950 lg:right-[calc(max(2rem,50%-38rem)+40rem)] lg:min-w-lg",
            svg {
                class: "absolute -bottom-48 left-[-40%] h-320 w-[180%] lg:top-[-40%] lg:-right-40 lg:bottom-auto lg:left-auto lg:h-[180%] lg:w-7xl",
                "aria-hidden": "true",
                dangerous_inner_html: "{svg_content}"
            }
            div { class: "absolute inset-x-0 right-0 bottom-0 h-px bg-white mix-blend-overlay lg:top-0 lg:left-auto lg:h-auto lg:w-px" }
        }
    }
}

#[component]
pub fn Layout(children: Element) -> Element {
    let mut show_dialog = use_signal(|| false);

    rsx! {
        div { class: "relative flex min-h-screen bg-zinc-950",
            ThemeToggle {}
            
            header { class: "pointer-events-none absolute inset-x-0 top-0 z-50 flex h-14 items-center justify-between px-4 lg:hidden",
                div { class: "pointer-events-auto",
                    Logo { class: "h-7 w-auto" }
                }
                div { class: "flex items-center gap-4 pointer-events-auto",
                    Button { 
                        class: "py-1 px-3 text-xs",
                        onclick: move |_| show_dialog.set(true),
                        "Subscribe" 
                    }
                }
            }

            Dialog { 
                open: show_dialog(), 
                on_close: move |_| show_dialog.set(false),
                DialogTitle { "Subscribe to Commit" }
                DialogDescription { "Get the latest insights on software engineering delivered straight to your inbox." }
                DialogBody {
                    SignUpForm { on_success: move |_| show_dialog.set(false) }
                }
                DialogActions {
                    Button { 
                        class: "text-zinc-400 hover:text-white",
                        onclick: move |_| show_dialog.set(false),
                        "Cancel" 
                    }
                }
            }

            div { class: "relative flex-none overflow-hidden px-6 lg:pointer-events-none lg:fixed lg:inset-0 lg:z-40 lg:flex lg:px-0",
                Glow {}
                div { class: "relative flex w-full lg:pointer-events-auto lg:mr-[calc(max(2rem,50%-38rem)+40rem)] lg:min-w-lg lg:overflow-x-hidden lg:overflow-y-auto lg:pl-[max(4rem,calc(50%-38rem))]",
                    div { class: "mx-auto max-w-lg lg:mx-0 lg:flex lg:w-96 lg:max-w-none lg:flex-col lg:before:flex-1 lg:before:pt-6",
                        div { class: "pt-20 pb-16 sm:pt-32 sm:pb-20 lg:py-20",
                            div { class: "relative",
                                StarField { class: "top-14 -right-44" }
                                Logo {}
                                div { class: "mt-12",
                                    Intro {}
                                }
                            }
                        }
                        div { class: "flex flex-1 items-end justify-center pb-4 lg:justify-start lg:pb-6",
                            IntroFooter { show_dialog }
                        }
                    }
                }
            }

            div { class: "relative flex-auto lg:pl-[calc(max(2rem,50%-38rem)+40rem)]",
                Timeline {}
                main { class: "py-20 sm:py-32",
                    // 关键改动：重新使用 children
                    {children}
                }
            }
        }
    }
}
