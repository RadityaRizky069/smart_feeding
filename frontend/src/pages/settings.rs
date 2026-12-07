use crate::components::glass_card::GlassCard;
use crate::components::icons::Icon;
use crate::state::{apply_appearance, AppStore};
use aquasense_shared::UpdateSettingsRequest;
use leptos::prelude::*;
use leptos::task::spawn_local;

#[component]
pub fn SettingsPage() -> impl IntoView {
    let store = use_context::<AppStore>().expect("AppStore");

    let aquarium_name = RwSignal::new("AquaSense Reef Studio".to_string());
    let aquarium_description = RwSignal::new(String::new());
    let fish_count = RwSignal::new(12_i32);
    let timezone = RwSignal::new("Asia/Jakarta".to_string());
    let date_format = RwSignal::new("DD/MM/YYYY HH:mm".to_string());

    let temp_min = RwSignal::new(25.0_f64);
    let temp_max = RwSignal::new(29.0_f64);
    let ph_min = RwSignal::new(6.5_f64);
    let ph_max = RwSignal::new(7.8_f64);
    let water_level_min = RwSignal::new(70.0_f64);
    let water_level_max = RwSignal::new(95.0_f64);

    let default_feeding_portion = RwSignal::new("sedang".to_string());
    let default_feeding_grams = RwSignal::new(3.5_f64);
    let max_feedings_per_day = RwSignal::new(6_i32);
    let feeding_cooldown_secs = RwSignal::new(30_i32);

    let water_target_level = RwSignal::new(88.0_f64);
    let water_change_percent = RwSignal::new(25.0_f64);
    let water_safety_min = RwSignal::new(45.0_f64);
    let water_safety_max = RwSignal::new(95.0_f64);
    let water_max_duration_secs = RwSignal::new(180_i32);

    let auto_feeding_enabled = RwSignal::new(true);
    let auto_water_change_enabled = RwSignal::new(true);
    let theme = RwSignal::new("dark".to_string());
    let reduce_motion = RwSignal::new(false);
    let saving = RwSignal::new(false);

    Effect::new(move |_| {
        spawn_local(async move {
            if let Ok(s) = crate::api::fetch_settings().await {
                aquarium_name.set(s.aquarium_name.clone());
                aquarium_description.set(s.aquarium_description.clone());
                fish_count.set(s.fish_count);
                timezone.set(s.timezone.clone());
                date_format.set(s.date_format.clone());
                temp_min.set(s.temp_min);
                temp_max.set(s.temp_max);
                ph_min.set(s.ph_min);
                ph_max.set(s.ph_max);
                water_level_min.set(s.water_level_min);
                water_level_max.set(s.water_level_max);
                default_feeding_portion.set(s.default_feeding_portion.clone());
                default_feeding_grams.set(s.default_feeding_grams);
                max_feedings_per_day.set(s.max_feedings_per_day);
                feeding_cooldown_secs.set(s.feeding_cooldown_secs);
                water_target_level.set(s.water_target_level);
                water_change_percent.set(s.water_change_percent);
                water_safety_min.set(s.water_safety_min);
                water_safety_max.set(s.water_safety_max);
                water_max_duration_secs.set(s.water_max_duration_secs);
                auto_feeding_enabled.set(s.auto_feeding_enabled);
                auto_water_change_enabled.set(s.auto_water_change_enabled);
                theme.set(s.theme.clone());
                reduce_motion.set(s.reduce_motion);
                store.settings.set(Some(s));
            }
        });
    });

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let Some(token) = store.require_auth_or_prompt() else {
            return;
        };
        if saving.get_untracked() {
            return;
        }
        saving.set(true);
        let req = UpdateSettingsRequest {
            aquarium_name: aquarium_name.get_untracked(),
            aquarium_description: aquarium_description.get_untracked(),
            fish_count: fish_count.get_untracked(),
            timezone: timezone.get_untracked(),
            date_format: date_format.get_untracked(),
            temp_min: temp_min.get_untracked(),
            temp_max: temp_max.get_untracked(),
            ph_min: ph_min.get_untracked(),
            ph_max: ph_max.get_untracked(),
            water_level_min: water_level_min.get_untracked(),
            water_level_max: water_level_max.get_untracked(),
            default_feeding_portion: default_feeding_portion.get_untracked(),
            default_feeding_grams: default_feeding_grams.get_untracked(),
            max_feedings_per_day: max_feedings_per_day.get_untracked(),
            feeding_cooldown_secs: feeding_cooldown_secs.get_untracked(),
            water_target_level: water_target_level.get_untracked(),
            water_change_percent: water_change_percent.get_untracked(),
            water_safety_min: water_safety_min.get_untracked(),
            water_safety_max: water_safety_max.get_untracked(),
            water_max_duration_secs: water_max_duration_secs.get_untracked(),
            auto_feeding_enabled: auto_feeding_enabled.get_untracked(),
            auto_water_change_enabled: auto_water_change_enabled.get_untracked(),
            theme: theme.get_untracked(),
            reduce_motion: reduce_motion.get_untracked(),
        };

        spawn_local(async move {
            match crate::api::update_settings(&token, &req).await {
                Ok(updated) => {
                    apply_appearance(&updated.theme, updated.reduce_motion);
                    store.settings.set(Some(updated));
                    store.push_toast(
                        "success",
                        "Pengaturan Tersimpan",
                        "Seluruh perubahan konfigurasi telah disimpan permanen ke database SQLite.",
                    );
                }
                Err(e) => store.push_toast("danger", "Validasi Pengaturan Gagal", e),
            }
            saving.set(false);
        });
    };

    view! {
        <form class="col page-transition" style="gap: 22px;" on:submit=on_submit>
            <div class="page-header">
                <div>
                    <h1 class="page-title">"Settings"</h1>
                    <p class="page-subtitle">
                        "Konfigurasi identitas aquarium, ambang batas sensor, parameter keamanan otomatisasi, dan tampilan antarmuka."
                    </p>
                </div>
                <button class="btn btn-primary" type="submit" disabled=move || saving.get()>
                    {move || if saving.get() { "Menyimpan..." } else { "Simpan Semua Pengaturan" }}
                </button>
            </div>

            // General Settings
            <GlassCard>
                <div class="col" style="gap: 14px;">
                    <h3 class="section-title">"General Settings"</h3>
                    <div class="form-grid">
                        <div class="field">
                            <label>"Nama Aquarium"</label>
                            <input class="input" type="text" prop:value=move || aquarium_name.get() on:input=move |ev| aquarium_name.set(event_target_value(&ev)) required />
                        </div>
                        <div class="field">
                            <label>"Jumlah Ikan (ekor)"</label>
                            <input class="input" type="number" min="0" max="500" prop:value=move || fish_count.get().to_string() on:input=move |ev| { if let Ok(v) = event_target_value(&ev).parse::<i32>() { fish_count.set(v); } } />
                        </div>
                        <div class="field" style="grid-column: 1 / -1;">
                            <label>"Deskripsi Aquarium"</label>
                            <input class="input" type="text" prop:value=move || aquarium_description.get() on:input=move |ev| aquarium_description.set(event_target_value(&ev)) />
                        </div>
                        <div class="field">
                            <label>"Timezone"</label>
                            <select class="select" prop:value=move || timezone.get() on:change=move |ev| timezone.set(event_target_value(&ev))>
                                <option value="Asia/Jakarta">"Asia/Jakarta (WIB, UTC+7)"</option>
                                <option value="Asia/Makassar">"Asia/Makassar (WITA, UTC+8)"</option>
                                <option value="Asia/Jayapura">"Asia/Jayapura (WIT, UTC+9)"</option>
                                <option value="UTC">"UTC"</option>
                            </select>
                        </div>
                        <div class="field">
                            <label>"Format Tanggal"</label>
                            <select class="select" prop:value=move || date_format.get() on:change=move |ev| date_format.set(event_target_value(&ev))>
                                <option value="DD/MM/YYYY HH:mm">"DD/MM/YYYY HH:mm"</option>
                                <option value="YYYY-MM-DD HH:mm">"YYYY-MM-DD HH:mm"</option>
                            </select>
                        </div>
                    </div>
                </div>
            </GlassCard>

            // Sensor Thresholds
            <GlassCard>
                <div class="col" style="gap: 14px;">
                    <h3 class="section-title">"Sensor Threshold"</h3>
                    <div class="safety-banner">
                        <Icon name="shield" size=18 />
                        <span>"Rentang default hanyalah konfigurasi awal, bukan rekomendasi universal untuk semua spesies ikan. Sesuaikan batas suhu, pH, dan level air dengan kebutuhan spesifik biota akuarium Anda."</span>
                    </div>
                    <div class="grid-3">
                        <div class="field">
                            <label>"Suhu Minimum (°C)"</label>
                            <input class="input" type="number" step="0.5" prop:value=move || format!("{:.1}", temp_min.get()) on:input=move |ev| { if let Ok(v) = event_target_value(&ev).parse::<f64>() { temp_min.set(v); } } />
                        </div>
                        <div class="field">
                            <label>"Suhu Maksimum (°C)"</label>
                            <input class="input" type="number" step="0.5" prop:value=move || format!("{:.1}", temp_max.get()) on:input=move |ev| { if let Ok(v) = event_target_value(&ev).parse::<f64>() { temp_max.set(v); } } />
                        </div>
                        <div class="field">
                            <label>"pH Minimum"</label>
                            <input class="input" type="number" step="0.1" prop:value=move || format!("{:.1}", ph_min.get()) on:input=move |ev| { if let Ok(v) = event_target_value(&ev).parse::<f64>() { ph_min.set(v); } } />
                        </div>
                        <div class="field">
                            <label>"pH Maksimum"</label>
                            <input class="input" type="number" step="0.1" prop:value=move || format!("{:.1}", ph_max.get()) on:input=move |ev| { if let Ok(v) = event_target_value(&ev).parse::<f64>() { ph_max.set(v); } } />
                        </div>
                        <div class="field">
                            <label>"Level Air Minimum (%)"</label>
                            <input class="input" type="number" step="1" prop:value=move || format!("{:.0}", water_level_min.get()) on:input=move |ev| { if let Ok(v) = event_target_value(&ev).parse::<f64>() { water_level_min.set(v); } } />
                        </div>
                        <div class="field">
                            <label>"Level Air Maksimum (%)"</label>
                            <input class="input" type="number" step="1" prop:value=move || format!("{:.0}", water_level_max.get()) on:input=move |ev| { if let Ok(v) = event_target_value(&ev).parse::<f64>() { water_level_max.set(v); } } />
                        </div>
                    </div>
                </div>
            </GlassCard>

            // Feeding & Water Change Settings
            <div class="grid-2">
                <GlassCard>
                    <div class="col" style="gap: 14px;">
                        <h3 class="section-title">"Feeding Settings"</h3>
                        <div class="form-grid">
                            <div class="field">
                                <label>"Porsi Default"</label>
                                <select class="select" prop:value=move || default_feeding_portion.get() on:change=move |ev| default_feeding_portion.set(event_target_value(&ev))>
                                    <option value="kecil">"Kecil"</option>
                                    <option value="sedang">"Sedang"</option>
                                    <option value="besar">"Besar"</option>
                                </select>
                            </div>
                            <div class="field">
                                <label>"Berat Default (g)"</label>
                                <input class="input" type="number" step="0.5" prop:value=move || format!("{:.1}", default_feeding_grams.get()) on:input=move |ev| { if let Ok(v) = event_target_value(&ev).parse::<f64>() { default_feeding_grams.set(v); } } />
                            </div>
                            <div class="field">
                                <label>"Maks Pakan / Hari"</label>
                                <input class="input" type="number" min="1" max="24" prop:value=move || max_feedings_per_day.get().to_string() on:input=move |ev| { if let Ok(v) = event_target_value(&ev).parse::<i32>() { max_feedings_per_day.set(v); } } />
                            </div>
                            <div class="field">
                                <label>"Cooldown Feeder (detik)"</label>
                                <input class="input" type="number" min="5" max="3600" prop:value=move || feeding_cooldown_secs.get().to_string() on:input=move |ev| { if let Ok(v) = event_target_value(&ev).parse::<i32>() { feeding_cooldown_secs.set(v); } } />
                            </div>
                        </div>
                    </div>
                </GlassCard>

                <GlassCard>
                    <div class="col" style="gap: 14px;">
                        <h3 class="section-title">"Water Change Safety Settings"</h3>
                        <div class="form-grid">
                            <div class="field">
                                <label>"Target Level Air (%)"</label>
                                <input class="input" type="number" prop:value=move || format!("{:.0}", water_target_level.get()) on:input=move |ev| { if let Ok(v) = event_target_value(&ev).parse::<f64>() { water_target_level.set(v); } } />
                            </div>
                            <div class="field">
                                <label>"Target Pergantian (%)"</label>
                                <input class="input" type="number" prop:value=move || format!("{:.0}", water_change_percent.get()) on:input=move |ev| { if let Ok(v) = event_target_value(&ev).parse::<f64>() { water_change_percent.set(v); } } />
                            </div>
                            <div class="field">
                                <label>"Batas Aman Minimum (%)"</label>
                                <input class="input" type="number" prop:value=move || format!("{:.0}", water_safety_min.get()) on:input=move |ev| { if let Ok(v) = event_target_value(&ev).parse::<f64>() { water_safety_min.set(v); } } />
                            </div>
                            <div class="field">
                                <label>"Batas Aman Maksimum (%)"</label>
                                <input class="input" type="number" prop:value=move || format!("{:.0}", water_safety_max.get()) on:input=move |ev| { if let Ok(v) = event_target_value(&ev).parse::<f64>() { water_safety_max.set(v); } } />
                            </div>
                            <div class="field" style="grid-column: 1 / -1;">
                                <label>"Timeout Durasi Maksimum (detik)"</label>
                                <input class="input" type="number" min="30" max="1800" prop:value=move || water_max_duration_secs.get().to_string() on:input=move |ev| { if let Ok(v) = event_target_value(&ev).parse::<i32>() { water_max_duration_secs.set(v); } } />
                            </div>
                        </div>
                    </div>
                </GlassCard>
            </div>

            // Appearance Settings
            <GlassCard>
                <div class="col" style="gap: 14px;">
                    <h3 class="section-title">"Appearance Settings"</h3>
                    <div class="grid-2">
                        <div class="glass-subpanel row-between">
                            <div>
                                <div style="font-weight: 600;">"Tema Antarmuka"</div>
                                <div class="text-xs muted">"Pilih Liquid Glass Dark (default) atau Light Theme."</div>
                            </div>
                            <div class="tabs">
                                <button
                                    type="button"
                                    class=move || if theme.get() == "dark" { "tab-btn active" } else { "tab-btn" }
                                    on:click=move |_| {
                                        theme.set("dark".to_string());
                                        apply_appearance("dark", reduce_motion.get_untracked());
                                    }
                                >"Dark"</button>
                                <button
                                    type="button"
                                    class=move || if theme.get() == "light" { "tab-btn active" } else { "tab-btn" }
                                    on:click=move |_| {
                                        theme.set("light".to_string());
                                        apply_appearance("light", reduce_motion.get_untracked());
                                    }
                                >"Light"</button>
                            </div>
                        </div>

                        <div class="glass-subpanel row-between">
                            <div>
                                <div style="font-weight: 600;">"Reduce Motion"</div>
                                <div class="text-xs muted">"Nonaktifkan animasi latar dan transisi gerak untuk kenyamanan visual."</div>
                            </div>
                            <button
                                type="button"
                                class=move || if reduce_motion.get() { "switch active" } else { "switch" }
                                aria-label="Toggle Reduce Motion"
                                on:click=move |_| {
                                    let next = !reduce_motion.get_untracked();
                                    reduce_motion.set(next);
                                    apply_appearance(&theme.get_untracked(), next);
                                }
                            >
                                <span class="switch-knob"></span>
                            </button>
                        </div>
                    </div>
                </div>
            </GlassCard>
        </form>
    }
}
