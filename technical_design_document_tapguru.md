# Technical Design Document: TapGuru

**Versi:** 1.0  
**Tanggal:** 9 Desember 2026  
**Status:** Draft / Ready for Implementation  
**Target Sistem:** Aplikasi Absensi Sekolah Dasar (Web Portal & Mobile App)

---

## 1. System Overview & Architecture

**TapGuru** adalah sistem manajemen kehadiran guru yang memisahkan pengalaman operasional antara **Mobile App** (khusus guru) dan **Web Portal** (khusus Operator, Kepala Sekolah, dan Admin), dihubungkan oleh satu **Rust Backend API** terpusat.

### 1.1 High-Level Architecture

```text
+-----------------------------------+       +--------------------------------------+
|   Mobile App (Flutter)            |       |   Web Portal (SvelteKit 3)           |
|   UI: material_3_expressive       |       |   UI: KTibow/m3-svelte + Aurora      |
|   Role: GURU                      |       |   Role: OPERATOR, KEPSEK, ADMIN      |
|   - Check-in / Check-out (GPS)    |       |   - Realtime Monitoring (SSE)        |
|   - Attendance Logs               |       |   - Recap & Export (XLSX / PDF)      |
|   - Leave Requests (Cuti/Izin/Skt)|       |   - User Management & Approvals      |
|   - Notif Inbox & GitHub Updater  |       |   - Broadcast Notif & School Data |
+-----------------+-----------------+       +------------------+-------------------+
                  | HTTPS (REST JSON)                          | HTTPS (REST JSON + SSE)
                  v                                            v
+----------------------------------------------------------------------------------+
|                 Reverse Proxy / TLS Termination (Nginx / Caddy)                  |
+-----------------------------------------+----------------------------------------+
                                          | HTTP (:8080)
                                          v
+----------------------------------------------------------------------------------+
|             Docker Container: tapguru-app (Single Image FE + BE)                 |
|                                                                                  |
|  +----------------------------------------------------------------------------+  |
|  |       Backend Service (Rust - Axum + Tokio | Vertical Slice) [:8080]       |  |
|  |  +-------------+  +-------------+  +-------------+  +-------------------+  |  |
|  |  | auth        |  | attendance  |  | school_     |  | monitoring &      |  |  |
|  |  | (OIDC/Argon)|  | & leaves    |  | settings    |  | recap (SSE/Export)|  |  |
|  |  +-------------+  +-------------+  +-------------+  +-------------------+  |  |
|  |  /api/v1/*  ---> Handled locally     | /* ---> Internal Proxy to Bun SSR   |  |
|  +--+------------------------------------+---------------------------------+--+  |
|                                                                            |     |
|                                                                            v     |
|  +----------------------------------------------------------------------------+  |
|  |   Web Frontend SSR Runtime (Bun + SvelteKit 3 / svelte-adapter-bun) [:3000]|  |
|  +----------------------------------------------------------------------------+  |
+-------------------+---------------------------------------------+----------------+
                    | SeaORM (Postgres Pool)                      | S3 API
                    v                                             v
     +------------------------------+              +-----------------------------+
     |   PostgreSQL 16+             |              |   Object Storage            |
     |   (Primary Relational DB)    |              |   (MinIO / Cloudflare R2)   |
     +------------------------------+              +-----------------------------+
```

### 1.2 Backend Architecture: Vertical Slice Architecture (VSA)

Backend Rust disusun menggunakan **Vertical Slice Architecture**, di mana kode diorganisasi berdasarkan **fitur/use-case bisnis** (`features/*`), bukan lapisan teknis horizontal (`controllers`, `services`, `repositories`).

*   **Self-Contained Feature Slices:** Setiap fitur (misal `auth`, `attendance`, `school_settings`, `leaves`, `monitoring`, `recap`, `users`, `notifications`) berada dalam modulnya sendiri yang berisi Axum route/handler, request/response DTO, validasi input, aturan bisnis, serta kueri SeaORM spesifik untuk fitur tersebut.
*   **Low Coupling, High Cohesion:** Perubahan pada satu fitur (misal penambahan kolom data sekolah di `school_settings`) terisolasi di dalam slice tersebut tanpa menyentuh lapisan abstraksi repository global.
*   **Thin Shared Kernel (`shared/` & `db/`):** Hanya komponen lintas-fitur yang diletakkan di shared layer:
    *   `db/`: SeaORM generated `entities/` (representasi tabel & relasi) dan `migration/` (`sea-orm-migration`).
    *   `shared/`: `AppState` (`DatabaseConnection`, `broadcast::Sender`, S3 client, konfigurasi), middleware/extractor RBAC (`RequireRole`, `CurrentUser`), `AppError`, serta utilitas umum (`geo`, `timezone`, `audit`).

---

## 2. Tech Stack & Key Dependencies

### 2.1 Backend (Rust)
*   **Runtime & Web Framework:** `tokio`, `axum` (0.8+), `tower-http` (CORS, tracing, compression, request limits).
*   **Architecture Pattern:** Vertical Slice Architecture (`features/*` berbasis use-case + `shared/` kernel).
*   **Database & ORM:** `sea-orm` (async ORM berbasis `sqlx-postgres` + `runtime-tokio-rustls` untuk `Entity`, `ActiveModel`, dan type-safe query builder) serta `sea-orm-migration` (versioned schema migrations & seeding).
*   **Auth & Security:** `jsonwebtoken`, `argon2`, `reqwest` (verifikasi Google JWKS), `uuid` (v7 untuk sortable ID).
*   **Validation:** `validator` atau validasi eksplisit per slice DTO.
*   **Time & Timezone:** `chrono`, `chrono-tz` (penanganan zona waktu sekolah, misal `Asia/Jakarta`).
*   **Realtime & Push:** `tokio::sync::broadcast` (single-instance) atau Redis Pub/Sub (multi-instance) + `axum::response::sse`, serta **FCM HTTP v1 API** (`reqwest` + Google Service Account OAuth2) untuk push notification ke perangkat mobile.
*   **Export Laporan:** `rust_xlsxwriter` (Excel `.xlsx`), `typst` / `genpdf` / `printpdf` (PDF resmi sekolah dengan kop data sekolah).
*   **Storage:** `aws-sdk-s3` atau `object_store` untuk lampiran surat izin/sakit dan logo sekolah.

