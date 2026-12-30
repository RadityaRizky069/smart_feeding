# AquaSense · ESP32 dan ThingSpeak

Dashboard Leptos WASM dan aplikasi Flutter menggunakan REST dan WebSocket dari backend Rust. Hanya backend yang mengakses API ThingSpeak untuk membaca sensor dan mengirim sudut servo.

## Persiapan

Gunakan Rust stabil, target `wasm32-unknown-unknown`, dan Trunk. Siapkan `.env` bila belum ada.

```powershell
rustup target add wasm32-unknown-unknown
cargo install trunk
if (-not (Test-Path .env)) { Copy-Item .env.example .env }
```

## Menjalankan di Windows

Setelah konfigurasi ThingSpeak di `.env` terisi, klik dua kali **Jalankan-AquaSense.bat** di folder utama. Proses pertama membutuhkan internet untuk mengunduh dependensi. Browser akan terbuka saat server dan halaman web siap. Biarkan jendela terminal terbuka selama memakai AquaSense. Tekan **Ctrl+C** untuk menghentikannya. Klik dua kali lagi saat server sudah berjalan untuk membuka kembali dashboard.

## ThingSpeak dan ESP32

1. Isi `THINGSPEAK_CHANNEL_ID` dan `THINGSPEAK_READ_API_KEY` di `.env` pada direktori utama. Untuk pakan, tambahkan `THINGSPEAK_WRITE_API_KEY` dari channel yang sama. Biarkan `THINGSPEAK_TIMEZONE=Asia/Jakarta` dan `THINGSPEAK_POLL_INTERVAL_SECS=20`. Jangan masukkan kunci ke aset publik, Flutter, atau WASM.
2. Jalankan `trunk build` lalu `cargo run -p aquasense-backend` dari direktori utama. Buka [AquaSense lokal](http://127.0.0.1:8080). Aplikasi mobile menggunakan URL backend AquaSense yang dapat dijangkau dari ponsel. Sebelum membuka akses jaringan, ganti kredensial demo dan nonaktifkan login demo.
3. ThingSpeak aktif sejak backend dimulai. Cek status di **Devices** pada web atau **Settings** pada aplikasi. Jadwal pakan awal kosong dan pemberian otomatis nonaktif sampai dikonfigurasi. Tombol pakan mengirim perintah fisik, termasuk saat memakai login cepat.
4. ESP32 perlu mengunggah suhu dan level air bersama dalam satu entri. Backend memeriksa entri terbaru segera setelah mode aktif lalu setiap 20 detik. Setelah 60 detik tanpa sampel valid, perangkat dianggap offline dan pakan diblokir. Mode ini tidak mengendalikan pompa.

| Field | Nilai |
| --- | --- |
| 1 | Suhu air (°C) |
| 2 | TDS (ppm) |
| 3 | Turbidity (%) |
| 4 | Level air (%) |
| 5 | Soil Moisture (%) |
| 6 | Berat (g) |
| 7 | Sudut servo (0–180°) |

**Pakan manual dan terjadwal** menggunakan satu perintah 90° untuk setiap porsi. Berat dalam formulir merupakan target. Kalibrasi dan penutupan kembali servo dilakukan firmware. ESP32 perlu membaca entri perintah field 7, menyimpan ID terakhir yang diproses, dan mengabaikan entri lama atau duplikat. Hindari mengirim ulang field 7 sebagai bagian setiap unggahan sensor. Entri khusus perintah tidak menggantikan telemetri di dashboard. Konfirmasi backend berarti ThingSpeak menerima perintah, tanpa konfirmasi mekanis dari servo.

Batas penulisan 15 detik berlaku pada channel yang juga dipakai ESP32. Backend memberi jeda minimal 16 detik antarpengiriman, tetap menerapkan cooldown aplikasi yang lebih lama, dan mengembalikan HTTP 429 jika ThingSpeak merespons `0`. Tidak ada pengiriman ulang otomatis dari adapter.

### Riwayat dan CSV

Gunakan header `Authorization: Bearer <token-sesi-AquaSense>` untuk kedua rute. Parameter `start` dan `end` memakai tanggal atau waktu WIB, misalnya `2026-12-22` atau `2026-12-22T08:30:00`. Tanggal tanpa jam mencakup satu hari penuh.

| Metode | Rute | Hasil |
| --- | --- | --- |
| POST | `/api/thingspeak/sync?start=2026-12-22&end=2026-12-23` | Menyalin pembacaan valid ke SQLite tanpa mengaktifkan aktuator. Nilai `saved` menunjukkan jumlah baris baru. |
| GET | `/api/thingspeak/feeds.csv?start=2026-12-22&end=2026-12-23` | Mengunduh CSV dari channel melalui backend |

Batas tiap permintaan adalah 8.000 entri. Jika respons sinkronisasi memuat `at_limit: true`, ulangi dengan rentang waktu yang lebih pendek. Waktu API menggunakan UTC dan grafik menggunakan WIB. Grafik tujuh hari mengambil data per hari lalu merangkum hingga 48 titik.

## Penyimpanan dan sesi

- ThingSpeak tetap menjadi sumber utama. Backend menyimpan salinan pembacaan sensor ke [database_local/aquasense.db](database_local/README.md) dengan SQLite. Jalankan backend dari direktori utama. Tidak perlu memasang server database.
- Dashboard dan Monitoring web menampilkan enam grafik sekaligus. **48 Terakhir** menampilkan hingga 48 sampel valid, termasuk ketika ESP32 sedang offline. Sumbu horizontal mengikuti urutan sampel. Pilih **Live 10 Menit** untuk melihat jeda antarunggahan sesuai waktu WIB.
- Grafik langsung menambahkan sampel WebSocket tanpa menunggu pemuatan ulang riwayat. Pada **Live 10 Menit** sumbu waktu bergeser setiap 5 detik. Saat WebSocket terputus atau terlambat, aplikasi memeriksa sampel terakhir melalui `/api/sensors/latest` setiap 10 detik. Jika nomor entri berubah tetapi garis tetap datar, nilai sensor yang dikirim sama. Jika waktu pembacaan tidak berubah selama lebih dari 60 detik, periksa unggahan ESP32 ke ThingSpeak dan log backend.
- Pengaturan, tata letak, jadwal dan pengaman pakan tersimpan pada `data/preferences-<channel>.json`. File dibuat saat perubahan pertama. File ini tidak memuat telemetri atau kunci API.
- Akun kontrol menggunakan `AQUASENSE_DEMO_USERNAME` dan `AQUASENSE_DEMO_PASSWORD` di `.env`. Atur `AQUASENSE_DEMO_AUTH_ENABLED=false` untuk menonaktifkan masuk cepat. Sesi, log aktivitas dan notifikasi berada di RAM dan direset ketika server dimulai ulang.
- Gunakan satu proses backend per channel. Pada timeout, perintah bisa sudah diterima sehingga jatah pakan tetap dicadangkan. Periksa kondisi fisik sebelum mengirim lagi.

## Daftar Endpoint API Utama

| Method | Endpoint | Keterangan | Auth |
| --- | --- | --- | --- |
| `GET` | `/api/health` | Status backend ThingSpeak | Publik |
| `GET` | `/api/auth/status` | Status sesi autentikasi aktif | Publik |
| `POST` | `/api/auth/login` | Login menggunakan username & password | Publik |
| `POST` | `/api/auth/demo` | Login cepat akun demo (jika diaktifkan di `.env`) | Publik |
| `POST` | `/api/auth/logout` | Keluar & cabut token sesi | Opsional |
| `GET` | `/api/dashboard` | Ringkasan lengkap dashboard | Publik |
| `GET` | `/api/sensors/latest` | Pembacaan sensor terbaru | Publik |
| `GET` | `/api/sensors/history?period=recent\|10m\|1h\|6h\|24h\|7d` | Riwayat telemetri sensor | Publik |
| `GET` | `/api/devices` | Perangkat, channel ThingSpeak dan interval polling | Publik |
| `GET` | `/api/feeding/status` | Status feeder, kuota harian & log terbaru | Publik |
| `GET/POST` | `/api/feeding/schedules` | Daftar / tambah jadwal pakan | GET Publik / POST Bearer |
| `PUT/DELETE` | `/api/feeding/schedules/{id}` | Edit / hapus jadwal pakan | Bearer |
| `POST` | `/api/feeding/manual` | Eksekusi pemberian pakan manual (`command_id` unik) | Bearer |
| `POST` | `/api/feeding/toggle` | Aktif/nonaktifkan otomatisasi pakan | Bearer |
| `GET` | `/api/logs?category=&status=&date=` | Filter riwayat aktivitas sejak server mulai | Publik |
| `GET` | `/api/notifications` | Daftar notifikasi & jumlah belum dibaca | Publik |
| `PUT` | `/api/notifications/{id}/read` | Tandai satu notifikasi sudah dibaca | Bearer |
| `PUT` | `/api/notifications/read-all` | Tandai semua notifikasi sudah dibaca | Bearer |
| `GET/PUT` | `/api/settings` | Baca / simpan pengaturan sistem | GET Publik / PUT Bearer |
| `GET` | `/ws` | Stream WebSocket *real-time* (`sensor_update`, `device_status`, `feeding_status`, `notification`, `system_alert`) | Publik |

## Pengujian

```powershell
cargo test -p aquasense-backend
cargo build -p aquasense-frontend --target wasm32-unknown-unknown
Set-Location mobile
flutter test
```

Pengujian backend menggunakan server HTTP lokal dan tidak mengirim perintah ke channel fisik.
