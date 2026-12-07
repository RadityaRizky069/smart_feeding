use crate::components::icons::Icon;
use crate::state::AppStore;
use aquasense_shared::{AquascapeObject, SaveAquascapeRequest};
use leptos::prelude::*;
use leptos::task::spawn_local;
use uuid::Uuid;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

const DRAFT_STORAGE_KEY: &str = "aquasense_aquascape_draft";
const MAX_HISTORY: usize = 40;

#[derive(Debug, Clone, Copy)]
pub struct CatalogItem {
    pub object_type: &'static str,
    pub category: &'static str,
    pub label: &'static str,
    pub default_layer: &'static str,
    pub default_y: f64,
}

pub const STUDIO_CATEGORIES: &[(&str, &str)] = &[
    ("rocks", "Batu"),
    ("coral", "Ornamen Karang"),
    ("driftwood", "Kayu"),
    ("plants", "Tanaman"),
    ("decorations", "Dekorasi"),
];

pub const CATALOG_ITEMS: &[CatalogItem] = &[
    // A. Rocks
    CatalogItem {
        object_type: "small_stone",
        category: "rocks",
        label: "Batu Sungai Kecil",
        default_layer: "foreground",
        default_y: 0.88,
    },
    CatalogItem {
        object_type: "medium_rock",
        category: "rocks",
        label: "Batu Aquascape",
        default_layer: "midground",
        default_y: 0.82,
    },
    CatalogItem {
        object_type: "large_rock",
        category: "rocks",
        label: "Batu Dekoratif Besar",
        default_layer: "midground",
        default_y: 0.81,
    },
    CatalogItem {
        object_type: "seiryu_rock",
        category: "rocks",
        label: "Batu Seiryu",
        default_layer: "midground",
        default_y: 0.82,
    },
    CatalogItem {
        object_type: "lava_rock",
        category: "rocks",
        label: "Batu Lava Vulkanik",
        default_layer: "midground",
        default_y: 0.82,
    },
    CatalogItem {
        object_type: "rock_cluster",
        category: "rocks",
        label: "Gugusan Batu",
        default_layer: "midground",
        default_y: 0.82,
    },
    // B. Coral Decorations (Freshwater-safe decorative ornaments)
    CatalogItem {
        object_type: "branching_coral_ornament",
        category: "coral",
        label: "Karang Bercabang",
        default_layer: "midground",
        default_y: 0.78,
    },
    CatalogItem {
        object_type: "rounded_coral_ornament",
        category: "coral",
        label: "Karang Bulat",
        default_layer: "midground",
        default_y: 0.82,
    },
    CatalogItem {
        object_type: "reef_arch_ornament",
        category: "coral",
        label: "Lengkungan Karang",
        default_layer: "midground",
        default_y: 0.81,
    },
    CatalogItem {
        object_type: "fan_ornament",
        category: "coral",
        label: "Ornamen Kipas Air",
        default_layer: "background",
        default_y: 0.83,
    },
    // C. Driftwood
    CatalogItem {
        object_type: "spider_wood",
        category: "driftwood",
        label: "Kayu Spider Wood",
        default_layer: "midground",
        default_y: 0.72,
    },
    CatalogItem {
        object_type: "branching_wood",
        category: "driftwood",
        label: "Kayu Bercabang",
        default_layer: "midground",
        default_y: 0.75,
    },
    CatalogItem {
        object_type: "curved_wood",
        category: "driftwood",
        label: "Kayu Melengkung",
        default_layer: "midground",
        default_y: 0.80,
    },
    CatalogItem {
        object_type: "small_roots",
        category: "driftwood",
        label: "Akar Kayu Kecil",
        default_layer: "foreground",
        default_y: 0.87,
    },
    // D. Aquatic Plants
    CatalogItem {
        object_type: "anubias",
        category: "plants",
        label: "Anubias",
        default_layer: "midground",
        default_y: 0.77,
    },
    CatalogItem {
        object_type: "java_fern",
        category: "plants",
        label: "Java Fern",
        default_layer: "background",
        default_y: 0.83,
    },
    CatalogItem {
        object_type: "aquarium_moss",
        category: "plants",
        label: "Lumut Akuarium",
        default_layer: "foreground",
        default_y: 0.87,
    },
    CatalogItem {
        object_type: "vallisneria",
        category: "plants",
        label: "Vallisneria",
        default_layer: "background",
        default_y: 0.85,
    },
    CatalogItem {
        object_type: "cryptocoryne",
        category: "plants",
        label: "Cryptocoryne",
        default_layer: "midground",
        default_y: 0.81,
    },
    CatalogItem {
        object_type: "hairgrass",
        category: "plants",
        label: "Rumput Depan",
        default_layer: "foreground",
        default_y: 0.89,
    },
    // E. Decorations
    CatalogItem {
        object_type: "stone_cave",
        category: "decorations",
        label: "Gua Batu Mini",
        default_layer: "midground",
        default_y: 0.82,
    },
    CatalogItem {
        object_type: "wood_shelter",
        category: "decorations",
        label: "Lorong Kayu Alami",
        default_layer: "midground",
        default_y: 0.83,
    },
    CatalogItem {
        object_type: "pebble_path",
        category: "decorations",
        label: "Hamparan Kerikil",
        default_layer: "foreground",
        default_y: 0.90,
    },
];

