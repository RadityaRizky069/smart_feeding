# AquaSense — Smart Aquarium IoT Monitoring & Control System

> **"Smart Aquarium, Smarter Living."**

**AquaSense** adalah aplikasi web full-stack berbasis **Rust** untuk memantau kondisi akuarium secara *real-time*, mengontrol pemberian pakan ikan otomatis (**Automatic Feeding**), dan mengelola pergantian air otomatis (**Automatic Water Change**) dengan *safety state machine* di backend serta desain antarmuka **Liquid Glass / Glassmorphism**.

---

## Fitur Utama

1. **Overview / Main Dashboard**
   - Visualisasi akuarium animasi SVG/CSS secara *real-time* (gelombang air dinamis mengikuti sensor ketinggian air, ikan berenang, gelembung naik, tanaman air bergoyang, sinar cahaya dari atas, serta animasi pakan jatuh & aliran pompa).
   - 6 kartu monitoring sensor: **Temperature**, **pH Level**, **Water Level**, **Water Turbidity**, **Dissolved Oxygen**, dan **Device Connectivity** (lengkap dengan label `SIMULASI` pada mode simulasi dan peringatan `USANG / STALE` bila pembaruan terputus).
   - Grafik riwayat sensor interaktif berbasis SVG dengan pilihan periode (`1 Jam`, `6 Jam`, `24 Jam`, `7 Hari`) dan *tooltip*.
   - Ringkasan status **Automatic Feeding** & **Automatic Water Change**.

2. **Monitoring Sensor Real-Time**
   - Telemetri langsung via **WebSocket (`/ws`)** dengan *auto-reconnect*.
   - Grafik historis terpisah untuk Suhu, pH, dan Ketinggian Air serta diagnostik deteksi kebocoran.

3. **Automatic Feeding System**
   - Toggle otomatisasi, tombol **Feed Now** dengan modal konfirmasi, animasi visual feeder, pilihan porsi (`kecil`, `sedang`, `besar`, `kustom`), dan proteksi *anti double-click* / `command_id` unik + cooldown + batas harian di backend Rust.
   - CRUD jadwal pakan (`tambah`, `edit`, `hapus`, `enable/disable`, pilih hari & jam).
   - Riwayat pemberian pakan & grafik konsumsi pakan.

4. **Automatic Water Change System & Safety State Machine**
   - State machine penuh di backend Rust:
     `IDLE` → `PRE_CHECK` → `DRAINING` → `FILLING` → `VERIFYING` → `COMPLETED` / `FAILED` / `STOPPED`.
   - Validasi keselamatan berlapis di backend (bukan hanya di frontend):
     - Perangkat wajib *online*, data sensor level air tersedia & segar (`< 30 detik`), bebas `sensor_error` dan bebas `leak_detected`.
     - Pompa siap, *mutual exclusion interlock* (pompa kuras dan pompa isi **tidak pernah** diizinkan aktif bersamaan), tidak sedang *feeding*.
     - Monitoring batas minimum/maksimum keselamatan secara kontinyu, *timeout* durasi maksimum, serta **Emergency Stop Process** yang langsung mematikan semua pompa.
   - Animasi visual ketinggian air turun saat `DRAINING` dan naik kembali saat `FILLING`.

5. **Schedule Management, Activity Logs, Notifications, Device Management & Settings**
   - Manajemen jadwal terpusat (tab Feeding & Water Change dengan filter hari mingguan).
   - Audit log aktivitas dari database SQLite dengan filter kategori, status, dan tanggal.
   - Pusat notifikasi *real-time* (Info / Peringatan / Kritis) + *toast notification* + *Mark as Read*.
   - Manajemen perangkat IoT dengan abstraksi **`DeviceAdapter`** untuk **Simulation Mode** dan **Hardware Mode (MQTT via `rumqttc`)**. Hardware Mode tidak dapat diaktifkan sebelum koneksi broker MQTT diuji dan diverifikasi.
   - Pengaturan lengkap (identitas akuarium, jumlah ikan, ambang batas sensor, parameter keamanan feeder & pompa, tema Dark/Light, serta Reduce Motion) yang tersimpan permanen di SQLite.

---

## Arsitektur & Teknologi

