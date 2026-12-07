use crate::state::AppStore;
use leptos::prelude::*;

#[component]
pub fn ToastStack() -> impl IntoView {
    let store = use_context::<AppStore>().expect("AppStore");
    view! {
        <div class="toast-stack" role="status" aria-live="polite">
            <For
                each=move || store.toasts.get()
                key=|t| t.id.clone()
                children=move |toast| {
                    let id = toast.id.clone();
                    let cls = format!("toast-item toast-animate {}", toast.kind);
                    view! {
                        <div class=cls>
                            <div class="col" style="gap: 3px;">
                                <div style="font-weight: 700; font-size: 0.88rem;">{toast.title}</div>
                                <div class="text-xs muted">{toast.message}</div>
                            </div>
                            <button
                                class="btn btn-ghost btn-sm"
                                style="padding: 2px 6px;"
                                type="button"
                                on:click=move |_| store.dismiss_toast(&id)
                            >
                                "✕"
                            </button>
                        </div>
                    }
                }
            />
        </div>
    }
}