pub fn find_catalog_item(object_type: &str) -> CatalogItem {
    CATALOG_ITEMS
        .iter()
        .copied()
        .find(|i| i.object_type == object_type)
        .unwrap_or(CATALOG_ITEMS[1])
}

pub fn layer_label_id(layer: &str) -> &'static str {
    match layer {
        "background" => "Belakang",
        "foreground" => "Depan",
        _ => "Tengah",
    }
}

fn next_layer(layer: &str) -> &'static str {
    match layer {
        "background" => "midground",
        "midground" => "foreground",
        _ => "background",
    }
}

fn wrap_degrees(deg: f64) -> f64 {
    let mut d = ((deg + 180.0).rem_euclid(360.0)) - 180.0;
    if d <= -180.0 {
        d = 180.0;
    }
    (d * 10.0).round() / 10.0
}

fn read_local_draft() -> Option<Vec<AquascapeObject>> {
    let raw = web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item(DRAFT_STORAGE_KEY).ok().flatten())?;
    serde_json::from_str::<Vec<AquascapeObject>>(&raw).ok()
}

fn write_local_draft(objects: Option<&[AquascapeObject]>) {
    if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        match objects {
            Some(list) => {
                if let Ok(json) = serde_json::to_string(list) {
                    let _ = storage.set_item(DRAFT_STORAGE_KEY, &json);
                }
            }
            None => {
                let _ = storage.remove_item(DRAFT_STORAGE_KEY);
            }
        }
    }
}

#[derive(Clone, Copy)]
pub struct AquascapeStudioState {
    pub edit_mode: RwSignal<bool>,
    pub library_open: RwSignal<bool>,
    pub active_category: RwSignal<String>,
    pub draft_objects: RwSignal<Vec<AquascapeObject>>,
    pub selected_id: RwSignal<Option<String>>,
    pub undo_stack: RwSignal<Vec<Vec<AquascapeObject>>>,
    pub redo_stack: RwSignal<Vec<Vec<AquascapeObject>>>,
    pub saving: RwSignal<bool>,
    pub has_unsaved: RwSignal<bool>,
    pub tap_counter: RwSignal<usize>,
}

impl AquascapeStudioState {
    pub fn new() -> Self {
        Self {
            edit_mode: RwSignal::new(false),
            library_open: RwSignal::new(false),
            active_category: RwSignal::new("rocks".to_string()),
            draft_objects: RwSignal::new(Vec::new()),
            selected_id: RwSignal::new(None),
            undo_stack: RwSignal::new(Vec::new()),
            redo_stack: RwSignal::new(Vec::new()),
            saving: RwSignal::new(false),
            has_unsaved: RwSignal::new(false),
            tap_counter: RwSignal::new(0),
        }
    }

    pub fn enter(&self, store: AppStore) {
        if let Some(local) = read_local_draft() {
            self.draft_objects.set(local);
            self.has_unsaved.set(true);
        } else {
            let current = store.aquascape_objects.get_untracked();
            self.draft_objects.set(current);
            self.has_unsaved.set(false);
        }
        self.undo_stack.set(Vec::new());
        self.redo_stack.set(Vec::new());
        self.selected_id.set(None);
        let is_wide = web_sys::window()
            .and_then(|w| w.inner_width().ok())
            .and_then(|v| v.as_f64())
            .map(|w| w >= 900.0)
            .unwrap_or(true);
        self.library_open.set(is_wide);
        self.edit_mode.set(true);
    }

