use dioxus::prelude::*;

#[component]
pub fn StarField(class: Option<String>) -> Element {
    let id = "star-field-blur";
    let full_class = format!("pointer-events-none absolute w-[55rem] origin-top-right rotate-30 overflow-visible opacity-70 {}", class.unwrap_or_default());

    // 静态星星坐标数据
    let stars_svg = r##"
        <filter id="star-field-blur">
            <feGaussianBlur in="SourceGraphic" stdDeviation=".5" />
        </filter>
        <g fill="white">
            <circle cx="4" cy="4" r="1" opacity="0.2" filter="url(#star-field-blur)" />
            <circle cx="36" cy="22" r="1" />
            <circle cx="50" cy="146" r="1" opacity="0.2" filter="url(#star-field-blur)" />
            <circle cx="101" cy="116" r="1" />
            <circle cx="149" cy="134" r="1" />
            <circle cx="235" cy="90" r="1" />
            <circle cx="306" cy="6" r="1" />
            <circle cx="637" cy="150" r="1" />
            <circle cx="683" cy="128" r="1" />
            <circle cx="852" cy="89" r="1" />
            <!-- 星座路径 -->
            <path d="M 247 103 L 261 86 L 307 104 L 357 36" stroke="white" stroke-opacity="0.2" fill="none" />
            <path d="M 586 120 L 516 100 L 491 62 L 440 107 L 477 180 L 516 100" stroke="white" stroke-opacity="0.2" fill="none" />
        </g>
    "##;

    rsx! {
        svg {
            view_box: "0 0 881 211",
            class: "{full_class}",
            "aria-hidden": "true",
            dangerous_inner_html: "{stars_svg}"
        }
    }
}