### 2.2 Web Frontend (SvelteKit 3)
*   **Runtime & Adapter:** `Bun` (1.x) sebagai package manager, bundler, dan runtime SSR produksi via `svelte-adapter-bun`.
*   **Framework:** SvelteKit 3 (Svelte 5 runes `$state`, `$derived`, `$effect`).
*   **UI Library:** `KTibow/m3-svelte` (Material Design 3 components, dynamic color tokens, elevation, typography).
*   **Visual & Motion Design:** Ambient **Aurora Mesh Background** berbasis M3 dynamic color tokens (`primary`, `secondary`, `tertiary` containers) serta interaktivitas menggunakan **`svelte/animate`** (`flip`), **`svelte/transition`** (`fly`, `fade`, `scale`, `slide`), dan **`svelte/motion`** (`Spring`, `Tween`).
*   **State & Data Fetching:** Native `fetch` via SvelteKit `load` functions + `EventSource` untuk SSE realtime monitoring.
*   **Validation:** `zod` / `valibot`.

### 2.3 Mobile App (Flutter)
*   **Framework:** Flutter (Dart 3+).
*   **UI Library:** `material_3_expressive` (Material 3 Expressive widgets, motion, dan theming).
*   **Auth:** `google_sign_in`, `flutter_secure_storage`.
*   **Location & Security:** `geolocator`, `safe_device` / pengecekan `Position.isMocked`.
*   **Networking & State:** `dio` (dengan interceptor refresh token), `riverpod` atau `bloc`.
*   **Media:** `image_picker`, `file_picker` (untuk upload surat dokter/izin).
*   **Notifications:** `firebase_core`, `firebase_messaging` (FCM push), `flutter_local_notifications` (foreground notification banner & deep-link routing).
*   **Update & In-App Updater:** `package_info_plus` (cek versi terpasang), `dio` (fetch GitHub Releases API & download `.apk` dengan progress), `path_provider`, `crypto` (verifikasi SHA-256), `open_filex` / Android `FileProvider` (`REQUEST_INSTALL_PACKAGES`) untuk install APK langsung di dalam aplikasi, serta `url_launcher` sebagai fallback link GitHub Release.

---

## 3. Role-Based Access Control (RBAC)

Otorisasi ditegakkan di backend melalui Axum middleware/extractor `RequireRole`.

| Resource / Action | `GURU` | `OPERATOR` | `KEPALA_SEKOLAH` | `ADMIN` |
| :--- | :---: | :---: | :---: | :---: |
| Mobile: Check-in / Check-out | Allow | Deny* | Deny* | Deny* |
| Mobile: Own Attendance Logs | Allow | Deny* | Deny* | Deny* |
| Mobile: Create & View Own Leaves | Allow | Deny* | Deny* | Deny* |
| Web: Realtime Monitoring (SSE) | Deny | Allow | Allow | Allow |
| Web: Recap & Export (XLSX/PDF) | Deny | Allow | Allow | Allow |
| Web: CRUD Users (`role = GURU`) | Deny | Allow | Deny | Allow |
| Web: CRUD Users (All Roles) | Deny | Deny | Deny | Allow |
| Web: Approve/Reject Leave Requests | Deny | Read-Only | Allow | Allow |
| Web: Send Broadcast Notification | Deny | Allow | Allow | Allow |
| Web: Manage School Profile & Data | Deny | Allow | Read-Only | Allow |
| Web: Manage Work Hours & Holidays | Deny | Allow | Read-Only | Allow |
| Web: Toggle Lock Location & Geofence | Deny | Configurable** | Read-Only | Allow |
| Web: View Audit Logs | Deny | Deny | Deny | Allow |
| Mobile: View School Profile | Allow | Allow* | Allow* | Allow* |
| Mobile: View Notifications & In-App Update | Allow | Allow* | Allow* | Allow* |

*\*Flag opsional `can_attend: bool` pada tabel `users` dapat diaktifkan jika Operator/Kepsek juga wajib absen di mobile.*  
*\*\*Hak Operator mengubah geofence dapat dikontrol via flag konfigurasi sistem.*

---

## 4. Authentication & Google OIDC SSO (`@guru.sd.belajar.id`)

### 4.1 Alur Auto-Provisioning (JIT) SSO
1.  Flutter memanggil Google Sign-In SDK dan memperoleh `id_token`.
2.  Flutter mengirim `POST /api/v1/auth/sso/google` dengan payload `{ "id_token": "..." }`.
3.  Backend Rust mengambil Google JWKS (di-cache di memori) dan memverifikasi:
    *   Signature RSA valid & `aud` cocok dengan Google Client ID aplikasi.
    *   `exp` belum kedaluwarsa.
    *   `email_verified == true`.
    *   `email` berakhiran `@guru.sd.belajar.id` (case-insensitive).
    *   Klaim `hd` (hosted domain) cocok dengan domain `belajar.id` yang diizinkan.
4.  **Resolusi User (Transactional):**
    *   Cari user berdasarkan `google_sub`. Jika ada, lanjut ke langkah 5.
    *   Jika tidak ada, cari berdasarkan `email`.
        *   **Jika ditemukan (sudah didaftarkan Operator):** Update `google_sub = sub`, `auth_provider = 'GOOGLE_SSO'`.
        *   **Jika tidak ditemukan:** `INSERT` user baru dengan `role = 'GURU'`, `is_active = true`, `google_sub = sub`, `full_name = name`, `email = email`.
