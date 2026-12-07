use crate::components::icons::Icon;
use crate::components::status_badge::StatusBadge;
use leptos::prelude::*;

#[component]
pub fn SensorCard(
    icon: &'static str,
    title: &'static str,
    value_text: String,
    unit: &'static str,
    status_variant: &'static str,
    status_label: String,
    subtitle: String,
    #[prop(default = false)] is_stale: bool,
) -> impl IntoView {
    view! {
        <div class="glass-card interactive sensor-card">
            <div class="row-between">
                <div class="row">
                    <div class="sensor-icon-wrap">
                        <Icon name=icon size=18 />
                    </div>
                    <div>
                        <div class="text-sm" style="font-weight: 500;">{title}</div>
                        <div class="text-xs muted">{subtitle}</div>
                    </div>
                </div>
                <StatusBadge variant=status_variant label=status_label />
            </div>

            <div class="row-between" style="align-items: baseline; margin-top: 4px;">
                <div class="sensor-value" style=move || if is_stale { "opacity: 0.55;" } else { "" }>
                    {value_text}
                    <span class="sensor-unit">{unit}</span>
                </div>
                {move || is_stale.then(|| view! {
                    <StatusBadge variant="danger" label="Usang".to_string() />
                })}
            </div>
        </div>
    }
}