    pub fn exit_discard(&self, store: AppStore) {
        let saved = store.aquascape_objects.get_untracked();
        self.draft_objects.set(saved);
        self.undo_stack.set(Vec::new());
        self.redo_stack.set(Vec::new());
        self.selected_id.set(None);
        self.library_open.set(false);
        self.has_unsaved.set(false);
        write_local_draft(None);
        self.edit_mode.set(false);
    }

    pub fn commit_mutation(&self, next: Vec<AquascapeObject>) {
        let prev = self.draft_objects.get_untracked();
        self.undo_stack.update(|stack| {
            stack.push(prev);
            if stack.len() > MAX_HISTORY {
                stack.remove(0);
            }
        });
        self.redo_stack.set(Vec::new());
        write_local_draft(Some(&next));
        self.draft_objects.set(next);
        self.has_unsaved.set(true);
    }

    pub fn undo(&self) {
        let mut popped: Option<Vec<AquascapeObject>> = None;
        self.undo_stack.update(|stack| {
            popped = stack.pop();
        });
        if let Some(prev) = popped {
            let cur = self.draft_objects.get_untracked();
            self.redo_stack.update(|stack| {
                stack.push(cur);
                if stack.len() > MAX_HISTORY {
                    stack.remove(0);
                }
            });
            if let Some(sel) = self.selected_id.get_untracked() {
                if !prev.iter().any(|o| o.id == sel) {
                    self.selected_id.set(None);
                }
            }
            write_local_draft(Some(&prev));
            self.draft_objects.set(prev);
            self.has_unsaved.set(true);
        }
    }

    pub fn redo(&self) {
        let mut popped: Option<Vec<AquascapeObject>> = None;
        self.redo_stack.update(|stack| {
            popped = stack.pop();
        });
        if let Some(next) = popped {
            let cur = self.draft_objects.get_untracked();
            let restored_id = if self.selected_id.get_untracked().is_none() {
                next.iter()
                    .rev()
                    .find(|o| !cur.iter().any(|c| c.id == o.id))
                    .map(|o| o.id.clone())
            } else {
                None
            };
            self.undo_stack.update(|stack| {
                stack.push(cur);
                if stack.len() > MAX_HISTORY {
                    stack.remove(0);
                }
            });
            if let Some(sel) = self.selected_id.get_untracked() {
                if !next.iter().any(|o| o.id == sel) {
                    self.selected_id.set(None);
                }
            } else if let Some(rid) = restored_id {
                self.selected_id.set(Some(rid));
            }
            write_local_draft(Some(&next));
            self.draft_objects.set(next);
            self.has_unsaved.set(true);
        }
    }

    pub fn add_object(&self, object_type: &str, pos: Option<(f64, f64)>) {
        let item = find_catalog_item(object_type);
        let (x, y) = match pos {
            Some((px, py)) => (px.clamp(0.06, 0.94), py.clamp(0.20, 0.92)),
            None => {
                let idx = self.tap_counter.get_untracked();
                self.tap_counter.set(idx.wrapping_add(1));
                let spots = [0.50, 0.41, 0.60, 0.46, 0.56, 0.35, 0.66];
                let sx = spots[idx % spots.len()];
                (sx, item.default_y)
            }
        };

        let new_id = format!("aq-{}", Uuid::new_v4().simple());
        let obj = AquascapeObject {
            id: new_id.clone(),
            object_type: item.object_type.to_string(),
            category: item.category.to_string(),
            x: (x * 1000.0).round() / 1000.0,
            y: (y * 1000.0).round() / 1000.0,
            scale: 1.0,
            rotation: 0.0,
            layer: item.default_layer.to_string(),
            flip_x: false,
        };

        let mut list = self.draft_objects.get_untracked();
        if list.len() >= 60 {
            return;
        }
        list.push(obj);
        self.commit_mutation(list);
        self.selected_id.set(Some(new_id));
    }

    pub fn mutate_selected<F: FnOnce(&mut AquascapeObject)>(&self, f: F) {
        let Some(sel) = self.selected_id.get_untracked() else {
            return;
        };
        let mut list = self.draft_objects.get_untracked();
        if let Some(obj) = list.iter_mut().find(|o| o.id == sel) {
            f(obj);
            self.commit_mutation(list);
        }
    }