5.  Cek `is_active == true`. Jika `false`, kembalikan `403 ACCOUNT_INACTIVE`.
6.  Terbitkan **Access Token (JWT, TTL 15 menit)** dan **Refresh Token (opaque random 64-byte, TTL 30 hari, disimpan hash SHA-256 di DB)**.

### 4.2 Login Web (Email & Password)
*   Digunakan oleh `ADMIN`, `OPERATOR`, dan `KEPALA_SEKOLAH`.
*   Password di-hash menggunakan **Argon2id**.
*   Token untuk Web dikirim melalui cookie `HttpOnly; Secure; SameSite=Lax` untuk mitigasi XSS.

---

## 5. Database Schema (PostgreSQL & SeaORM Migrations)

Skema dikelola melalui **`sea-orm-migration`** dan dipetakan menjadi SeaORM `Entity` / `ActiveModel` (`sea-orm-cli generate entity`). Row awal `school_settings` (`id = 1`) dibuat otomatis melalui *seed migration*.

```sql
-- Enums
CREATE TYPE user_role AS ENUM ('GURU', 'OPERATOR', 'KEPALA_SEKOLAH', 'ADMIN');
CREATE TYPE auth_provider AS ENUM ('LOCAL', 'GOOGLE_SSO');
CREATE TYPE attendance_status AS ENUM ('HADIR', 'TERLAMBAT', 'IZIN', 'SAKIT', 'CUTI', 'ALPHA');
CREATE TYPE leave_type AS ENUM ('CUTI', 'IZIN', 'SAKIT');
CREATE TYPE leave_status AS ENUM ('PENDING', 'APPROVED', 'REJECTED');
CREATE TYPE notification_type AS ENUM ('LEAVE_REVIEW', 'BROADCAST', 'SYSTEM');

-- 1. Users
CREATE TABLE users (
    id UUID PRIMARY KEY,
    nip VARCHAR(30) UNIQUE,
    full_name VARCHAR(150) NOT NULL,
    email VARCHAR(255) NOT NULL UNIQUE,
    password_hash TEXT,
    google_sub VARCHAR(255) UNIQUE,
    auth_provider auth_provider NOT NULL DEFAULT 'GOOGLE_SSO',
    role user_role NOT NULL DEFAULT 'GURU',
    can_attend BOOLEAN NOT NULL DEFAULT TRUE,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_by UUID REFERENCES users(id),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_users_role_active ON users(role, is_active);

-- 2. School Settings (Singleton Row id = 1)
CREATE TABLE school_settings (
    id SMALLINT PRIMARY KEY DEFAULT 1 CHECK (id = 1),
    -- Identitas & Data Sekolah
    school_name VARCHAR(200) NOT NULL,
    npsn VARCHAR(20),
    accreditation VARCHAR(10),
    address TEXT NOT NULL DEFAULT '',
    city VARCHAR(100) NOT NULL DEFAULT '',
    province VARCHAR(100) NOT NULL DEFAULT '',
    postal_code VARCHAR(10),
    phone VARCHAR(30),
    email VARCHAR(255),
    website VARCHAR(255),
    principal_name VARCHAR(150),
    principal_nip VARCHAR(30),
    logo_key TEXT,
    -- Konfigurasi Geofence & Jam Kerja
    latitude DOUBLE PRECISION NOT NULL,
    longitude DOUBLE PRECISION NOT NULL,
    radius_meters INTEGER NOT NULL DEFAULT 100 CHECK (radius_meters > 0),
    geofence_enabled BOOLEAN NOT NULL DEFAULT TRUE,
    check_in_start TIME NOT NULL DEFAULT '06:00:00',
    check_in_deadline TIME NOT NULL DEFAULT '07:15:00',
    check_out_start TIME NOT NULL DEFAULT '14:00:00',
    timezone VARCHAR(64) NOT NULL DEFAULT 'Asia/Jakarta',
    updated_by UUID REFERENCES users(id),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 3. Attendances
CREATE TABLE attendances (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id),
    attendance_date DATE NOT NULL,
    check_in_at TIMESTAMPTZ,
    check_out_at TIMESTAMPTZ,
    check_in_lat DOUBLE PRECISION,
    check_in_lng DOUBLE PRECISION,
    check_in_distance_m DOUBLE PRECISION,
    check_out_lat DOUBLE PRECISION,
    check_out_lng DOUBLE PRECISION,
    check_out_distance_m DOUBLE PRECISION,
    status attendance_status NOT NULL,
    late_minutes INTEGER NOT NULL DEFAULT 0,
    geofence_bypassed BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT uq_user_attendance_date UNIQUE (user_id, attendance_date)
);
CREATE INDEX idx_attendances_date_status ON attendances(attendance_date, status);
CREATE INDEX idx_attendances_user_date ON attendances(user_id, attendance_date DESC);

-- 4. Leave Requests
CREATE TABLE leave_requests (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id),
    leave_type leave_type NOT NULL,
    start_date DATE NOT NULL,
    end_date DATE NOT NULL CHECK (end_date >= start_date),
    reason TEXT NOT NULL,
    attachment_key TEXT,
    status leave_status NOT NULL DEFAULT 'PENDING',
    reviewed_by UUID REFERENCES users(id),
    review_note TEXT,
    reviewed_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_leaves_user_dates ON leave_requests(user_id, start_date, end_date);
CREATE INDEX idx_leaves_status ON leave_requests(status);

-- 5. Holidays
CREATE TABLE holidays (
    id UUID PRIMARY KEY,
    holiday_date DATE NOT NULL UNIQUE,
    description VARCHAR(200) NOT NULL,
    created_by UUID REFERENCES users(id),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 6. Refresh Tokens
CREATE TABLE refresh_tokens (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    token_hash VARCHAR(64) NOT NULL UNIQUE,
    device_info VARCHAR(255),
    expires_at TIMESTAMPTZ NOT NULL,
    revoked_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_refresh_tokens_user ON refresh_tokens(user_id);

-- 7. Audit Logs
CREATE TABLE audit_logs (
    id UUID PRIMARY KEY,
    actor_id UUID REFERENCES users(id),
    action VARCHAR(100) NOT NULL,
    target_type VARCHAR(50),
    target_id UUID,
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_audit_logs_created_at ON audit_logs(created_at DESC);

-- 8. Device Tokens (FCM Push Notification)
CREATE TABLE device_tokens (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    fcm_token TEXT NOT NULL UNIQUE,
    platform VARCHAR(20) NOT NULL, -- 'ANDROID' | 'IOS'
    device_name VARCHAR(150),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_device_tokens_user ON device_tokens(user_id);

-- 9. Notifications (In-App Inbox & History)
CREATE TABLE notifications (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    notif_type notification_type NOT NULL,
    title VARCHAR(200) NOT NULL,
    body TEXT NOT NULL,
    data JSONB NOT NULL DEFAULT '{}'::jsonb, -- misal {"leave_id": "...", "status": "APPROVED"}
    is_read BOOLEAN NOT NULL DEFAULT FALSE,
    read_at TIMESTAMPTZ,
    created_by UUID REFERENCES users(id),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_notifications_user_unread ON notifications(user_id, is_read, created_at DESC);
```

