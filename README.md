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

## Catatan Keselamatan Perangkat Keras

> Simulasi pada aplikasi ini dirancang untuk demonstrasi, pengujian antarmuka, dan verifikasi alur logika perangkat lunak. **Jangan pernah menganggap Simulation Mode sebagai bukti keamanan perangkat fisik.** Sebelum menghubungkan ke akuarium sungguhan melalui Hardware Mode (MQTT), wajib melakukan kalibrasi sensor level air, uji sensor kebocoran, verifikasi interlock relay pompa drain/fill, serta batas keselamatan fisik.
