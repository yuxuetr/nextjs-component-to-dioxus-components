use dioxus::prelude::*;

#[component]
pub fn Dialog(
    open: bool,
    on_close: EventHandler<()>,
    children: Element,
) -> Element {
    if !open {
        return rsx! {};
    }

    rsx! {
        div { class: "relative z-50",
            div {
                class: "fixed inset-0 bg-zinc-950/25 dark:bg-zinc-950/50 transition-opacity duration-100",
                onclick: move |_| on_close.call(())
            }
            div { class: "fixed inset-0 w-screen overflow-y-auto pt-6 sm:pt-0",
                div { class: "grid min-h-full grid-rows-[1fr_auto] justify-items-center sm:grid-rows-[1fr_auto_3fr] sm:p-4",
                    div {
                        class: "relative row-start-2 w-full max-w-lg min-w-0 rounded-t-3xl bg-white p-8 shadow-lg ring-1 ring-zinc-950/10 sm:mb-auto sm:rounded-2xl dark:bg-zinc-900 dark:ring-white/10 transition-all duration-100",
                        button {
                            class: "absolute top-4 right-4 text-zinc-400 hover:text-white transition-colors",
                            onclick: move |_| on_close.call(()),
                            "aria-label": "Close",
                            svg { class: "size-5", fill: "none", view_box: "0 0 24 24", stroke: "currentColor",
                                path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M6 18L18 6M6 6l12 12" }
                            }
                        }
                        {children}
                    }
                }
            }
        }
    }
}

#[component]
pub fn DialogTitle(children: Element) -> Element {
    rsx! {
        h2 { class: "text-lg/6 font-semibold text-zinc-950 dark:text-white sm:text-base/6",
            {children}
        }
    }
}

#[component]
pub fn DialogDescription(children: Element) -> Element {
    rsx! {
        p { class: "mt-2 text-pretty text-base/6 text-zinc-500 dark:text-zinc-400 sm:text-sm/6",
            {children}
        }
    }
}

#[component]
pub fn DialogBody(children: Element) -> Element {
    rsx! {
        div { class: "mt-6",
            {children}
        }
    }
}

#[component]
pub fn DialogActions(children: Element) -> Element {
    rsx! {
        div { class: "mt-8 flex flex-col-reverse items-center justify-end gap-3 *:w-full sm:flex-row sm:*:w-auto",
            {children}
        }
    }
}