---

## 6. Core Technical Flows

### 6.1 Geofencing & Lock Location Validation
Seluruh validasi lokasi dan waktu dilakukan di **Backend Rust**.

1.  Ambil konfigurasi `school_settings`.
2.  Konversi `Utc::now()` ke `school_settings.timezone` untuk menentukan `attendance_date` dan waktu lokal saat ini.
3.  Jika `geofence_enabled == true`:
    *   Tolak jika `is_mock_location == true` (`403 MOCK_LOCATION_DETECTED`).
    *   Tolak jika `accuracy_meters > 100.0` (`400 LOW_GPS_ACCURACY`).
    *   Hitung jarak $d$ antara koordinat guru $(\phi_1, \lambda_1)$ dan sekolah $(\phi_2, \lambda_2)$ menggunakan rumus **Haversine** dengan radius bumi $R = 6\,371\,000\text{ m}$:
        $$a = \sin^2\left(\frac{\Delta\phi}{2}\right) + \cos(\phi_1)\cos(\phi_2)\sin^2\left(\frac{\Delta\lambda}{2}\right)$$
        $$d = 2R \cdot \operatorname{atan2}\left(\sqrt{a}, \sqrt{1 - a}\right)$$
    *   Jika $d > \text{radius\_meters}$, tolak dengan `400 OUT_OF_RANGE` beserta nilai jarak aktual.
4.  Jika `geofence_enabled == false`:
    *   Lewati pengecekan radius. Set `geofence_bypassed = true`.
5.  Hitung keterlambatan: jika waktu check-in lokal melebihi `check_in_deadline`, set `status = 'TERLAMBAT'` dan `late_minutes = diff_minutes`, selain itu `status = 'HADIR'`.
6.  Simpan ke `attendances`, lalu broadcast event ke SSE channel.

### 6.2 Realtime Monitoring (SSE)
*   Backend menyimpan `tokio::sync::broadcast::Sender<AttendanceEvent>` di `AppState`.
*   Endpoint `GET /api/v1/realtime/attendance` mengembalikan `Sse<impl Stream<Item = Result<Event, Infallible>>>` dengan `KeepAlive` setiap 15 detik.
*   Payload event JSON:
    ```json
    {
      "event_type": "CHECK_IN",
      "user_id": "0193...",
      "full_name": "Budi Santoso, S.Pd",
      "status": "HADIR",
      "timestamp": "2026-12-09T06:55:12+07:00",
      "late_minutes": 0,
      "geofence_bypassed": false
    }
    ```
*   Di SvelteKit, saat `EventSource` terputus dan tersambung ulang, klien otomatis melakukan *re-fetch* `GET /api/v1/web/monitoring/today` agar state KPI dan tabel tetap sinkron.

### 6.3 Recap & Export Engine
*   Kueri recap dijalankan melalui SeaORM `FromQueryResult` dengan `Statement::from_sql_and_values` menggunakan PostgreSQL CTE `generate_series(start_date, end_date, '1 day')` untuk membangkitkan kalender kerja efektif:
    *   Kecualikan akhir pekan (`EXTRACT(ISODOW FROM d) IN (6, 7)`) dan tanggal yang ada di tabel `holidays`.
    *   `LEFT JOIN` dengan `attendances` berdasarkan `(user_id, d)`.
    *   `LEFT JOIN` dengan `leave_requests` dimana `status = 'APPROVED'` dan `d BETWEEN start_date AND end_date`.
    *   Prioritas status harian: `attendances.status` $\rightarrow$ `leave_requests.leave_type` $\rightarrow$ `'ALPHA'` (jika tanggal sudah lewat).
*   Export `.xlsx` dibuat di memori menggunakan `rust_xlsxwriter` (2 sheet: `Ringkasan` dan `Detail Harian`) dan dikirim dengan header `Content-Disposition: attachment`.
*   Export `.pdf` dan header `.xlsx` otomatis mengambil data sekolah dari `school_settings` (`school_name`, `npsn`, `address`, `city`, `logo_key`, `principal_name`, `principal_nip`) untuk menyusun **Kop Surat Sekolah** dan **Blok Tanda Tangan Kepala Sekolah**.

