use leptos::prelude::*;

#[component]
pub fn GlassCard(
    #[prop(optional, into)] class: String,
    #[prop(default = false)] interactive: bool,
    children: Children,
) -> impl IntoView {
    let full_class = if interactive {
        format!("glass-card interactive {}", class)
    } else {
        format!("glass-card {}", class)
    };
    view! {
        <div class=full_class>
            {children()}
        </div>
    }
}
