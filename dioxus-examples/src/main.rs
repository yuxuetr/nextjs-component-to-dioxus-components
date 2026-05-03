use dioxus::prelude::*;
use dioxus_ui::prelude::*;

// 1. 定义路由映射
#[derive(Routable, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[rustfmt::skip]
enum Route {
    #[layout(MainLayout)]
        #[route("/")]
        Home {},
        #[route("/post/:id")]
        PostDetail { id: i32 },
    #[end_layout]
    #[route("/:..route")]
    PageNotFound { route: Vec<String> },
}

// 2. 本地 Layout 包装器
#[component]
fn MainLayout() -> Element {
  rsx! {
      Layout {
          Outlet::<Route> {}
      }
  }
}

fn main() {
  dioxus::launch(App);
}

#[component]
fn App() -> Element {
  rsx! {
      link { rel: "stylesheet", href: asset!("/assets/main.css") }
      Router::<Route> {}
  }
}

// 数据结构
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize, Debug)]
struct PostData {
  id: i32,
  date: String,
  title: String,
  description: String,
  content: String,
}

fn get_posts() -> Vec<PostData> {
  vec![
        PostData {
            id: 1,
            date: "2026-04-06".to_string(),
            title: "Migrating from Next.js to Dioxus FullStack".to_string(),
            description: "Explore the journey of rebuilding a high-performance Tailwind CSS template using Rust and Dioxus 0.7.".to_string(),
            content: "Full content of the migration guide goes here... Rust provides memory safety and fearless concurrency which is great for web servers.".to_string(),
        },
        PostData {
            id: 2,
            date: "2026-03-28".to_string(),
            title: "The power of Tailwind CSS v4 in Rust ecosystem".to_string(),
            description: "How the new CSS-first configuration model simplifies frontend development for Rust engineers.".to_string(),
            content: "Tailwind v4 is built on Lightning CSS, making it incredibly fast and easy to integrate with Rust tools like Dioxus.".to_string(),
        },
    ]
}

// 首页组件
#[component]
fn Home() -> Element {
  let posts = get_posts();

  rsx! {
      div { class: "max-w-2xl mx-auto px-4 lg:px-0",
          div { class: "divide-y divide-zinc-800",
              for post in posts {
                  {
                      let post_id = post.id;
                      let detail_route = Route::PostDetail { id: post_id };
                      rsx! {
                          article {
                              key: "{post_id}",
                              class: "relative grid grid-cols-1 items-baseline gap-y-10 py-12 sm:grid-cols-4",
                              div { class: "sm:col-span-1",
                                  FormattedDate { date: post.date, class: "text-sm text-zinc-500 font-mono" }
                              }
                              div { class: "sm:col-span-3 space-y-4",
                                  div { class: "flex items-center gap-3",
                                      h2 { class: "text-2xl font-semibold text-white tracking-tight",
                                          Link { to: detail_route.clone(), "{post.title}" }
                                      }
                                      Badge { color: BadgeColor::Sky, "New" }
                                  }
                                  p { class: "text-base text-zinc-400 leading-relaxed", "{post.description}" }
                                  Link {
                                      to: detail_route,
                                      class: "inline-flex items-center text-sky-400 hover:text-sky-300 font-medium",
                                      "Read more"
                                      span { class: "ml-1", " →" }
                                  }
                              }
                          }
                      }
                  }
              }
          }
      }
  }
}

// 详情页组件
#[component]
fn PostDetail(id: i32) -> Element {
  let posts = get_posts();
  let post = posts.into_iter().find(|p| p.id == id);
  let home_route = Route::Home {};

  if let Some(p) = post {
    rsx! {
        div { class: "max-w-2xl mx-auto px-4 lg:px-0",
            Link {
                to: home_route,
                class: "group mb-8 flex h-10 w-10 items-center justify-center rounded-full bg-white/5 shadow-md shadow-zinc-800/5 ring-1 ring-zinc-900/5 transition dark:border dark:border-zinc-700/50 dark:bg-zinc-800 dark:ring-0 dark:ring-white/10 dark:hover:border-zinc-700 dark:hover:ring-white/20",
                span { class: "sr-only", "Back to home" }
                svg {
                    view_box: "0 0 16 16", fill: "none", "aria-hidden": "true",
                    class: "h-4 w-4 stroke-zinc-500 transition group-hover:stroke-zinc-700 dark:stroke-zinc-400 dark:group-hover:stroke-zinc-300",
                    path {
                        d: "M7.25 11.25 3.75 8m0 0 3.5-3.25M3.75 8h8.5",
                        stroke_width: "1.5",
                        stroke_linecap: "round",
                        stroke_linejoin: "round"
                    }
                }
            }
            article {
                header { class: "flex flex-col",
                    FormattedDate { date: p.date, class: "text-sm text-zinc-500 font-mono" }
                    h1 { class: "mt-6 text-4xl font-bold tracking-tight text-white sm:text-5xl", "{p.title}" }
                }
                div { class: "mt-10 text-base text-zinc-400 leading-8 prose dark:prose-invert",
                    p { "{p.content}" }
                    p { class: "mt-6", "The Dioxus ecosystem provides a set of powerful primitives that allow you to build accessible, high-performance user interfaces." }
                }
            }
        }
    }
  } else {
    rsx! {
        div { class: "text-white p-20 text-center", "Post not found" }
    }
  }
}

#[component]
fn PageNotFound(route: Vec<String>) -> Element {
  let home_route = Route::Home {};
  rsx! {
      div { class: "max-w-2xl mx-auto px-4 text-white py-20 text-center",
          h1 { class: "text-4xl font-bold", "404 - Page Not Found" }
          p { class: "mt-4 text-zinc-400", "The route {route:?} could not be found." }
          Link { to: home_route, class: "mt-8 inline-block text-sky-400", "Go back home" }
      }
  }
}