### 6.4 Manajemen Data & Pengaturan Sekolah (`school_settings`)
*   Slice `features/school_settings` mengelola singleton configuration (`id = 1`) yang dikelompokkan menjadi tiga sub-domain operasional:
    1.  **Data & Profil Sekolah:** Nama sekolah, NPSN, akreditasi, alamat lengkap, kota/kabupaten, provinsi, kode pos, kontak (telepon, email, website), nama & NIP Kepala Sekolah, serta upload logo sekolah.
    2.  **Geofence & Lock Location:** Koordinat titik sekolah (`latitude`, `longitude`), `radius_meters`, dan toggle `geofence_enabled`.
    3.  **Jam Kerja & Kalender Libur:** `check_in_start`, `check_in_deadline`, `check_out_start`, `timezone`, serta manajemen tabel `holidays`.
*   Setiap pembaruan pada `school_settings` dilakukan melalui SeaORM `ActiveModel` dalam transaksi bersama pencatatan ke `audit_logs` (menyimpan *before/after snapshot* pada kolom `metadata` JSONB).
*   Upload logo sekolah divalidasi (MIME type PNG/JPEG via *magic bytes*, maks 2 MB) dan disimpan ke Object Storage; jika sudah ada `logo_key` sebelumnya, file lama dihapus secara asinkron.

### 6.5 Web UI: Aurora Background & Interaktivitas Svelte Animate
*   **Aurora Ambient Background (`AuroraBackground.svelte`):**
    *   Latar belakang halaman (`login/` dan `(app)/+layout.svelte`) menggunakan lapisan *multi-blob radial gradient* lembut (*aurora mesh*) yang mengadopsi token warna Material Design 3 (`--m3-scheme-primary-container`, `--m3-scheme-secondary-container`, `--m3-scheme-tertiary-container`) sehingga harmonis di mode terang maupun gelap.
    *   Animasi drift aurora dijalankan murni via properti GPU-composited (`transform: translate3d(...) scale(...)` dan `opacity`) dengan *blur* lembut dan overlay permukaan semi-transparan (`surface` / `backdrop-filter: blur(...)`) pada M3 Cards agar keterbacaan teks tetap memenuhi kontras WCAG.
    *   Menghormati preferensi aksesibilitas `@media (prefers-reduced-motion: reduce)` dengan membekukan animasi latar secara otomatis.
*   **Svelte Animate & Motion (`svelte/animate`, `svelte/transition`, `svelte/motion`):**
    *   **List Reordering (`animate:flip`):** Diterapkan pada daftar kehadiran realtime (`monitoring/`) ketika baris guru berpindah urutan/status akibat event SSE baru, daftar antrean persetujuan cuti (`leaves/`), serta manajemen hari libur (`settings/`).
    *   **Micro-transitions (`transition:fly` / `fade` / `scale` / `slide`):** Memberi umpan balik visual saat baris absensi baru masuk dari SSE, perpindahan tab pengaturan sekolah, pembukaan modal review cuti, dan status *geofence badge*.
    *   **Physics-based Motion (`Spring` / `Tween` dari `svelte/motion`):** Menganimasikan perubahan angka KPI harian (*Hadir*, *Terlambat*, *Izin/Cuti*, *Alpha*) secara mulus saat data SSE diterima, serta respons halus pada elemen interaktif kartu dan progress bar kehadiran.

### 6.6 Mobile Feature Update & In-App Updater (GitHub Releases)
*   **Sumber Rilis:** Mobile app mengecek pembaruan ke **GitHub Releases API** (`GET https://api.github.com/repos/<owner>/<repo>/releases/latest`) atau melalui endpoint komplementer `GET /api/v1/mobile/app-version` (untuk kebijakan `min_supported_version` / *force update* serta URL halaman rilis GitHub resmi).
*   **Deteksi Versi:** Membandingkan `tag_name` rilis terbaru (misal `v1.2.0`) terhadap versi terpasang (`PackageInfo.version` + `buildNumber` dari `package_info_plus`).
*   **Alur In-App Updater (Android):**
    1.  Jika versi baru tersedia, tampilkan M3 Expressive bottom sheet / dialog dengan *release notes* (`body` markdown dari GitHub Release) dan tombol **Update Sekarang** (atau mode wajib jika versi saat ini `< min_supported_version`).
    2.  Aplikasi mencari asset `.apk` pada `assets[].browser_download_url` dan mengunduhnya menggunakan `dio` ke direktori cache lokal dengan indikator progres unduhan secara *real-time*.
    3.  Setelah unduhan selesai, verifikasi integritas file (ukuran & hash SHA-256 dari aset checksum / `digest` GitHub Release bila tersedia).
    4.  Picu instalasi APK langsung dari dalam aplikasi menggunakan `open_filex` / Android `FileProvider` (`Intent.ACTION_VIEW`, dengan izin `REQUEST_INSTALL_PACKAGES` di `AndroidManifest.xml`).
    5.  Menyediakan tombol fallback **"Buka di GitHub Releases"** (`url_launcher` ke `html_url`) bila pengguna/OS memblokir instalasi langsung (termasuk pada platform iOS).

### 6.7 Notification Engine (Leave Approval & Frontend Broadcast)
*   **Hybrid Delivery (Database Inbox + FCM Push):** Setiap notifikasi selalu disimpan ke tabel `notifications` terlebih dahulu agar riwayat tetap tersedia di Mobile App meskipun perangkat sedang offline, lalu dikirim secara asinkron ke **FCM HTTP v1 API** berdasarkan `device_tokens` aktif milik penerima.
*   **Notifikasi Approval Cuti/Izin/Sakit (Otomatis):**
    *   Saat `KEPALA_SEKOLAH` atau `ADMIN` menyetujui/menolak pengajuan melalui `PATCH /api/v1/web/leaves/{id}/review`, slice `leaves` menerbitkan event internal ke slice `notifications`.
    *   Sistem membuat record `notifications` (`notif_type = 'LEAVE_REVIEW'`, `data = { "leave_id": ..., "status": "APPROVED" | "REJECTED" }`) dengan pesan status + `review_note` dari peninjau, lalu mengirim push FCM ke perangkat guru terkait.
    *   Saat guru menekan notifikasi di HP, aplikasi melakukan *deep-link* langsung ke detail pengajuan pada tab **Leaves**.
