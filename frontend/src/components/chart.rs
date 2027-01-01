use leptos::prelude::*;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq)]
pub struct ChartPoint {
    pub recorded_at: chrono::DateTime<chrono::Utc>,
    pub label: String,
    pub value: f64,
    pub timestamp: String,
}

/// Grafik SVG minimalis dengan garis halus, cyan soft glow, grid tipis, dan tooltip interaktif.
#[component]
pub fn SvgLineChart(
    title: &'static str,
    points: Signal<Vec<ChartPoint>>,
    live_end: Signal<Option<chrono::DateTime<chrono::Utc>>>,
    unit: Signal<String>,
    color: Signal<String>,
    empty_message: &'static str,
) -> impl IntoView {
    let selected_idx = RwSignal::new(Option::<usize>::None);
    // ID gradien/filter harus unik per instance agar beberapa grafik dalam
    // satu halaman tidak saling menimpa definisi SVG.
    let chart_uid = Uuid::new_v4().simple().to_string();
    let area_id = format!("aqChartArea-{chart_uid}");
    let glow_id = format!("aqLineGlow-{chart_uid}");

    view! {
        <div class="col" style="gap: 8px;" on:mouseleave=move |_| selected_idx.set(None)>
            {move || {
                let pts = points.get();
                if pts.is_empty() {
                    return view! {
                        <div class="empty-state">
                            <div style="font-weight: 600;">{empty_message}</div>
                            <div class="text-xs muted">"Data riwayat akan muncul secara otomatis seiring pembaruan sensor."</div>
                        </div>
                    }.into_any();
                }

                let width = 500.0_f64;
                let height = 214.0_f64;
                let pad_l = 56.0_f64;
                let pad_r = 42.0_f64;
                let pad_t = 18.0_f64;
                let pad_b = 30.0_f64;
                let plot_w = width - pad_l - pad_r;
                let plot_h = height - pad_t - pad_b;

                let mut min_v = pts.iter().map(|p| p.value).fold(f64::INFINITY, f64::min);
                let mut max_v = pts.iter().map(|p| p.value).fold(f64::NEG_INFINITY, f64::max);
                let padding = ((max_v - min_v) * 0.12).max(0.3);
                min_v = if min_v >= 0.0 { (min_v - padding).max(0.0) } else { min_v - padding };
                max_v += padding;
                let range = (max_v - min_v).max(0.1);

                let n = pts.len();
                let end = live_end.get();
                let coords: Vec<(f64, f64)> = pts
                    .iter()
                    .enumerate()
                    .map(|(i, p)| {
                        let x = if let Some(now) = end {
                            let age = (now - p.recorded_at).num_milliseconds() as f64;
                            pad_l + (1.0 - age / 600_000.0).clamp(0.0, 1.0) * plot_w
                        } else if n == 1 { pad_l + plot_w / 2.0 }
                            else { pad_l + (i as f64 / (n - 1) as f64) * plot_w };
                        let y = pad_t + (1.0 - (p.value - min_v) / range) * plot_h;
                        (x, y)
                    })
                    .collect();

                let mut line_path = String::new();
                for (i, (x, y)) in coords.iter().enumerate() {
                    if i == 0 {
                        line_path.push_str(&format!("M {:.1} {:.1}", x, y));
                    } else {
                        let (px, py) = coords[i - 1];
                        let cx = (px + x) * 0.5;
                        line_path.push_str(&format!(" C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1}", cx, py, cx, y, x, y));
                    }
                }

                let first_x = coords.first().map(|c| c.0).unwrap_or(pad_l);
                let last_x = coords.last().map(|c| c.0).unwrap_or(width - pad_r);
                let bottom_y = pad_t + plot_h;
                let area_path = format!(
                    "{} L {:.1} {:.1} L {:.1} {:.1} Z",
                    line_path, last_x, bottom_y, first_x, bottom_y
                );

                let stroke_col = color.get();
                let unit_str = unit.get();

                let grid_vals = [
                    max_v,
                    min_v + range * 0.66,
                    min_v + range * 0.33,
                    min_v,
                ];

                let active_idx = selected_idx
                    .get()
                    .filter(|&i| i < pts.len())
                    .unwrap_or(pts.len() - 1);
                let active_pt = pts[active_idx].clone();
                let (ax, _ay) = coords[active_idx];

                // Time continues advancing during gaps, without synthetic samples.
                let labels = if end.is_some() { 3 } else { n.min(3) };

                view! {
                    <div>
                        <div class="chart-container">
                            <svg class="chart-svg" viewBox="0 0 500 214" role="img" aria-label=format!("Grafik {title} ({unit_str})")>
                                <defs>
                                    <linearGradient id=area_id.clone() x1="0" y1="0" x2="0" y2="1">
                                        <stop offset="0%" stop-color=stroke_col.clone() stop-opacity="0.32"/>
                                        <stop offset="100%" stop-color=stroke_col.clone() stop-opacity="0.0"/>
                                    </linearGradient>
                                    <filter id=glow_id.clone() x="-10%" y="-20%" width="120%" height="140%">
                                        <feGaussianBlur stdDeviation="3" result="blur"/>
                                        <feMerge>
                                            <feMergeNode in="blur"/>
                                            <feMergeNode in="SourceGraphic"/>
                                        </feMerge>
                                    </filter>
                                </defs>

                                // Horizontal minimal gridlines + Y labels
                                {grid_vals.into_iter().enumerate().map(|(i, val)| {
                                    let y = pad_t + (i as f64 / 3.0) * plot_h;
                                    view! {
                                        <g>
                                            <line
                                                x1=format!("{:.1}", pad_l)
                                                y1=format!("{:.1}", y)
                                                x2=format!("{:.1}", width - pad_r)
                                                y2=format!("{:.1}", y)
                                                stroke="rgba(255,255,255,0.08)"
                                                stroke-dasharray="4 5"
                                            />
                                            <text
                                                x=format!("{:.1}", pad_l - 8.0)
                                                y=format!("{:.1}", y + 4.0)
                                                text-anchor="end"
                                                font-size="14"
                                                fill="var(--text-secondary)"
                                            >
                                                {format!("{:.1}", val)}
                                            </text>
                                        </g>
                                    }
                                }).collect_view()}

                                // Area fill
                                <path d=area_path fill=format!("url(#{})", area_id)/>

                                // Smooth glowing line with gentle draw-in transition
                                <path
                                    class="chart-line-draw"
                                    d=line_path
                                    fill="none"
                                    stroke=stroke_col.clone()
                                    stroke-width="2.2"
                                    stroke-linecap="round"
                                    filter=format!("url(#{})", glow_id)
                                />

                                // Active guide vertical line
                                <line
                                    x1=format!("{:.1}", ax)
                                    y1=format!("{:.1}", pad_t)
                                    x2=format!("{:.1}", ax)
                                    y2=format!("{:.1}", bottom_y)
                                    stroke=stroke_col.clone()
                                    stroke-opacity="0.35"
                                    stroke-dasharray="3 4"
                                />

                                // Interactive data points
                                {coords.iter().enumerate().map(|(i, (x, y))| {
                                    let is_active = i == active_idx;
                                    let r = if is_active { "5.5" } else { "3.2" };
                                    let fill = if is_active { stroke_col.clone() } else { "rgba(255,255,255,0.52)".to_string() };
                                    view! {
                                        <g
                                            style="cursor: pointer;"
                                            on:mouseenter=move |_| {
                                                if selected_idx.get_untracked() != Some(i) {
                                                    selected_idx.set(Some(i));
                                                }
                                            }
                                            on:click=move |_| selected_idx.set(Some(i))
                                        >
                                            <circle cx=format!("{:.1}", x) cy=format!("{:.1}", y) r="11" fill="transparent"/>
                                            <circle
                                                cx=format!("{:.1}", x)
                                                cy=format!("{:.1}", y)
                                                r=r
                                                fill=fill
                                                stroke="rgba(16,23,27,0.85)"
                                                stroke-width=if is_active { "2" } else { "0" }
                                            />
                                        </g>
                                    }
                                }).collect_view()}

                                // X-axis time labels
                                {(0..labels).map(|k| {
                                    let (x, lbl) = if let Some(now) = end {
                                        let t = now - chrono::Duration::seconds(300 * (2 - k) as i64);
                                        (pad_l + plot_w * k as f64 / 2.0, crate::pages::fmt_time_short(t))
                                    } else {
                                        let idx = (n - 1) * k / (labels - 1).max(1);
                                        (coords[idx].0, pts[idx].label.clone())
                                    };
                                    view! {
                                        <text
                                            x=format!("{:.1}", x)
                                            y=format!("{:.1}", height - 6.0)
                                            text-anchor="middle"
                                            font-size="14"
                                            fill="var(--text-secondary)"
                                        >
                                            {lbl}
                                        </text>
                                    }
                                }).collect_view()}
                            </svg>
                        </div>

                        <div class="chart-tooltip">
                            <div class="row" style="gap: 10px;">
                                <span style=format!("width: 10px; height: 10px; border-radius: 50%; background: {}; display: inline-block;", stroke_col)></span>
                                <span class="muted">{if active_idx + 1 == n { "Terbaru" } else { "Titik terpilih" }}</span>
                                <strong style="color: var(--text-primary);">{active_pt.timestamp}</strong>
                            </div>
                            <div style="font-weight: 700; color: var(--text-primary); font-size: 0.98rem;">
                                {format!("{:.2} {}", active_pt.value, unit_str)}
                            </div>
                        </div>
                    </div>
                }.into_any()
            }}
        </div>
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct BucketPoint {
    pub label: String,
    pub tooltip: String,
    pub max: Option<f64>,
    pub min: Option<f64>,
    pub avg: Option<f64>,
    pub count: u64,
}

/// Grafik batang nilai puncak tiap ember waktu. Batang puncak global disorot dengan glow
/// dan label nilai; arahkan kursor ke batang lain untuk melihat ringkasan ember tersebut.
#[component]
pub fn SvgBucketChart(
    title: &'static str,
    points: Signal<Vec<BucketPoint>>,
    unit: Signal<String>,
    color: Signal<String>,
    bucket_noun: &'static str,
) -> impl IntoView {
    let selected_idx = RwSignal::new(Option::<usize>::None);
    let chart_uid = Uuid::new_v4().simple().to_string();
    let glow_id = format!("aqBucketGlow-{chart_uid}");

    view! {
        <div class="col" style="gap: 8px;" on:mouseleave=move |_| selected_idx.set(None)>
            {move || {
                let pts = points.get();
                let max_v = pts
                    .iter()
                    .filter_map(|p| p.max)
                    .filter(|v| v.is_finite())
                    .fold(f64::NEG_INFINITY, f64::max);
                if pts.is_empty() || !max_v.is_finite() {
                    return view! {
                        <div class="empty-state bucket-empty">
                            <div class="text-xs muted">"Belum ada pembacaan untuk metrik ini pada rentang ini."</div>
                        </div>
                    }.into_any();
                }

                let n = pts.len();
                let peak_idx = pts
                    .iter()
                    .position(|p| {
                        p.max.is_some_and(|v| (v - max_v).abs() <= f64::EPSILON * max_v.abs().max(1.0))
                    })
                    .unwrap_or(0);
                // Semua metrik bernilai tak negatif; bila ada nilai negatif, garis nol tetap dihormati.
                let low_v = pts
                    .iter()
                    .filter_map(|p| p.max)
                    .filter(|v| v.is_finite())
                    .fold(0.0_f64, f64::min);
                let high_v = if max_v > low_v {
                    low_v + (max_v - low_v) * 1.14
                } else {
                    low_v + 1.0
                };
                let range = (high_v - low_v).max(1e-9);

                let width = 500.0_f64;
                let height = 168.0_f64;
                let pad_x = 10.0_f64;
                let pad_t = 26.0_f64;
                let pad_b = 26.0_f64;
                let plot_w = width - pad_x * 2.0;
                let plot_h = height - pad_t - pad_b;
                let slot_w = plot_w / n as f64;
                let bar_w = (slot_w * 0.62).clamp(3.0, 30.0);
                let y_of = |v: f64| pad_t + (1.0 - (v - low_v) / range) * plot_h;
                let base_y = y_of(0.0);

                let stroke_col = color.get();
                let unit_str = unit.get();
                let active_idx = selected_idx.get().filter(|&i| i < n).unwrap_or(peak_idx);
                let active = pts[active_idx].clone();

                let tick_every = (n / 6).max(1);
                let mut ticks: Vec<usize> = (0..n).step_by(tick_every).collect();
                if let Some(&last) = ticks.last() {
                    if last != n - 1 {
                        if n - 1 - last >= tick_every / 2 {
                            ticks.push(n - 1);
                        } else if let Some(slot) = ticks.last_mut() {
                            *slot = n - 1;
                        }
                    }
                }

                let stats = match (active.max, active.min, active.avg) {
                    (Some(mx), Some(mn), Some(av)) => format!(
                        "Maks {:.1} {u} · Min {:.1} {u} · Rata-rata {:.1} {u} · {} bacaan",
                        mx, mn, av, active.count, u = unit_str
                    ),
                    _ => format!("Tidak ada pembacaan pada {} ini.", bucket_noun),
                };
                let tooltip_label = active.tooltip.clone();
                let active_is_peak = active_idx == peak_idx;
                let chart_label = format!(
                    "Grafik nilai puncak {title} per {bucket_noun} WIB ({unit_str}). Gunakan tombol panah kiri dan kanan untuk memeriksa tiap {bucket_noun}."
                );
                let key_noun = bucket_noun;

                view! {
                    <div>
                        <div
                            class="chart-container bucket-chart"
                            tabindex="0"
                            role="group"
                            aria-label=chart_label
                            aria-keyshortcuts="ArrowLeft ArrowRight Home End"
                            on:keydown=move |ev| {
                                let current = selected_idx
                                    .get_untracked()
                                    .filter(|&i| i < n)
                                    .unwrap_or(peak_idx);
                                let next = match ev.key().as_str() {
                                    "ArrowLeft" => Some(current.saturating_sub(1)),
                                    "ArrowRight" => Some((current + 1).min(n - 1)),
                                    "Home" => Some(0),
                                    "End" => Some(n - 1),
                                    "Enter" | " " => Some(current),
                                    _ => None,
                                };
                                if let Some(next) = next {
                                    ev.prevent_default();
                                    selected_idx.set(Some(next));
                                }
                            }
                        >
                            <svg
                                class="chart-svg"
                                viewBox="0 0 500 168"
                                role="img"
                                aria-label=format!("Grafik nilai puncak {title} per {key_noun} WIB ({unit_str})")
                            >
                                <defs>
                                    <filter id=glow_id.clone() x="-30%" y="-30%" width="160%" height="160%">
                                        <feGaussianBlur stdDeviation="2.5" result="blur"/>
                                        <feMerge>
                                            <feMergeNode in="blur"/>
                                            <feMergeNode in="SourceGraphic"/>
                                        </feMerge>
                                    </filter>
                                </defs>

                                <line
                                    x1=format!("{:.1}", pad_x)
                                    y1=format!("{:.1}", base_y)
                                    x2=format!("{:.1}", width - pad_x)
                                    y2=format!("{:.1}", base_y)
                                    stroke="rgba(255,255,255,0.10)"
                                    stroke-dasharray="4 5"
                                />

                                {pts.iter().enumerate().map(|(i, p)| {
                                    let x = pad_x + i as f64 * slot_w + (slot_w - bar_w) * 0.5;
                                    let is_peak = i == peak_idx;
                                    let is_active = i == active_idx;
                                    let (rect_y, rect_h) = match p.max.filter(|v| v.is_finite()) {
                                        Some(v) => {
                                            let y = y_of(v);
                                            if y <= base_y {
                                                let h = (base_y - y).max(2.0);
                                                (base_y - h, h)
                                            } else {
                                                let h = (y - base_y).max(2.0);
                                                (base_y, h)
                                            }
                                        }
                                        None => (base_y, 0.0),
                                    };
                                    let has_bar = p.max.is_some_and(|v| v.is_finite());
                                    let opacity = if is_peak { "1" } else if is_active { "0.7" } else { "0.3" };
                                    let rx = (bar_w * 0.28).clamp(1.5, 5.0);
                                    let hit_x = pad_x + i as f64 * slot_w;
                                    view! {
                                        <g
                                            aria-hidden="true"
                                            style="cursor: pointer;"
                                            on:mouseenter=move |_| selected_idx.set(Some(i))
                                            on:click=move |_| selected_idx.set(Some(i))
                                        >
                                            <rect
                                                x=format!("{:.2}", hit_x)
                                                y=format!("{:.1}", pad_t)
                                                width=format!("{:.2}", slot_w)
                                                height=format!("{:.1}", plot_h + pad_b)
                                                fill="transparent"
                                            />
                                            {has_bar.then(|| view! {
                                                <rect
                                                    x=format!("{:.2}", x)
                                                    y=format!("{:.2}", rect_y)
                                                    width=format!("{:.2}", bar_w)
                                                    height=format!("{:.2}", rect_h)
                                                    rx=format!("{:.2}", rx)
                                                    fill=stroke_col.clone()
                                                    fill-opacity=opacity
                                                    filter=if is_peak {
                                                        format!("url(#{})", glow_id)
                                                    } else {
                                                        "none".to_string()
                                                    }
                                                />
                                            })}
                                            {is_peak.then(|| view! {
                                                <text
                                                    x=format!("{:.2}", (x + bar_w * 0.5).clamp(24.0, width - 24.0))
                                                    y=format!("{:.2}", (rect_y - 7.0).max(13.0))
                                                    text-anchor="middle"
                                                    font-size="13.5"
                                                    font-weight="600"
                                                    fill="var(--text-primary)"
                                                >{format!("{:.1}", max_v)}</text>
                                            })}
                                        </g>
                                    }
                                }).collect_view()}

                                {ticks.into_iter().map(|i| {
                                    let cx = pad_x + i as f64 * slot_w + slot_w * 0.5;
                                    let (tx, anchor) = if n == 1 {
                                        (cx, "middle")
                                    } else if i == 0 {
                                        (pad_x, "start")
                                    } else if i == n - 1 {
                                        (width - pad_x, "end")
                                    } else {
                                        (cx, "middle")
                                    };
                                    let lbl = pts[i].label.clone();
                                    view! {
                                        <text
                                            x=format!("{:.1}", tx)
                                            y=format!("{:.1}", height - 7.0)
                                            text-anchor=anchor
                                            font-size="12.5"
                                            fill="var(--text-secondary)"
                                        >{lbl}</text>
                                    }
                                }).collect_view()}
                            </svg>
                        </div>

                        <div class="chart-tooltip bucket-tooltip" role="status" aria-live="polite">
                            <div class="row" style="gap: 8px;">
                                <span style=format!("width: 9px; height: 9px; border-radius: 50%; background: {}; display: inline-block;", stroke_col)></span>
                                <strong style="color: var(--text-primary);">{tooltip_label}</strong>
                                {active_is_peak.then(|| view! { <span class="badge badge-neutral">"Puncak"</span> })}
                            </div>
                            <span class="text-xs muted">{stats}</span>
                        </div>
                    </div>
                }.into_any()
            }}
        </div>
    }
}

/// Grafik Batang SVG minimalis untuk frekuensi pemberian pakan / riwayat pergantian air.
#[component]
pub fn SvgBarChart(
    bars: Signal<Vec<(String, f64)>>,
    unit: &'static str,
    color: &'static str,
) -> impl IntoView {
    view! {
        {move || {
            let items = bars.get();
            if items.is_empty() {
                return view! {
                    <div class="empty-state">
                        <div class="text-sm">"Belum ada data grafik."</div>
                    </div>
                }.into_any();
            }

            let max_v = items.iter().map(|(_, v)| *v).fold(1.0_f64, f64::max);
            let count = items.len().max(1);
            let width = 560.0_f64;
            let height = 160.0_f64;
            let pad_x = 24.0_f64;
            let pad_b = 28.0_f64;
            let pad_t = 18.0_f64;
            let plot_h = height - pad_t - pad_b;
            let slot_w = (width - pad_x * 2.0) / count as f64;
            let bar_w = (slot_w * 0.56).clamp(14.0, 44.0);

            view! {
                <div class="chart-container">
                    <svg class="chart-svg" viewBox="0 0 560 160" style="min-width: 340px;">
                        {items.into_iter().enumerate().map(|(i, (lbl, val))| {
                            let h = ((val / max_v) * plot_h).max(4.0);
                            let x = pad_x + (i as f64) * slot_w + (slot_w - bar_w) * 0.5;
                            let y = pad_t + plot_h - h;
                            view! {
                                <g>
                                    <rect
                                        x=format!("{:.1}", x)
                                        y=format!("{:.1}", y)
                                        width=format!("{:.1}", bar_w)
                                        height=format!("{:.1}", h)
                                        rx="8"
                                        fill=color
                                        fill-opacity="0.78"
                                    />
                                    <text
                                        x=format!("{:.1}", x + bar_w * 0.5)
                                        y=format!("{:.1}", y - 5.0)
                                        text-anchor="middle"
                                        font-size="10.5"
                                        fill="#F4FAFF"
                                    >
                                        {format!("{:.0}{}", val, unit)}
                                    </text>
                                    <text
                                        x=format!("{:.1}", x + bar_w * 0.5)
                                        y=format!("{:.1}", height - 8.0)
                                        text-anchor="middle"
                                        font-size="10.5"
                                        fill="#9EB5C5"
                                    >
                                        {lbl}
                                    </text>
                                </g>
                            }
                        }).collect_view()}
                    </svg>
                </div>
            }.into_any()
        }}
    }
}
