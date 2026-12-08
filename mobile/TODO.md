# TODO — AquaSense Mobile (Fase 3 → lanjutan)

> **Status:** Fase 0–3 selesai dikerjakan & ter-push ke `origin/valdi` (terakhir `adff0d6`).
> Kualitas hijau: `dart format` ✓ · `flutter analyze` 0 issue ✓ · `flutter test` ✓ · APK debug terpasang.
> Tersisa: **verifikasi UI tertunda** + polish. Terakhir diperbarui: 8 Des 2026.

---

## 🔬 Verifikasi UI tertunda

Semua fitur di bawah sudah ada kodenya dan sebagian terbukti render, tetapi alur
ujung-ke-ujungnya belum selesai dites di emulator (terhenti karena emulator
bermasalah — lihat [Catatan teknis](#-catatan-tes-di-emulator)).

### 1. CRUD jadwal pakan — ujung-ke-ujung
- [ ] **Simpan jadwal baru:** Kontrol → tombol **Jadwal** → **+ Tambah Jadwal Pakan**
      → langsung tap **Simpan Jadwal** (default sudah valid: "Jadwal Baru", 08:30,
      Sedang, 3,5 g, semua hari) → baris `08:30 Jadwal Baru` muncul di daftar +
      snackbar "Jadwal berhasil disimpan."
- [ ] **Nonaktifkan:** menu ⋮ → Nonaktifkan → badge berubah `Aktif` → `Off` (PUT `enabled=false`)
- [ ] **Ubah:** menu ⋮ → Ubah → form terbuka **prefilled** (sudah terbukti) → ubah label
      → Simpan → daftar & label ikut berubah
- [ ] **Hapus:** menu ⋮ → Hapus → dialog konfirmasi "Hapus jadwal?" → item hilang (DELETE)
- [ ] Validasi form: gram di luar 0,5–50 / label kosong → error merah muncul, sheet tidak tertutup

### 2. Tab Ganti Air (jadwal)
- [ ] Tap segmented **Ganti Air** → daftar jadwal air (label `Ganti X% → target Y%`)
- [ ] Tambah/ubah/hapus jadwal air (form: Target pergantian 5–50%, Target level 55–95%)

### 3. Filter hari (halaman Jadwal)
- [ ] Tap pil `Sen` → hanya jadwal yang memuat hari Sen; tap lagi → kembali "Semua"

### 4. Filter kategori log (Riwayat)
- [ ] Pil `Pakan` → daftar hanya log `category=feeding` (cek via `GET /api/logs?category=feeding`)
- [ ] Pil lain (Ganti Air/Sensor/Perangkat/Sistem) + kembali ke `Semua`

### 5. Edit Base URL (Pengaturan)
- [ ] Tap baris **Base URL** (ikon pensil) → dialog terbuka
- [ ] URL invalid (`abc`, tanpa skema) → error merah, tidak tersimpan
- [ ] Simpan URL berbeda → snackbar "Base URL disimpan. Menyambung ulang…" →
      badge **LANGSUNG** hilang lalu muncul lagi (WS reconnect) + data refetch
- [ ] Simpan URL **sama** → tidak ada invalidasi/reconnect (early return)
- [ ] **Persist:** restart app → base URL tetap nilai terakhir (SharedPreferences `aq_base_url`)
- [ ] Kembalikan ke `http://10.0.2.2:8081` setelah selesai tes

### 6. Notifikasi — sisa
- [ ] Ketuk **item individual** (unread) → jadi pudar + badge berkurang (PUT `/{id}/read`)
- [ ] Event WS `notification` saat halaman terbuka (sekarang hanya sinkron saat fetch selesai;
      pertimbangkan `ref.invalidate(notificationsProvider)` di listener event — belum diimplementasi)

---

## 🧹 Polish / fitur lanjutan (opsional)

- [ ] **Bundle font Geist / Geist Mono** — saat ini theme set `fontFamily: 'Geist'` tapi
      tidak ada asetnya (silent fallback ke default). Tambahkan di `pubspec.yaml` + `assets/fonts/`.
- [ ] **Toggle dark/light** — backend `PUT /api/settings` punya field `theme` & `reduce_motion`
      (lihat `shared/src/models.rs` → `AppSettings`); web punya pengaturannya.
- [ ] Tarik-muat-ulang + tap lonceng saat unread = 0 (buka halaman notifikasi tetap bisa ✓).
- [ ] Halaman Notifikasi: auto-refresh saat event WS `notification` diterima (lihat butir 6 di atas).
- [ ] **AI Health Score — TIDAK dikerjakan** (tidak ada di backend; hanya ada di rencana web).
- [ ] Mode "HP fisik": panduan singkat (edit Base URL ke IP LAN PC + firewall rule inbound 8081).

---

## ⚠️ Catatan tes di emulator

- **JANGAN pakai `adb shell input keyevent 4` (back sistem).** Di emulator API35 + Flutter
  ini back sistem tampaknya langsung menutup activity (ke home), bukan pop route Flutter.
  Untuk navigasi: pakai **tombol back di AppBar** atau tombol X di sheet (Flutter-level).
- `uiautomator dump` mengembalikan **kosong** untuk widget Flutter di emulator ini —
  cari target ketuk lewat screenshot + piksel (konversi: gambar tampil900×2000 → real ×1,2).
- Screenshot: `adb shell screencap -p /sdcard/x.png` lalu `adb pull` —
  **jangan** `adb exec-out screencap -p > file.png` lewat PowerShell (PNG korup; lewat `cmd /c` aman).
- Anomali pernah terjadi: layar menampilkan home screen padahal
  `dumpsys window`/`dumpsys activity` menyatakan activity kita fokus/resumed.
  Jika terjadi: `adb shell am start -S -n com.aquasense.aquasense_mobile/.MainActivity`
  dan tunggu **±20 detik** (cold start di emulator ini lambat).
- Emulator hanya punya `toybox` (ada `nc`, **tidak ada `curl`**). Cek backend dari emulator:
  `printf 'GET /api/health HTTP/1.0\r\n\r\n' | toybox nc -w 3 10.0.2.2 8081`
- Logcat buffer cepat penuh → baris `flutter`/`[auth]` bisa ter-evict dalam hitungan menit;
  ambil log segera setelah reproduksi.

---

## 📦 Perintah cepat (lingkungan ini)

```powershell
# PATH sesi baru (belum tentu ter-load)
$env:Path = 'C:\Projekan\flutter\bin;C:\Projekan\Android\platform-tools;' + $env:Path

# Backend (cwd = root repo, agar .env kebaca; port 8081, host 0.0.0.0)
.\target\debug\aquasense-backend.exe

# Emulator
C:\Projekan\Android\emulator\emulator.exe -avd myvault_api35

# Quality gates (cwd = mobile/)
dart format lib
flutter analyze
flutter test

# Build + install
flutter build apk --debug
adb -s emulator-5554 install -r build\app\outputs\flutter-apk\app-debug.apk
adb -s emulator-5554 shell am start -n com.aquasense.aquasense_mobile/.MainActivity

# Login demo (atau tombol "Masuk sebagai Demo" di app)
# POST http://10.0.2.2:8081/api/auth/demo  {"username":"admin","password":"aquasense-demo-2026"}
```

**Konvensi:** commit kecil berbahasa Indonesia (`feat(mobile): …`), state Riverpod,
akses jaringan hanya lewat `core/network`, model memakai `fromJson` manual (tanpa codegen),
tampilkan `label` (bukan `wire`) untuk teks status.