*   **Broadcast Notifikasi dari Web Frontend (`OPERATOR`, `KEPALA_SEKOLAH`, `ADMIN`):**
    *   Dari Web Portal (halaman **Notifications / Pengumuman**), pengguna berwenang dapat menyusun pesan (`title`, `body`) dan memilih target (`ALL_GURU` atau `SELECTED_USERS`).
    *   Backend endpoint `POST /api/v1/web/notifications/broadcast` memasukkan record batch ke `notifications` (`notif_type = 'BROADCAST'`), mencatat aksi ke `audit_logs`, dan menjalankan pengiriman multicast FCM di background task (`tokio::spawn`).

---

## 7. API Specification

Prefix: `/api/v1`

### 7.1 Health & Auth
*   `GET /health` — Readiness & Docker `HEALTHCHECK` (verifikasi koneksi PostgreSQL via SeaORM `db.ping()`).
*   `POST /auth/sso/google` — Body: `{ id_token }` $\rightarrow$ Returns `{ access_token, refresh_token, user }`.
*   `POST /auth/login` — Body: `{ email, password }` $\rightarrow$ Sets HttpOnly cookies / returns tokens.
*   `POST /auth/refresh` — Rotasi token.
*   `POST /auth/logout` — Revoke refresh token.

### 7.2 Mobile (`role = GURU` atau `can_attend = true`)
*   `GET /mobile/app-version` — Kebijakan versi minimum (`min_supported_version`) & link GitHub Releases repo resmi (pelengkap cek langsung ke GitHub Releases API).
*   `GET /mobile/school` — Profil ringkas sekolah (`school_name`, `npsn`, `address`, `logo_url`, jam kerja, `timezone`).
*   `GET /mobile/attendance/today` — Status absen hari ini + `{ geofence_enabled, school_lat, school_lng, radius_meters }`.
*   `POST /mobile/attendance/check-in` — Body: `{ latitude, longitude, accuracy_meters, is_mock_location }`.
*   `POST /mobile/attendance/check-out` — Body: `{ latitude, longitude, accuracy_meters, is_mock_location }`.
*   `GET /mobile/attendance/logs?month=12&year=2026` — Summary & list kehadiran bulanan.
*   `POST /mobile/leaves` — `multipart/form-data` (`leave_type`, `start_date`, `end_date`, `reason`, `attachment`).
*   `GET /mobile/leaves` — Daftar pengajuan milik sendiri.
*   `POST /mobile/devices/token` — Registrasi/update FCM token perangkat `{ fcm_token, platform, device_name }`.
*   `GET /mobile/notifications?unread_only=false` — Daftar notifikasi milik sendiri (approval cuti/izin/sakit & broadcast) + `unread_count`.
*   `PATCH /mobile/notifications/{id}/read` | `PATCH /mobile/notifications/read-all` — Tandai notifikasi telah dibaca.

### 7.3 Web (`OPERATOR`, `KEPALA_SEKOLAH`, `ADMIN`)
*   `GET /realtime/attendance` — SSE stream.
*   `GET /web/monitoring/today` — KPI summary + list kehadiran hari ini + status `geofence_enabled`.
*   `GET /web/recap?start_date=...&end_date=...&user_id=...` — Data tabel recap.
*   `GET /web/recap/export?format=xlsx|pdf&start_date=...&end_date=...` — Unduh file laporan.
*   `GET /web/users` | `POST /web/users` | `PATCH /web/users/{id}` — Manajemen akun (Operator dibatasi hanya `role = GURU`).
*   `GET /web/leaves?status=PENDING` — Daftar pengajuan cuti/izin/sakit.
*   `PATCH /web/leaves/{id}/review` — Body: `{ status: "APPROVED" | "REJECTED", review_note }` (`KEPALA_SEKOLAH`, `ADMIN`) + memicu notifikasi `LEAVE_REVIEW` ke guru.
*   `POST /web/notifications/broadcast` — Kirim broadcast notifikasi dari Web Portal (`title`, `body`, `target_scope: "ALL_GURU" | "SELECTED_USERS"`, `user_ids?`).
*   `GET /web/notifications/history` — Riwayat broadcast notifikasi yang dikirim ke guru.
*   `GET /web/settings` — Mengambil seluruh konfigurasi & data sekolah (`profile`, `geofence`, `schedule`).
*   `PUT /web/settings/school` — Update data profil & identitas sekolah (`school_name`, `npsn`, `accreditation`, `address`, `city`, `province`, `postal_code`, `phone`, `email`, `website`, `principal_name`, `principal_nip`).
*   `POST /web/settings/school/logo` — Upload/ganti logo sekolah (`multipart/form-data`, PNG/JPEG, maks 2 MB).
*   `PUT /web/settings/geofence` — Konfigurasi koordinat, `radius_meters`, dan toggle `geofence_enabled` (Lock Location).
*   `PUT /web/settings/schedule` — Konfigurasi jam kerja (`check_in_start`, `check_in_deadline`, `check_out_start`) dan `timezone`.
*   `GET /web/holidays` | `POST /web/holidays` | `DELETE /web/holidays/{id}` — Manajemen hari libur.

### 7.4 Standard Error Response
```json
{
  "error": {
    "code": "OUT_OF_RANGE",
    "message": "Anda berada di luar radius lokasi sekolah (jarak: 245m, maks: 100m).",
    "details": {
      "distance_meters": 245.4,
      "max_radius_meters": 100
    }
  }
}
```