```text
Aqua/
├── Cargo.toml                 # Cargo Workspace (shared, backend, frontend)
├── Trunk.toml                 # Konfigurasi build WASM frontend Leptos -> dist/
├── index.html                 # Entry HTML untuk Trunk
├── .env.example               # Template konfigurasi lingkungan (tanpa secret di kode)
├── migrations/                # Skema SQLite (001_initial, 002_sensor_data, 003_automation)
├── public/
│   ├── styles/                # Liquid Glass CSS (main, glass, animation, responsive)
│   └── assets/                # Ikon & aset SVG
├── shared/                    # DTO, enum state machine, & event WebSocket bersama
├── backend/                   # Axum + Tokio + SQLx (SQLite) + WebSocket + rumqttc + Simulator
└── frontend/                  # Leptos 0.7 (CSR WASM) + Leptos Router + SVG Charts & Aquarium
```

- **Backend**: Rust, Axum 0.8, Tokio, Serde, SQLx 0.8 (SQLite), WebSocket, `rumqttc` (MQTT), `tracing`.
- **Frontend**: Rust + **Leptos 0.7** (CSR WASM), `leptos_router`, `gloo-net`, SVG & CSS Liquid Glass.
- **Database**: SQLite (otomatis dibuat dan dimigrasi saat server pertama kali dijalankan, lengkap dengan data demo).

---

## Prasyarat Instalasi

1. **Rust Toolchain** (`rustc` & `cargo` versi stabil terbaru) + target WASM:
   ```bash
   rustup target add wasm32-unknown-unknown
   ```
