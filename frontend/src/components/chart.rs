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
