# Arsip sensor AquaSense

Backend membuat `aquasense.db` otomatis di folder ini saat dijalankan dari direktori utama proyek. ThingSpeak tetap menjadi sumber data utama. Data lokal tidak pernah dikirim kembali ke channel atau dipakai untuk mengaktifkan servo.

- Saat pertama kali berjalan, backend mengambil maksimal 8.000 entri terbaru dan menyimpan pembacaan valid. Baris khusus perintah servo dilewati.
- Backend memeriksa sampel terbaru setiap 20 detik sesuai pengaturan. Saat mulai dan setiap dua menit, backend mengejar data yang terlewat sejak sinkronisasi terakhir. Proses ini memakai rentang maksimal satu hari per permintaan.
- `sensor_readings` menyimpan enam nilai sensor, waktu UTC dan sudut servo jika tersedia. Kombinasi `channel_id` dan `thingspeak_entry_id` mencegah duplikasi. `sync_state` menyimpan batas waktu sinkronisasi per channel.
- Saat koneksi putus, dashboard dapat membaca sampel terakhir dan grafik dari SQLite. Waktu yang ditampilkan tetap waktu pengukuran aslinya.
- Jika perlu mengimpor periode yang lebih lama, gunakan rute `POST /api/thingspeak/sync` yang dijelaskan di README utama. Untuk sinkronisasi biasa tanpa menjalankan server dan jadwal pakan, jalankan `cargo run -p aquasense-backend -- --sync-only` dari folder utama.

Untuk melihat data dengan DB Browser for SQLite, buka `aquasense.db` lalu pilih **Browse Data** dan **sensor_readings_wib**. Contoh kueri untuk 20 sampel terakhir dalam WIB

```sql
SELECT thingspeak_entry_id, waktu_wib, temperature, tds, turbidity,
       water_level, soil_moisture, weight
FROM sensor_readings_wib
WHERE channel_id = 3627656
ORDER BY recorded_at DESC
LIMIT 20;
```

File `.db`, `-wal` dan `-shm` bersifat lokal dan dikecualikan dari Git. Jangan menghapus file pendamping saat server aktif. Untuk membuat cadangan saat server berjalan gunakan fitur backup SQLite.