2. **Trunk** (untuk mengompilasi frontend Leptos ke WebAssembly):
   - Unduh rilis biner dari [trunk-rs/trunk](https://github.com/trunk-rs/trunk/releases) atau pasang via `cargo install trunk`.
3. **C Compiler** (untuk kompilasi SQLite/C crates):
   - Windows: Visual Studio Build Tools (MSVC) atau MinGW-w64 (WinLibs untuk toolchain `x86_64-pc-windows-gnu`).
   - Linux/macOS: `build-essential` / Xcode Command Line Tools.

---

## Cara Menjalankan Secara Lokal

### 1. Siapkan Konfigurasi Lingkungan (`.env`)

Salin `.env.example` menjadi `.env`:

```powershell
Copy-Item .env.example .env
```

> **Keamanan & Autentikasi Demo:**
> Semua endpoint yang mengubah status sistem atau mengontrol aktuator (`POST`/`PUT`/`DELETE`) dilindungi oleh autentikasi token Bearer di backend.
> Kredensial demo dikonfigurasi melalui `.env` (`AQUASENSE_DEMO_USERNAME` dan `AQUASENSE_DEMO_PASSWORD`). **Jangan menggunakan password demo di lingkungan produksi.**
> Kredensial MQTT (`MQTT_USERNAME`, `MQTT_PASSWORD`, dll.) hanya dibaca di backend dan tidak pernah dikirim ke browser.

### 2. Build Frontend Leptos (WASM)

```powershell
trunk build --release
```

Perintah ini akan menghasilkan bundel aplikasi Leptos WASM + stylesheet Liquid Glass ke folder `dist/`.

### 3. Jalankan Backend Axum (yang juga melayani Frontend & WebSocket)

```powershell
cargo run -p aquasense-backend
```

Buka browser dan kunjungi:

```text
http://127.0.0.1:8080
```

Saat dijalankan pertama kali:
- Database SQLite otomatis dibuat di `data/aquasense.db`.
- Migrasi tabel dijalankan otomatis.
- Data demo sensor 7 hari terakhir, jadwal pakan, jadwal pergantian air, notifikasi, dan akun demo langsung terisi.
- **Simulation Mode** berjalan otomatis dengan pembaruan WebSocket *real-time* setiap 2 detik.
- Klik tombol **"Masuk Kontrol"** di kanan atas (atau gunakan **"Masuk Cepat Mode Demo"**) untuk mengaktifkan tombol kontrol pakan, pergantian air, jadwal, perangkat, dan pengaturan.

---

## Daftar Endpoint API Utama

| Method | Endpoint | Keterangan | Auth |
| --- | --- | --- | --- |
| `GET` | `/api/health` | Status kesehatan server & database | Publik |
| `GET` | `/api/auth/status` | Status sesi autentikasi aktif | Publik |
| `POST` | `/api/auth/login` | Login menggunakan username & password | Publik |
| `POST` | `/api/auth/demo` | Login cepat akun demo (jika diaktifkan di `.env`) | Publik |
| `POST` | `/api/auth/logout` | Keluar & cabut token sesi | Opsional |
| `GET` | `/api/dashboard` | Ringkasan lengkap dashboard | Publik |
| `GET` | `/api/sensors/latest` | Pembacaan sensor terbaru | Publik |
| `GET` | `/api/sensors/history?period=1h\|6h\|24h\|7d` | Riwayat telemetri sensor | Publik |
| `GET` | `/api/devices` | Daftar perangkat & status publik MQTT | Publik |
| `POST` | `/api/devices/mqtt/test` | Uji koneksi broker MQTT sebelum Hardware Mode | Bearer |
| `GET` | `/api/devices/mqtt/simulator` | Status simulator perangkat virtual | Publik |
| `POST` | `/api/devices/mqtt/simulator` | Aktif/nonaktifkan simulator perangkat virtual | Bearer |
| `POST` | `/api/devices/mode` | Pindah Simulation / Hardware Mode | Bearer |
| `POST` | `/api/simulator/reset` | Reset state simulasi ke kondisi awal optimal | Bearer |
| `GET` | `/api/feeding/status` | Status feeder, kuota harian & log terbaru | Publik |
| `GET/POST` | `/api/feeding/schedules` | Daftar / tambah jadwal pakan | GET Publik / POST Bearer |
| `PUT/DELETE` | `/api/feeding/schedules/{id}` | Edit / hapus jadwal pakan | Bearer |
| `POST` | `/api/feeding/manual` | Eksekusi pemberian pakan manual (`command_id` unik) | Bearer |
| `POST` | `/api/feeding/toggle` | Aktif/nonaktifkan otomatisasi pakan | Bearer |
| `GET` | `/api/water-change/status` | Status state machine & log pergantian air | Publik |
| `GET/POST` | `/api/water-change/schedules` | Daftar / tambah jadwal pergantian air | GET Publik / POST Bearer |
| `PUT/DELETE` | `/api/water-change/schedules/{id}` | Edit / hapus jadwal pergantian air | Bearer |
| `POST` | `/api/water-change/start` | Mulai pergantian air (melalui `PRE_CHECK`) | Bearer |
| `POST` | `/api/water-change/stop` | Emergency Stop semua pompa | Bearer |
| `POST` | `/api/water-change/toggle` | Aktif/nonaktifkan pergantian air otomatis | Bearer |
| `GET` | `/api/logs?category=&status=&date=` | Filter riwayat aktivitas dari database | Publik |
| `GET` | `/api/notifications` | Daftar notifikasi & jumlah belum dibaca | Publik |
| `PUT` | `/api/notifications/{id}/read` | Tandai satu notifikasi sudah dibaca | Bearer |
| `PUT` | `/api/notifications/read-all` | Tandai semua notifikasi sudah dibaca | Bearer |
| `GET/PUT` | `/api/settings` | Baca / simpan pengaturan sistem | GET Publik / PUT Bearer |
| `GET` | `/ws` | Stream WebSocket *real-time* (`sensor_update`, `device_status`, `feeding_status`, `water_change_status`, `notification`, `system_alert`) | Publik |

---

## Kontrak Topik MQTT (Hardware Mode)

Backend membuka **satu sesi persisten** ke broker (client ID `{MQTT_CLIENT_ID}-hub`,
keep-alive 15 detik, reconnect otomatis dengan backoff 1→30 detik) lalu subscribe
topik perangkat. Pengujian koneksi dari UI memakai client ID terpisah
(`{MQTT_CLIENT_ID}-probe`) sehingga tidak mengganggu sesi utama.

Semua topik berakar pada `{MQTT_TOPIC_PREFIX}` (default `aquasense/devices`)
dengan `device_id` = `AQ-IOT-001`:

| Topik | Arah | Payload |
| --- | --- | --- |
| `…/AQ-IOT-001/cmd/feed` | backend → ESP | `{"command_id","portion_grams","timestamp"}` (QoS 1) |
| `…/AQ-IOT-001/cmd/drain_pump` | backend → ESP | `{"command_id","active":true\|false,"timestamp"}` |
| `…/AQ-IOT-001/cmd/fill_pump` | backend → ESP | `{"command_id","active":true\|false,"timestamp"}` |
| `…/AQ-IOT-001/cmd/emergency_stop` | backend → ESP | `{"stop":true,"timestamp"}` — mematikan semua pompa |
| `…/AQ-IOT-001/telemetry` | ESP → backend | Data sensor (contoh di bawah) |
| `…/AQ-IOT-001/status` | ESP → backend | `online` / `offline` (teks polos atau JSON), idealnya via **LWT retain** |
| `…/AQ-IOT-001/ack` | ESP → backend | Konfirmasi perintah berdasarkan `command_id` |

### Contoh payload `telemetry`

```json
{
  "device_id": "AQ-IOT-001",
  "temperature": 27.4,
  "ph": 7.2,
  "water_level": 86.5,
  "turbidity": 11.1,
  "dissolved_oxygen": 6.4,
  "leak_detected": false,
  "sensor_error": false,
  "drain_pump_active": false,
  "fill_pump_active": false
}
```

- **Wajib**: `temperature` (−20…80), `ph` (0…14), `water_level` (0…100).
- **Opsional**: `turbidity` (0…4000), `dissolved_oxygen` (0…30), `leak_detected`,
  `sensor_error`, serta status pompa — status pompa hanya ditimpa bila field-nya dikirim.
- Pesan dengan nilai di luar rentang, JSON rusak, atau `device_id` asing
  **ditolak** (diabaikan + log warning), bukan diproses sebagian.

### Contoh payload `ack`

```json
{
  "command_id": "0f0f…uuid",
  "accepted": true,
  "message": "servo berputar 90°",
  "drain_pump_active": false,
  "fill_pump_active": true
}
```

- `command_id` wajib agar bisa dicocokkan dengan perintah yang sedang menunggu.
- Alias yang diterima: `commandId`, `ok`/`success` (pengganti `accepted`),
  `reason` (pengganti `message`).
- Backend menunggu ack maksimal `MQTT_ACK_TIMEOUT_MS` (default **3000 ms**);
  set `0` untuk mode tanpa konfirmasi. Ack penolakan (`accepted:false`) memicu
  notifikasi kritis + activity log **"Perintah Ditolak Perangkat"**.

### Aturan status online/offline

Perangkat dianggap **online** (gerbang otomasi + badge UI) hanya bila terpenuhi
sekaligus: sesi hub ke broker aktif, broker terverifikasi, telemetri terakhir
berumur ≤ **30 detik**, dan topik `status` tidak menyatakan `offline`.
Perubahan `devices.connection_status` disinkronkan oleh loop watchdog tiap
5 detik dan dibarengi notifikasi saat perangkat tersambung/terputus.
Bila `connection_status` ≠ `online`, seluruh perintah aktuator ditolak oleh
lapisan keselamatan backend.

---

## Pemeriksaan & Pengujian

```powershell
# Periksa kompilasi seluruh workspace (shared, backend, frontend)
cargo check --workspace

# Jalankan unit test safety logic, autentikasi, database, dan simulator
cargo test --workspace

# Format kode Rust
cargo fmt --all
```

---

## Kontrak MQTT untuk Perangkat Fisik (ESP32)

Backend membuka **satu sesi persisten** ke broker dan otomatis menyambung ulang (backoff 1s → 30s). Semua topik memakai prefix `MQTT_TOPIC_PREFIX` (default `aquasense/devices`) dan device ID tetap `AQ-IOT-001`.

### Topik

| Arah | Topik | Keterangan |
| --- | --- | --- |
| Backend → perangkat | `aquasense/devices/AQ-IOT-001/cmd/feed` | Perintah pakan (QoS 1) |
| Backend → perangkat | `aquasense/devices/AQ-IOT-001/cmd/drain_pump` | Pompa kuras on/off |
| Backend → perangkat | `aquasense/devices/AQ-IOT-001/cmd/fill_pump` | Pompa isi on/off |
| Backend → perangkat | `aquasense/devices/AQ-IOT-001/cmd/emergency_stop` | Matikan semua aktuator |
| Perangkat → backend | `aquasense/devices/AQ-IOT-001/telemetry` | Pembacaan sensor, kirim tiap **2 detik** |
| Perangkat → backend | `aquasense/devices/AQ-IOT-001/status` | `{"online":true/false}` — pakai sebagai **LWT** saat putus |
| Perangkat → backend | `aquasense/devices/AQ-IOT-001/ack` | Konfirmasi hasil perintah |

### Payload perintah (diterima perangkat)

```jsonc
// cmd/feed
{ "command_id": "uuid", "portion_grams": 3.5, "timestamp": "2026-12-14T05:30:00+00:00" }

// cmd/drain_pump dan cmd/fill_pump
{ "command_id": "uuid", "active": true, "timestamp": "2026-12-14T05:30:00+00:00" }

// cmd/emergency_stop
{ "stop": true, "timestamp": "2026-12-14T05:30:00+00:00" }
```

### Payload telemetry (dikirim perangkat)

`recorded_at` dari perangkat **diabaikan** — backend selalu memakai waktu server agar pemeriksaan kesegaran data konsisten.

```jsonc
{
  "device_id": "AQ-IOT-001",        // opsional; nilai lain akan ditolak
  "temperature": 27.4,              // wajib, -20..80 °C
  "ph": 7.2,                        // wajib, 0..14
  "water_level": 86.5,              // wajib, 0..100 %
  "turbidity": 11.1,                // opsional, 0..4000 NTU
  "dissolved_oxygen": 7.5,          // opsional, 0..30 mg/L
  "leak_detected": false,           // opsional, default false
  "sensor_error": false,            // opsional, default false
  "drain_pump_active": false,       // opsional; JANGAN dikirim bila tidak dipantau
  "fill_pump_active": false         // opsional; JANGAN dikirim bila tidak dipantau
}
```

Nilai di luar rentang akan **ditolak** dan dicatat sebagai peringatan — dashboard lalu menganggap data usang dan otomasi diblokir (gagal ke arah aman).

### Payload ack (dikirim perangkat)

```jsonc
{ "command_id": "uuid", "action": "feed", "accepted": true,  "message": "pakan terdispenser" }
{ "command_id": "uuid", "action": "feed", "accepted": false, "message": "servo macet" }
```

Alias yang diterima: `commandId`, `ok`/`success` menggantikan `accepted`, `reason` menggantikan `message`.

### Aturan main

- **Client ID perangkat harus berbeda** dari `MQTT_CLIENT_ID` backend (`aquasense-hub-01`). Backend memakai `aquasense-hub-01-hub` (sesi utama) dan `aquasense-hub-01-probe` (uji koneksi).
- Interval telemetry **≤ 30 detik** (`MAX_SENSOR_FRESHNESS_SECS`). Lebih dari itu water change selalu gagal di `PRE_CHECK` dengan alasan sensor usang.
- Perangkat **wajib** mempublikasikan ack; timeout tunggu default **3000 ms** (`MQTT_ACK_TIMEOUT_MS`, set `0` untuk menonaktifkan). Bila tidak ada ack, perintah dianggap gagal.
- Interlock backend menolak `fill_pump` selama `drain_pump` aktif dan sebaliknya. Firmware tetap wajib menerapkan interlock yang sama secara lokal.
- Mode simulasi **tidak** membutuhkan broker. Hardware Mode hanya bisa diaktifkan setelah **Uji Koneksi MQTT** berhasil.

### Simulator Perangkat Virtual (uji Hardware Mode tanpa ESP32)

Backend dapat menjalankan **perangkat tiruan** yang benar-benar lewat broker — bukan
jalur khusus — sehingga seluruh rantai `backend → broker → perangkat → ack → backend`
bisa diuji tanpa perangkat keras. Simulator memakai client ID `{MQTT_CLIENT_ID}-device`
(berbeda dari sesi hub `-hub` dan probe `-probe`), subscribe `{prefix}/{device}/cmd/#`,
mempublikasikan `telemetry` tiap 2 detik, `status` sebagai birth message **dan** LWT,
serta `ack` untuk setiap perintah.

Aturan yang diterapkan firmware tiruan (semua ditolak dengan `accepted:false`):

- `feed` — `portion_grams` wajib ada dan berada di rentang `0.5–50 g`; feeder masih
  berjalan → porsi berikutnya ditolak.
- `drain_pump` / `fill_pump` — interlock saling menolak, `fill_pump` juga ditolak saat
  `leak_detected` atau level air `≥ 98%`.
- `emergency_stop` — mematikan semua aktuator.
- aksi yang tidak dikenal — ditolak, tidak dieksekusi.

**Mengaktifkan:**

```powershell
# Lewat environment (ikut nyala setiap boot)
# .env -> MQTT_DEVICE_SIM_ENABLED=true

# Lewat API (tersimpan di database, dipulihkan saat boot berikutnya)
curl -X POST http://127.0.0.1:8080/api/devices/mqtt/simulator `
     -H "Authorization: Bearer <token>" -H "Content-Type: application/json" `
     -d '{\"enabled\":true}'
```

`GET /api/devices/mqtt/simulator` mengembalikan `enabled` (preferensi tersimpan),
`running` (sesi MQTT hidup), status pompa, level air, dan waktu telemetri terakhir.

> Simulator **nonaktif secara default** agar tidak berebut device ID dengan ESP32
> sungguhan. Jangan mengaktifkannya bersamaan dengan perangkat fisik yang memakai
> topik `AQ-IOT-001` yang sama.

---

## Catatan Keselamatan Perangkat Keras

> Simulasi pada aplikasi ini dirancang untuk demonstrasi, pengujian antarmuka, dan verifikasi alur logika perangkat lunak. **Jangan pernah menganggap Simulation Mode sebagai bukti keamanan perangkat fisik.** Sebelum menghubungkan ke akuarium sungguhan melalui Hardware Mode (MQTT), wajib melakukan kalibrasi sensor level air, uji sensor kebocoran, verifikasi interlock relay pompa drain/fill, serta batas keselamatan fisik.
