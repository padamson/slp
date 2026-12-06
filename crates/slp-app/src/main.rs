use leptos::mount::mount_to_body;
use leptos::prelude::*;

mod panic_hook;

fn main() {
    panic_hook::install();
    mount_to_body(|| view! { <slp_ui::Planner /> });
}
