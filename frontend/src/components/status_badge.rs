use leptos::prelude::*;

#[component]
pub fn StatusBadge(
    variant: &'static str, // success | warning | danger | info | sim | neutral
    label: String,
    #[prop(default = false)] pulse: bool,
) -> impl IntoView {
    let class = format!("badge badge-{}", variant);
    view! {
        <span class=class>
            {move || pulse.then(|| view! { <span class="pulse-dot pulse-soft"></span> })}
            {label.clone()}
        </span>
    }
}
