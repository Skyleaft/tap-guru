use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        let statements = [
            "CREATE TYPE user_role AS ENUM ('GURU', 'OPERATOR', 'KEPALA_SEKOLAH', 'ADMIN')",
            "CREATE TYPE auth_provider AS ENUM ('LOCAL', 'GOOGLE_SSO')",
            "CREATE TYPE attendance_status AS ENUM ('HADIR', 'TERLAMBAT', 'IZIN', 'SAKIT', 'CUTI', 'ALPHA')",
            "CREATE TYPE leave_type AS ENUM ('CUTI', 'IZIN', 'SAKIT')",
            "CREATE TYPE leave_status AS ENUM ('PENDING', 'APPROVED', 'REJECTED')",
            "CREATE TYPE notification_type AS ENUM ('LEAVE_REVIEW', 'BROADCAST', 'SYSTEM')",
            r#"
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
            )
            "#,
            "CREATE INDEX idx_users_role_active ON users(role, is_active)",
            r#"
            CREATE TABLE school_settings (
                id SMALLINT PRIMARY KEY DEFAULT 1 CHECK (id = 1),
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
            )
            "#,
            r#"
            INSERT INTO school_settings (
                id, school_name, npsn, accreditation, address, city, province, postal_code,
                phone, email, website, principal_name, principal_nip,
                latitude, longitude, radius_meters, geofence_enabled,
                check_in_start, check_in_deadline, check_out_start, timezone
            ) VALUES (
                1, 'SD Negeri 01 Contoh', '10101010', 'A',
                'Jl. Pendidikan No. 1', 'Jakarta Pusat', 'DKI Jakarta', '10110',
                '(021) 555-0101', 'info@sdn01contoh.sch.id', 'https://sdn01contoh.sch.id',
                'Drs. Ahmad Hidayat, M.Pd', '196801011990031001',
                -6.200000, 106.816666, 100, TRUE,
                '06:00:00', '07:15:00', '14:00:00', 'Asia/Jakarta'
            ) ON CONFLICT (id) DO NOTHING
            "#,
            r#"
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
            )
            "#,
            "CREATE INDEX idx_attendances_date_status ON attendances(attendance_date, status)",
            "CREATE INDEX idx_attendances_user_date ON attendances(user_id, attendance_date DESC)",
            r#"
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
            )
            "#,
            "CREATE INDEX idx_leaves_user_dates ON leave_requests(user_id, start_date, end_date)",
            "CREATE INDEX idx_leaves_status ON leave_requests(status)",
            r#"
            CREATE TABLE holidays (
                id UUID PRIMARY KEY,
                holiday_date DATE NOT NULL UNIQUE,
                description VARCHAR(200) NOT NULL,
                created_by UUID REFERENCES users(id),
                created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
            )
            "#,
            r#"
            CREATE TABLE refresh_tokens (
                id UUID PRIMARY KEY,
                user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
                token_hash VARCHAR(64) NOT NULL UNIQUE,
                device_info VARCHAR(255),
                expires_at TIMESTAMPTZ NOT NULL,
                revoked_at TIMESTAMPTZ,
                created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
            )
            "#,
            "CREATE INDEX idx_refresh_tokens_user ON refresh_tokens(user_id)",
            r#"
            CREATE TABLE audit_logs (
                id UUID PRIMARY KEY,
                actor_id UUID REFERENCES users(id),
                action VARCHAR(100) NOT NULL,
                target_type VARCHAR(50),
                target_id UUID,
                metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
                created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
            )
            "#,
            "CREATE INDEX idx_audit_logs_created_at ON audit_logs(created_at DESC)",
            r#"
            CREATE TABLE device_tokens (
                id UUID PRIMARY KEY,
                user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
                fcm_token TEXT NOT NULL UNIQUE,
                platform VARCHAR(20) NOT NULL,
                device_name VARCHAR(150),
                updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
            )
            "#,
            "CREATE INDEX idx_device_tokens_user ON device_tokens(user_id)",
            r#"
            CREATE TABLE notifications (
                id UUID PRIMARY KEY,
                user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
                notif_type notification_type NOT NULL,
                title VARCHAR(200) NOT NULL,
                body TEXT NOT NULL,
                data JSONB NOT NULL DEFAULT '{}'::jsonb,
                is_read BOOLEAN NOT NULL DEFAULT FALSE,
                read_at TIMESTAMPTZ,
                created_by UUID REFERENCES users(id),
                created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
            )
            "#,
            "CREATE INDEX idx_notifications_user_unread ON notifications(user_id, is_read, created_at DESC)",
        ];

        for stmt in statements {
            db.execute_unprepared(stmt).await?;
        }

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        let statements = [
            "DROP TABLE IF EXISTS notifications",
            "DROP TABLE IF EXISTS device_tokens",
            "DROP TABLE IF EXISTS audit_logs",
            "DROP TABLE IF EXISTS refresh_tokens",
            "DROP TABLE IF EXISTS holidays",
            "DROP TABLE IF EXISTS leave_requests",
            "DROP TABLE IF EXISTS attendances",
            "DROP TABLE IF EXISTS school_settings",
            "DROP TABLE IF EXISTS users",
            "DROP TYPE IF EXISTS notification_type",
            "DROP TYPE IF EXISTS leave_status",
            "DROP TYPE IF EXISTS leave_type",
            "DROP TYPE IF EXISTS attendance_status",
            "DROP TYPE IF EXISTS auth_provider",
            "DROP TYPE IF EXISTS user_role",
        ];

        for stmt in statements {
            db.execute_unprepared(stmt).await?;
        }

        Ok(())
    }
}
