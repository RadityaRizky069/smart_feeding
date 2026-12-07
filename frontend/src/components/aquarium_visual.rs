use crate::state::AppStore;
use aquasense_shared::AquascapeObject;
use leptos::prelude::*;
use serde::Deserialize;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

#[derive(Deserialize)]
struct SelectEventDetail {
    id: Option<String>,
}

#[derive(Deserialize)]
struct CommitEventDetail {
    objects: Vec<AquascapeObject>,
    #[serde(rename = "selectedId")]
    selected_id: Option<String>,
}

#[derive(Deserialize)]
struct DropNewEventDetail {
    object_type: String,
    x: f64,
    y: f64,
}

/// Visualisasi Aquascape Tropis 16:9 interaktif (Canvas 60 FPS + mode Aquascape Studio).
#[component]
pub fn AquariumVisual(
    water_level: Signal<f64>,
    #[prop(default = Signal::derive(|| false))] feeding_active: Signal<bool>,
    #[prop(default = false)] compact: bool,
    #[prop(optional)] objects_json: Option<Signal<String>>,
    #[prop(default = Signal::derive(|| false))] edit_mode: Signal<bool>,
    #[prop(default = Signal::derive(|| None))] selected_id: Signal<Option<String>>,
    #[prop(optional)] on_select: Option<Callback<Option<String>>>,
    #[prop(optional)] on_commit: Option<Callback<(Vec<AquascapeObject>, Option<String>)>>,
    #[prop(optional)] on_drop_new: Option<Callback<(String, f64, f64)>>,
    #[prop(optional)] on_invalid_drop: Option<Callback<()>>,
) -> impl IntoView {
    let store = use_context::<AppStore>();
    let canvas_ref = NodeRef::<leptos::html::Canvas>::new();

    let resolved_objects_json = Signal::derive(move || {
        if let Some(sig) = objects_json {
            sig.get()
        } else if let Some(st) = store {
            if st.aquascape_loaded.get() {
                serde_json::to_string(&st.aquascape_objects.get()).unwrap_or_default()
            } else {
                String::new()
            }
        } else {
            String::new()
        }
    });

    // Attach canvas CustomEvent listeners cleanly and remove them on unmount
    Effect::new(move |_| {
        let Some(canvas) = canvas_ref.get() else {
            return;
        };
        let target: web_sys::EventTarget = canvas.clone().into();
        let mut cleanups: Vec<(String, Closure<dyn FnMut(web_sys::Event)>)> = Vec::new();

        if let Some(cb) = on_select {
            let closure = Closure::<dyn FnMut(web_sys::Event)>::new(move |ev: web_sys::Event| {
                if let Ok(ce) = ev.dyn_into::<web_sys::CustomEvent>() {
                    if let Some(raw) = ce.detail().as_string() {
                        if let Ok(parsed) = serde_json::from_str::<SelectEventDetail>(&raw) {
                            cb.run(parsed.id);
                        }
                    }
                }
            });
            let _ = target
                .add_event_listener_with_callback("aq-select", closure.as_ref().unchecked_ref());
            cleanups.push(("aq-select".to_string(), closure));
        }

        if let Some(cb) = on_commit {
            let closure = Closure::<dyn FnMut(web_sys::Event)>::new(move |ev: web_sys::Event| {
                if let Ok(ce) = ev.dyn_into::<web_sys::CustomEvent>() {
                    if let Some(raw) = ce.detail().as_string() {
                        if let Ok(parsed) = serde_json::from_str::<CommitEventDetail>(&raw) {
                            cb.run((parsed.objects, parsed.selected_id));
                        }
                    }
                }
            });
            let _ = target
                .add_event_listener_with_callback("aq-commit", closure.as_ref().unchecked_ref());
            cleanups.push(("aq-commit".to_string(), closure));
        }

        if let Some(cb) = on_drop_new {
            let closure = Closure::<dyn FnMut(web_sys::Event)>::new(move |ev: web_sys::Event| {
                if let Ok(ce) = ev.dyn_into::<web_sys::CustomEvent>() {
                    if let Some(raw) = ce.detail().as_string() {
                        if let Ok(parsed) = serde_json::from_str::<DropNewEventDetail>(&raw) {
                            cb.run((parsed.object_type, parsed.x, parsed.y));
                        }
                    }
                }
            });
            let _ = target
                .add_event_listener_with_callback("aq-drop-new", closure.as_ref().unchecked_ref());
            cleanups.push(("aq-drop-new".to_string(), closure));
        }

        if let Some(cb) = on_invalid_drop {
            let closure = Closure::<dyn FnMut(web_sys::Event)>::new(move |_ev: web_sys::Event| {
                cb.run(());
            });
            let _ = target.add_event_listener_with_callback(
                "aq-invalid-drop",
                closure.as_ref().unchecked_ref(),
            );
            cleanups.push(("aq-invalid-drop".to_string(), closure));
        }

        let cleanup_store = StoredValue::new_local((target, cleanups));
        on_cleanup(move || {
            cleanup_store.update_value(|(target, cleanups)| {
                for (name, closure) in cleanups.drain(..) {
                    let _ = target.remove_event_listener_with_callback(
                        &name,
                        closure.as_ref().unchecked_ref(),
                    );
                    drop(closure);
                }
            });
        });
    });

    let stage_class = move || {
        let mut cls = if compact {
            "aquarium-stage aquarium-stage--compact".to_string()
        } else {
            "aquarium-stage".to_string()
        };
        if edit_mode.get() {
            cls.push_str(" is-editing");
        }
        cls
    };

    view! {
        <div class=stage_class>
            <canvas
                node_ref=canvas_ref
                class="aq-live-canvas"
                role="img"
                aria-label="Visualisasi aquascape tropis air tawar AquaSense dengan ikan Neon Tetra, Harlequin Rasbora, dan Guppy"
                data-water-level=move || format!("{:.1}", water_level.get().clamp(20.0, 98.0))
                data-feeding=move || if feeding_active.get() { "true" } else { "false" }
                data-edit-mode=move || if edit_mode.get() { "true" } else { "false" }
                data-selected-id=move || selected_id.get().unwrap_or_default()
                data-objects=move || resolved_objects_json.get()
            ></canvas>
        </div>
    }
}
