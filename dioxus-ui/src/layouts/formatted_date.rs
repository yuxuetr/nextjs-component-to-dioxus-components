use dioxus::prelude::*;

#[component]
pub fn FormattedDate(date: String, class: Option<String>) -> Element {
    // 简单的日期格式化逻辑：2026-04-06 -> Apr 6, 2026
    let months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let parts: Vec<&str> = date.split('-').collect();
    
    let formatted = if parts.len() == 3 {
        let year = parts[0];
        let month_idx = parts[1].parse::<usize>().unwrap_or(1).saturating_sub(1);
        let day = parts[2].trim_start_matches('0');
        format!("{} {}, {}", months[month_idx % 12], day, year)
    } else {
        date.clone()
    };

    let class_str = class.unwrap_or_default();

    rsx! {
        time { 
            datetime: "{date}", 
            class: "{class_str}",
            "{formatted}" 
        }
    }
}
