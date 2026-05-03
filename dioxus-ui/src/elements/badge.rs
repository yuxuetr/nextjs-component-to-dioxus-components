use dioxus::prelude::*;

#[derive(Clone, PartialEq, Default)]
pub enum BadgeColor {
    #[default] Zinc,
    Red, Orange, Amber, Yellow, Lime, Green, Emerald, Teal, Cyan, Sky, Blue, Indigo, Violet, Purple, Fuchsia, Pink, Rose,
}

impl BadgeColor {
    pub fn to_class(&self) -> &'static str {
        match self {
            Self::Red => "bg-red-500/15 text-red-700 dark:bg-red-500/10 dark:text-red-400",
            Self::Orange => "bg-orange-500/15 text-orange-700 dark:bg-orange-500/10 dark:text-orange-400",
            Self::Amber => "bg-amber-400/20 text-amber-700 dark:bg-amber-400/10 dark:text-amber-400",
            Self::Yellow => "bg-yellow-400/20 text-yellow-700 dark:bg-yellow-400/10 dark:text-yellow-300",
            Self::Lime => "bg-lime-400/20 text-lime-700 dark:bg-lime-400/10 dark:text-lime-300",
            Self::Green => "bg-green-500/15 text-green-700 dark:bg-green-500/10 dark:text-green-400",
            Self::Emerald => "bg-emerald-500/15 text-emerald-700 dark:bg-emerald-500/10 dark:text-emerald-400",
            Self::Teal => "bg-teal-500/15 text-teal-700 dark:bg-teal-500/10 dark:text-teal-300",
            Self::Cyan => "bg-cyan-400/20 text-cyan-700 dark:bg-cyan-400/10 dark:text-cyan-300",
            Self::Sky => "bg-sky-500/15 text-sky-700 dark:bg-sky-500/10 dark:text-sky-300",
            Self::Blue => "bg-blue-500/15 text-blue-700 dark:bg-blue-500/15 dark:text-blue-400",
            Self::Indigo => "bg-indigo-500/15 text-indigo-700 dark:bg-indigo-500/10 dark:text-indigo-400",
            Self::Violet => "bg-violet-500/15 text-violet-700 dark:bg-violet-500/15 dark:text-violet-400",
            Self::Purple => "bg-purple-500/15 text-purple-700 dark:bg-purple-500/15 dark:text-purple-400",
            Self::Fuchsia => "bg-fuchsia-400/15 text-fuchsia-700 dark:bg-fuchsia-400/10 dark:text-fuchsia-400",
            Self::Pink => "bg-pink-400/15 text-pink-700 dark:bg-pink-400/10 dark:text-pink-400",
            Self::Rose => "bg-rose-400/15 text-rose-700 dark:bg-rose-400/10 dark:text-rose-400",
            Self::Zinc => "bg-zinc-600/10 text-zinc-700 dark:bg-white/5 dark:text-zinc-400",
        }
    }
}

#[component]
pub fn Badge(
    children: Element,
    #[props(default)]
    color: BadgeColor,
    class: Option<String>,
) -> Element {
    let color_class = color.to_class();
    let base_class = "inline-flex items-center gap-x-1.5 rounded-md px-1.5 py-0.5 text-sm/5 font-medium sm:text-xs/5 forced-colors:outline";
    let full_class = format!("{} {} {}", base_class, color_class, class.unwrap_or_default());

    rsx! {
        span { class: "{full_class}", {children} }
    }
}