    pub fn rotate_selected(&self, delta_deg: f64) {
        self.mutate_selected(|o| {
            o.rotation = wrap_degrees(o.rotation + delta_deg);
        });
    }

    pub fn scale_selected(&self, delta: f64) {
        self.mutate_selected(|o| {
            let next = (o.scale + delta).clamp(0.45, 2.0);
            o.scale = (next * 100.0).round() / 100.0;
        });
    }

    pub fn cycle_layer_selected(&self) {
        self.mutate_selected(|o| {
            o.layer = next_layer(&o.layer).to_string();
        });
    }

    pub fn flip_selected(&self) {
        self.mutate_selected(|o| {
            o.flip_x = !o.flip_x;
        });
    }

    pub fn duplicate_selected(&self) {
        let Some(sel) = self.selected_id.get_untracked() else {
            return;
        };
        let mut list = self.draft_objects.get_untracked();
        if list.len() >= 60 {
            return;
        }
        let Some(src) = list.iter().find(|o| o.id == sel).cloned() else {
            return;
        };
        let dup_id = format!("aq-{}", Uuid::new_v4().simple());
        let mut dup = src;
        dup.id = dup_id.clone();
        dup.x = if dup.x + 0.055 <= 0.93 {
            ((dup.x + 0.055) * 1000.0).round() / 1000.0
        } else {
            ((dup.x - 0.055).max(0.07) * 1000.0).round() / 1000.0
        };
        list.push(dup);
        self.commit_mutation(list);
        self.selected_id.set(Some(dup_id));
    }

    pub fn delete_selected(&self) {
        let Some(sel) = self.selected_id.get_untracked() else {
            return;
        };
        let mut list = self.draft_objects.get_untracked();
        let before = list.len();
        list.retain(|o| o.id != sel);
        if list.len() != before {
            self.commit_mutation(list);
            self.selected_id.set(None);
        }
    }

    pub fn save(&self, store: AppStore) {
        let Some(token) = store.require_auth_or_prompt() else {
            return;
        };
        if self.saving.get_untracked() {
            return;
        }
        let objects = self.draft_objects.get_untracked();
        let state = *self;
        state.saving.set(true);
        spawn_local(async move {
            let req = SaveAquascapeRequest { objects };
            match crate::api::save_aquascape(&token, &req).await {
                Ok(resp) => {
                    store.aquascape_objects.set(resp.objects.clone());
                    store.aquascape_loaded.set(true);
                    state.draft_objects.set(resp.objects);
                    state.has_unsaved.set(false);
                    write_local_draft(None);
                    store.push_toast(
                        "success",
                        "Aquascape Studio",
                        "Susunan akuarium berhasil disimpan.",
                    );
                }
                Err(e) => {
                    store.push_toast("danger", "Gagal Menyimpan Aquascape", e);
                }
            }
            state.saving.set(false);
        });
    }
}