---

## 8. Project Structure (Backend, Web & Mobile)

### 8.1 Backend Service (Rust - Vertical Slice Architecture + SeaORM)
```text
backend/
├── migration/                       # sea-orm-migration (DDL & seed school_settings)
│   └── src/
│       ├── lib.rs
│       └── m20261209_000001_init_schema.rs
└── src/
    ├── main.rs                      # Bootstrap Tokio, DB pool, router assembly
    ├── config.rs                    # Env & app configuration
    ├── db/
    │   └── entities/                # SeaORM generated Entity & Model structs
    ├── shared/
    │   ├── state.rs                 # AppState (DatabaseConnection, SSE tx, S3, JWKS cache)
    │   ├── auth.rs                  # JWT claims, CurrentUser, RequireRole extractor
    │   ├── error.rs                 # AppError -> Standard Error JSON response
    │   ├── geo.rs                   # Haversine distance calculator
    │   ├── storage.rs               # S3/R2 upload & validation helper
    │   └── audit.rs                 # Audit log writer helper (SeaORM ActiveModel)
    └── features/                    # Vertical Slices (handler + DTO + logic + SeaORM query)
        ├── auth/                    # Google OIDC SSO, login, refresh, logout
        ├── attendance/              # Check-in, check-out, today, monthly logs
        ├── leaves/                  # Submit leave, list leaves, review approval
        ├── monitoring/              # Realtime SSE stream & today KPI summary
        ├── recap/                   # CTE recap query & XLSX/PDF export (+ kop sekolah)
        ├── users/                   # User CRUD & role management
        ├── notifications/           # FCM token, inbox, leave review trigger & web broadcast
        │   ├── mod.rs               # Sub-router (/mobile/notifications/*, /web/notifications/*)
        │   ├── fcm_sender.rs        # Client FCM HTTP v1 API
        │   ├── broadcast.rs         # Broadcast dari Web Frontend ke target guru
        │   └── inbox.rs             # List, unread count, & mark-as-read
        └── school_settings/         # Profil/data sekolah, logo, geofence, schedule, holidays
            ├── mod.rs               # Sub-router (/web/settings/*, /web/holidays/*, /mobile/school)
            ├── get_settings.rs      # Query profil, geofence, schedule
            ├── update_school.rs     # Update data sekolah + upload logo
            ├── update_geofence.rs   # Update koordinat & Lock Location
            ├── update_schedule.rs   # Update jam kerja & timezone
            └── holidays.rs          # CRUD hari libur
```

### 8.2 Web Portal (SvelteKit 3 + `KTibow/m3-svelte`)
```text
src/
├── lib/
│   ├── api/           # Typed API client & SSE wrapper
│   ├── components/    # AuroraBackground, M3 Cards (glass surface), DataTable, GeofenceBadge, LeaveDialog
│   ├── motion/        # Preset svelte/animate (flip), svelte/transition, & Spring KPI helpers
│   └── stores/        # Realtime monitoring state (Svelte 5 runes)
├── routes/
│   ├── +layout.svelte         # Global M3 theme tokens & prefers-reduced-motion handling
│   ├── login/                 # Halaman login dengan AuroraBackground & transisi form
│   ├── (app)/
│   │   ├── +layout.svelte     # AuroraBackground + M3 NavigationRail / Drawer (+ identitas sekolah)
│   │   ├── monitoring/        # Realtime dashboard (Spring KPI counter + animate:flip list SSE)
│   │   ├── recap/             # Filter recap & tombol export XLSX/PDF
│   │   ├── leaves/            # Persetujuan cuti/izin/sakit (animate:flip + slide/fly modal)
│   │   ├── notifications/     # Form broadcast notifikasi ke guru & riwayat broadcast
│   │   ├── users/             # Manajemen akun
│   │   └── settings/          # Tab interaktif: Data Sekolah & Logo, Geofence & Map Picker, Jam Kerja, Hari Libur
```

### 8.3 Mobile App (Flutter + `material_3_expressive`)
```text
lib/
├── core/
│   ├── network/       # Dio client + JWT refresh interceptor
│   ├── location/      # Geolocator service + mock detection
│   ├── notifications/ # FCM setup, local notifications banner & deep-link router
│   └── theme/         # Material 3 Expressive ThemeData
├── features/
│   ├── auth/          # Google Sign-In (@guru.sd.belajar.id)
│   ├── attendance/    # Tab 1: Check-in/Check-out + indikator jarak
│   ├── logs/          # Tab 2: Riwayat kehadiran bulanan
│   ├── leaves/        # Tab 3: Form & status pengajuan cuti/izin/sakit
│   ├── notifications/ # Notification Inbox (ACC cuti/izin/sakit & broadcast) + badge
│   └── updater/       # GitHub Releases version checker, APK downloader & in-app installer
└── main.dart          # Bottom NavigationBar (3 tab eksklusif) + app update/FCM listeners
```

---

## 9. Deployment & Containerization (Docker Single-Image)

Seluruh Web Portal (**SvelteKit 3 + Bun**) dan Backend API (**Rust Axum + SeaORM**) dikemas menjadi **1 Docker image (`tapguru-app`)** untuk menyederhanakan deployment dan menjaga komunikasi FE–BE pada satu *origin*.

### 9.1 Single-Image Runtime Architecture (`FE Bun + BE Rust`)
*   **Dual-Process Container:** Di dalam 1 container berjalan dua proses ringan yang dikelola oleh `docker/entrypoint.sh` (dengan `tini` sebagai PID 1 dan forwarding sinyal `SIGTERM`/`SIGINT` untuk *graceful shutdown*):
    1.  **Frontend SSR (`bun`):** Menjalankan output build `svelte-adapter-bun` (`bun run /app/fe/index.js`) pada loopback `127.0.0.1:3000`.
    2.  **Backend API & Gateway (`tapguru-backend`):** Binary Rust Axum mendengarkan port publik container `:8080`.
