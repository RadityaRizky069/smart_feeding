use crate::components::icons::Icon;
use crate::state::AppStore;
use leptos::prelude::*;
use leptos::task::spawn_local;

#[component]
pub fn Modal(
    open: Signal<bool>,
    title: String,
    on_close: Callback<()>,
    children: ChildrenFn,
) -> impl IntoView {
    view! {
        {move || open.get().then(|| {
            let t = title.clone();
            let children_view = children();
            view! {
                <div class="modal-overlay" on:click=move |_| on_close.run(())>
                    <div class="modal-panel modal-animate" on:click=move |ev| ev.stop_propagation()>
                        <div class="row-between">
                            <h3 style="font-size: 1.15rem; font-weight: 700;">{t}</h3>
                            <button
                                class="btn btn-ghost btn-sm"
                                type="button"
                                on:click=move |_| on_close.run(())
                                aria-label="Tutup"
                            >
                                "✕"
                            </button>
                        </div>
                        <div>{children_view}</div>
                    </div>
                </div>
            }
        })}
    }
}

/// Modal Autentikasi untuk mengaktifkan kontrol perangkat & mutasi konfigurasi.
#[component]
pub fn AuthModal() -> impl IntoView {
    let store = use_context::<AppStore>().expect("AppStore");
    let username = RwSignal::new("admin".to_string());
    let password = RwSignal::new(String::new());
    let submitting = RwSignal::new(false);
    let err_msg = RwSignal::new(Option::<String>::None);

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if submitting.get_untracked() {
            return;
        }
        submitting.set(true);
        err_msg.set(None);
        let u = username.get_untracked();
        let p = password.get_untracked();
        spawn_local(async move {
            match crate::api::login(u, p).await {
                Ok(res) => {
                    store.set_session(res.token, res.user.clone());
                    store.push_toast(
                        "success",
                        "Login Berhasil",
                        format!("Selamat datang kembali, {}!", res.user.display_name),
                    );
                    password.set(String::new());
                }
                Err(e) => err_msg.set(Some(e)),
            }
            submitting.set(false);
        });
    };

    let on_demo = move |_| {
        if submitting.get_untracked() {
            return;
        }
        submitting.set(true);
        err_msg.set(None);
        spawn_local(async move {
            match crate::api::demo_login().await {
                Ok(res) => {
                    store.set_session(res.token, res.user.clone());
                    store.push_toast(
                        "success",
                        "Sesi Demo Aktif",
                        "Autentikasi kontrol berhasil. Anda kini dapat menjalankan seluruh fitur.",
                    );
                }
                Err(e) => err_msg.set(Some(e)),
            }
            submitting.set(false);
        });
    };

    view! {
        <Modal
            open=Signal::derive(move || store.show_auth_modal.get())
            title="Autentikasi Kontrol AquaSense".to_string()
            on_close=Callback::new(move |_| store.show_auth_modal.set(false))
        >
            <div class="col" style="gap: 14px;">
                <p class="text-sm muted">
                    "Endpoint kontrol aktuator (feeder, pompa air, jadwal, dan pengaturan) dilindungi autentikasi token di backend Rust."
                </p>

                {move || err_msg.get().map(|m| view! {
                    <div class="stale-banner" style="padding: 10px 14px;">
                        <span>{m}</span>
                    </div>
                })}

                <form class="col" style="gap: 12px;" on:submit=on_submit>
                    <div class="field">
                        <label>"Username"</label>
                        <input
                            class="input"
                            type="text"
                            prop:value=move || username.get()
                            on:input=move |ev| username.set(event_target_value(&ev))
                            required
                        />
                    </div>
                    <div class="field">
                        <label>"Password"</label>
                        <input
                            class="input"
                            type="password"
                            placeholder="Masukkan password dari .env"
                            prop:value=move || password.get()
                            on:input=move |ev| password.set(event_target_value(&ev))
                            required
                        />
                    </div>
                    <div class="row-wrap" style="justify-content: flex-end; margin-top: 6px;">
                        {move || store.demo_auth_enabled.get().then(|| view! {
                            <button
                                type="button"
                                class="btn"
                                disabled=move || submitting.get()
                                on:click=on_demo
                            >
                                <Icon name="lock" size=15 />
                                "Masuk Cepat Mode Demo"
                            </button>
                        })}
                        <button
                            type="submit"
                            class="btn btn-primary"
                            disabled=move || submitting.get()
                        >
                            {move || if submitting.get() { "Memverifikasi..." } else { "Masuk" }}
                        </button>
                    </div>
                </form>
            </div>
        </Modal>
    }
}