/// Floating Liquid Glass Toolbar + Collapsible Object Library untuk Aquascape Studio.
#[component]
pub fn AquascapeStudioPanel(studio: AquascapeStudioState) -> impl IntoView {
    let store = use_context::<AppStore>().expect("AppStore");

    // Keyboard shortcuts while Aquascape Studio is active (cleaned up on unmount)
    Effect::new(move |_| {
        let Some(win) = web_sys::window() else {
            return;
        };
        let target: web_sys::EventTarget = win.into();
        let closure = Closure::<dyn FnMut(web_sys::Event)>::new(move |ev: web_sys::Event| {
            let Ok(kev) = ev.dyn_into::<web_sys::KeyboardEvent>() else {
                return;
            };
            // Ignore shortcuts when typing inside inputs
            if let Some(el) = kev
                .target()
                .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            {
                let tag = el.tag_name().to_uppercase();
                if tag == "INPUT" || tag == "TEXTAREA" || tag == "SELECT" {
                    return;
                }
            }

            let key = kev.key();
            let mod_key = kev.ctrl_key() || kev.meta_key();
            if mod_key && (key == "z" || key == "Z") {
                kev.prevent_default();
                if kev.shift_key() {
                    studio.redo();
                } else {
                    studio.undo();
                }
            } else if mod_key && (key == "y" || key == "Y") {
                kev.prevent_default();
                studio.redo();
            } else if key == "Delete" || key == "Backspace" {
                if studio.selected_id.get_untracked().is_some() {
                    kev.prevent_default();
                    studio.delete_selected();
                }
            } else if key == "Escape" {
                if studio.selected_id.get_untracked().is_some() {
                    studio.selected_id.set(None);
                } else if studio.library_open.get_untracked() {
                    studio.library_open.set(false);
                }
            }
        });
        let _ =
            target.add_event_listener_with_callback("keydown", closure.as_ref().unchecked_ref());
        let cleanup_store = StoredValue::new_local(Some((target, closure)));
        on_cleanup(move || {
            cleanup_store.update_value(|slot| {
                if let Some((target, closure)) = slot.take() {
                    let _ = target.remove_event_listener_with_callback(
                        "keydown",
                        closure.as_ref().unchecked_ref(),
                    );
                    drop(closure);
                }
            });
        });
    });

    let selected_object = Signal::derive(move || {
        let sel = studio.selected_id.get()?;
        studio.draft_objects.get().into_iter().find(|o| o.id == sel)
    });

    let can_undo = Signal::derive(move || !studio.undo_stack.get().is_empty());
    let can_redo = Signal::derive(move || !studio.redo_stack.get().is_empty());

    view! {
        <div class="studio-dock" role="region" aria-label="Kontrol Aquascape Studio">
            // Floating Compact Liquid Glass Toolbar
            <div class="studio-toolbar">
                <div class="studio-group">
                    <button
                        type="button"
                        class=move || if studio.library_open.get() { "studio-btn studio-btn-active" } else { "studio-btn" }
                        title="Buka atau tutup pustaka dekorasi"
                        aria-expanded=move || if studio.library_open.get() { "true" } else { "false" }
                        on:click=move |_| studio.library_open.update(|v| *v = !*v)
                    >
                        <Icon name="plus" size=15 />
                        <span>"Objek"</span>
                    </button>

                    <button
                        type="button"
                        class="studio-btn studio-btn-icon"
                        title="Undo (Ctrl+Z)"
                        aria-label="Undo"
                        disabled=move || !can_undo.get()
                        on:click=move |_| studio.undo()
                    >
                        <Icon name="undo" size=15 />
                    </button>

                    <button
                        type="button"
                        class="studio-btn studio-btn-icon"
                        title="Redo (Ctrl+Y)"
                        aria-label="Redo"
                        disabled=move || !can_redo.get()
                        on:click=move |_| studio.redo()
                    >
                        <Icon name="redo" size=15 />
                    </button>
                </div>

                <span class="studio-divider" aria-hidden="true"></span>

                // Contextual Transform Controls for Selected Object
                <div class="studio-group studio-group-transform">
                    {move || {
                        let sel = selected_object.get();
                        let disabled = sel.is_none();
                        let layer_txt = sel
                            .as_ref()
                            .map(|o| format!("Lapisan: {}", layer_label_id(&o.layer)))
                            .unwrap_or_else(|| "Lapisan".to_string());
                        let sel_name = sel
                            .as_ref()
                            .map(|o| find_catalog_item(&o.object_type).label)
                            .unwrap_or("Pilih objek di akuarium");

                        view! {
                            <span class="studio-selection-pill" title=sel_name>{sel_name}</span>

                            <button
                                type="button"
                                class="studio-btn studio-btn-icon"
                                title="Putar kiri 15°"
                                aria-label="Putar kiri"
                                disabled=disabled
                                on:click=move |_| studio.rotate_selected(-15.0)
                            >
                                <Icon name="rotate-ccw" size=15 />
                            </button>

                            <button
                                type="button"
                                class="studio-btn studio-btn-icon"
                                title="Putar kanan 15°"
                                aria-label="Putar kanan"
                                disabled=disabled
                                on:click=move |_| studio.rotate_selected(15.0)
                            >
                                <Icon name="rotate-cw" size=15 />
                            </button>

                            <button
                                type="button"
                                class="studio-btn studio-btn-icon"
                                title="Perkecil objek"
                                aria-label="Perkecil ukuran"
                                disabled=disabled
                                on:click=move |_| studio.scale_selected(-0.12)
                            >
                                <Icon name="minus" size=15 />
                            </button>

                            <button
                                type="button"
                                class="studio-btn studio-btn-icon"
                                title="Perbesar objek"
                                aria-label="Perbesar ukuran"
                                disabled=disabled
                                on:click=move |_| studio.scale_selected(0.12)
                            >
                                <Icon name="plus" size=15 />
                            </button>

                            <button
                                type="button"
                                class="studio-btn"
                                title="Ubah lapisan kedalaman (Belakang / Tengah / Depan)"
                                disabled=disabled
                                on:click=move |_| studio.cycle_layer_selected()
                            >
                                <Icon name="layers" size=15 />
                                <span class="studio-btn-text">{layer_txt}</span>
                            </button>

                            <button
                                type="button"
                                class="studio-btn studio-btn-icon"
                                title="Balik horizontal"
                                aria-label="Balik horizontal"
                                disabled=disabled
                                on:click=move |_| studio.flip_selected()
                            >
                                <Icon name="flip" size=15 />
                            </button>

                            <button
                                type="button"
                                class="studio-btn studio-btn-icon"
                                title="Duplikat objek"
                                aria-label="Duplikat objek"
                                disabled=disabled
                                on:click=move |_| studio.duplicate_selected()
                            >
                                <Icon name="copy" size=15 />
                            </button>

                            <button
                                type="button"
                                class="studio-btn studio-btn-icon studio-btn-danger"
                                title="Hapus objek (Delete)"
                                aria-label="Hapus objek"
                                disabled=disabled
                                on:click=move |_| studio.delete_selected()
                            >
                                <Icon name="trash" size=15 />
                            </button>
                        }
                    }}
                </div>

                <span class="studio-divider" aria-hidden="true"></span>

                // Save & Exit actions
                <div class="studio-group">
                    <button
                        type="button"
                        class="studio-btn"
                        on:click=move |_| studio.exit_discard(store)
                    >
                        <Icon name="x" size=15 />
                        <span>{move || if studio.has_unsaved.get() { "Batal" } else { "Selesai" }}</span>
                    </button>

                    <button
                        type="button"
                        class="studio-btn studio-btn-primary"
                        disabled=move || studio.saving.get()
                        on:click=move |_| studio.save(store)
                    >
                        <Icon name="check" size=15 />
                        <span>{move || if studio.saving.get() { "Menyimpan..." } else { "Simpan" }}</span>
                    </button>
                </div>
            </div>

            // Collapsible Floating Liquid Glass Object Library Drawer
            {move || studio.library_open.get().then(|| {
                let current_cat = studio.active_category.get();
                let items: Vec<CatalogItem> = CATALOG_ITEMS
                    .iter()
                    .copied()
                    .filter(|item| item.category == current_cat)
                    .collect();

                view! {
                    <div class="studio-library" role="region" aria-label="Pustaka Objek Dekorasi Akuarium">
                        <div class="studio-library-head">
                            <div class="studio-cat-tabs" role="tablist" aria-label="Kategori dekorasi">
                                {STUDIO_CATEGORIES.iter().map(|(cat_id, cat_label)| {
                                    let cid = *cat_id;
                                    view! {
                                        <button
                                            type="button"
                                            role="tab"
                                            aria-selected=move || if studio.active_category.get() == cid { "true" } else { "false" }
                                            class=move || if studio.active_category.get() == cid { "studio-cat-tab active" } else { "studio-cat-tab" }
                                            on:click=move |_| studio.active_category.set(cid.to_string())
                                        >
                                            {*cat_label}
                                        </button>
                                    }
                                }).collect_view()}
                            </div>
                            <span class="studio-library-hint">
                                {move || if studio.active_category.get() == "coral" {
                                    "Ornamen dekoratif aman untuk akuarium air tawar • Seret atau ketuk"
                                } else {
                                    "Seret ke akuarium atau ketuk untuk menempatkan"
                                }}
                            </span>
                        </div>

                        <div class="studio-grid">
                            {items.into_iter().map(|item| {
                                let obj_type = item.object_type;
                                view! {
                                    <button
                                        type="button"
                                        class="studio-item"
                                        draggable="true"
                                        data-aq-drag-type=obj_type
                                        title=format!("Tambahkan {}", item.label)
                                        on:click=move |_| studio.add_object(obj_type, None)
                                    >
                                        <div class="studio-item-thumb">
                                            <canvas
                                                class="aq-thumb-canvas"
                                                data-obj-type=obj_type
                                                width="96"
                                                height="68"
                                                aria-hidden="true"
                                            ></canvas>
                                        </div>
                                        <span class="studio-item-label">{item.label}</span>
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                    </div>
                }
            })}
        </div>
    }
}