*   **Single-Origin Internal Routing:**
    *   Request ke `/api/v1/*` (REST API & SSE `/realtime/attendance`) ditangani langsung oleh Axum.
    *   Request lainnya (`/*`, halaman web & asset SvelteKit) diteruskan oleh Axum reverse-proxy internal ke `http://127.0.0.1:3000`.
    *   Karena browser mengakses FE dan `/api/v1/*` melalui origin yang sama (`:8080`), cookie `HttpOnly; SameSite=Lax` dan `EventSource` SSE bekerja tanpa hambatan CORS.
    *   Selama SSR, SvelteKit `load` functions memanggil API backend melalui loopback `http://127.0.0.1:8080/api/v1/*`.
*   **Database Migration on Startup:** `tapguru-backend` dapat menjalankan `sea-orm-migration` (`Migrator::up`) secara otomatis sebelum bind port `:8080` (atau dikontrol via flag env `RUN_MIGRATIONS=true`).

### 9.2 Multi-Stage `Dockerfile` Blueprint
```dockerfile
# Stage 1: Build Frontend (SvelteKit 3 + Bun)
FROM oven/bun:1-alpine AS fe-builder
WORKDIR /app/frontend
COPY frontend/package.json frontend/bun.lock ./
RUN bun install --frozen-lockfile
COPY frontend/ ./
RUN bun run build

# Stage 2: Build Backend (Rust + cargo-chef cache)
FROM lukemathwalker/cargo-chef:latest-rust-1-bookworm AS chef
WORKDIR /app/backend

FROM chef AS planner
COPY backend/ ./
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS be-builder
COPY --from=planner /app/backend/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json
COPY backend/ ./
RUN cargo build --release --bin tapguru-backend

# Stage 3: Final Single Runtime Image (Bun + Rust Binary)
FROM oven/bun:1-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends tini ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --create-home appuser

WORKDIR /app
COPY --from=be-builder /app/backend/target/release/tapguru-backend /app/tapguru-backend
COPY --from=fe-builder /app/frontend/build /app/fe
COPY docker/entrypoint.sh /app/entrypoint.sh
RUN chmod +x /app/entrypoint.sh && chown -R appuser:appuser /app

USER appuser
EXPOSE 8080
ENV PORT=8080 FE_HOST=127.0.0.1 FE_PORT=3000 FE_INTERNAL_URL=http://127.0.0.1:3000
HEALTHCHECK --interval=30s --timeout=5s --start-period=15s --retries=3 \
    CMD curl -fsS http://127.0.0.1:8080/api/v1/health || exit 1

ENTRYPOINT ["/usr/bin/tini", "--", "/app/entrypoint.sh"]
```

### 9.3 Struktur Deployment & `docker-compose.yml`
```text
tap-guru/
├── Dockerfile                 # Multi-stage single image (FE Bun + BE Rust)
├── docker-compose.yml         # Stack: app, postgres, minio, caddy (opsional)
├── docker/
│   └── entrypoint.sh          # Start bun FE (:3000) & tapguru-backend (:8080) + signal trap
├── backend/                   # Rust Vertical Slice + SeaORM
└── frontend/                  # SvelteKit 3 + Bun (svelte-adapter-bun)
```

*   **Service `app`:** Menggunakan image `tapguru-app`, expose port `8080`, `depends_on: postgres (healthy), minio`, dengan environment `DATABASE_URL`, `JWT_SECRET`, `GOOGLE_CLIENT_ID`, `FCM_PROJECT_ID`, `FCM_SERVICE_ACCOUNT_JSON`, `GITHUB_RELEASES_REPO`, `S3_ENDPOINT`, `S3_BUCKET`, `S3_ACCESS_KEY`, `S3_SECRET_KEY`, dan `RUN_MIGRATIONS=true`.
*   **Service `postgres`:** `postgres:16-alpine` dengan named volume untuk persistensi data absensi & konfigurasi sekolah.
*   **Service `minio`:** Object Storage S3-compatible untuk lampiran izin/sakit & logo sekolah (dapat diganti endpoint Cloudflare R2 di produksi).
*   **Service `caddy` (opsional):** Reverse proxy eksternal untuk HTTPS/TLS otomatis menuju `app:8080`.

---

## 10. Security & Operational Checklist

1.  **Audit Trail:** Setiap perubahan pada `school_settings` (data sekolah, geofence, jam kerja), pembuatan/penonaktifan user, persetujuan cuti, dan pengiriman broadcast notifikasi wajib menulis record ke `audit_logs`.
2.  **Rate Limiting:** Terapkan rate limit per IP/user pada endpoint `/auth/*`, `/mobile/attendance/*`, dan `/web/notifications/broadcast` untuk mencegah brute-force dan spam.
3.  **File Upload Validation:** Validasi MIME type berdasarkan *magic bytes* sebelum menyimpan ke Object Storage: lampiran surat izin/sakit (JPEG, PNG, PDF; maks 5 MB) dan logo sekolah (JPEG, PNG; maks 2 MB).
4.  **Idempotency:** Constraint `UNIQUE (user_id, attendance_date)` melindungi dari *double check-in* saat jaringan mobile tidak stabil.
5.  **In-App Updater Integrity:** Pastikan Flutter In-App Updater hanya mengunduh APK dari domain resmi rilis GitHub (`github.com` / `objects.githubusercontent.com`) melalui HTTPS dan memverifikasi digest SHA-256 sebelum memicu installer Android.
6.  **Backup:** Jadwalkan `pg_dump` harian terenkripsi untuk PostgreSQL dan versioning untuk bucket Object Storage.