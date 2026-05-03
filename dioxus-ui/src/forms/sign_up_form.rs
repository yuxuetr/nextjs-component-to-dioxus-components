use dioxus::prelude::*;
use crate::elements::button::Button;

#[server]
pub async fn subscribe_email(email: String) -> Result<(), ServerFnError> {
    println!("New subscription request: {}", email);
    Ok(())
}

#[component]
pub fn SignUpForm(on_success: EventHandler<()>) -> Element {
    let mut email = use_signal(|| String::new());
    let mut status = use_signal(|| "idle");

    let handle_submit = move |_| async move {
        status.set("loading");
        if subscribe_email(email()).await.is_ok() {
            status.set("success");
            on_success.call(());
        }
    };

    rsx! {
        form { 
            class: "relative isolate mt-8 flex items-center pr-1",
            onsubmit: handle_submit,
            
            label { r#for: "email-address", class: "sr-only", "Email address" }
            input {
                r#type: "email",
                required: true,
                placeholder: "Email address",
                class: "peer w-0 flex-auto bg-transparent px-4 py-2.5 text-base text-white placeholder:text-zinc-500 focus:outline-none sm:text-[0.8125rem]/6",
                value: "{email}",
                oninput: move |evt| email.set(evt.value())
            }
            
            Button { 
                r#type: "submit".to_string(), // 确保传入 Option<String> 匹配的类型
                arrow: true,
                if status() == "loading" { "Wait..." } else { "Get updates" }
            }

            div { class: "absolute inset-0 -z-10 rounded-lg transition peer-focus:ring-4 peer-focus:ring-sky-300/15" }
            div { class: "absolute inset-0 -z-10 rounded-lg bg-white/5 ring-1 ring-white/15 transition peer-focus:ring-sky-300" }
        }
    }
}
