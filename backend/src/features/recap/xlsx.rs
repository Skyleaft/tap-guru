use chrono::NaiveDate;
use chrono_tz::Tz;
use rust_xlsxwriter::{Format, FormatAlign, FormatBorder, Workbook};

use crate::db::entities::school_settings;
use crate::features::recap::dto::RecapResponse;
use crate::shared::error::{AppError, AppResult};

pub fn render_recap_xlsx(
    settings: &school_settings::Model,
    recap: &RecapResponse,
) -> AppResult<Vec<u8>> {
    let mut workbook = Workbook::new();

    let title_fmt = Format::new()
        .set_bold()
        .set_font_size(14)
        .set_align(FormatAlign::Center);
    let subtitle_fmt = Format::new()
        .set_font_size(10)
        .set_align(FormatAlign::Center);
    let header_fmt = Format::new()
        .set_bold()
        .set_background_color(0xD9E1F2)
        .set_border(FormatBorder::Thin)
        .set_align(FormatAlign::Center);
    let cell_fmt = Format::new().set_border(FormatBorder::Thin);
    let num_fmt = Format::new()
        .set_border(FormatBorder::Thin)
        .set_align(FormatAlign::Center);

    // Sheet 1: Ringkasan
    let s1 = workbook.add_worksheet();
    s1.set_name("Ringkasan")
        .map_err(|e| AppError::Internal(format!("XLSX worksheet error: {e}")))?;

    s1.merge_range(0, 0, 0, 9, &settings.school_name.to_uppercase(), &title_fmt)
        .map_err(|e| AppError::Internal(format!("XLSX error: {e}")))?;

    let kop_line = format!(
        "NPSN: {} | {} | {}, {}",
        settings.npsn.as_deref().unwrap_or("-"),
        settings.address,
        settings.city,
        settings.province
    );
    s1.merge_range(1, 0, 1, 9, &kop_line, &subtitle_fmt)
        .map_err(|e| AppError::Internal(format!("XLSX error: {e}")))?;

    let periode_line = format!(
        "REKAPITULASI KEHADIRAN GURU PERIODE {} s.d. {}",
        recap.start_date, recap.end_date
    );
    s1.merge_range(2, 0, 2, 9, &periode_line, &subtitle_fmt)
        .map_err(|e| AppError::Internal(format!("XLSX error: {e}")))?;

    let headers = [
        "No",
        "NIP",
        "Nama Guru",
        "Hari Efektif",
        "Hadir",
        "Terlambat",
        "Izin",
        "Sakit",
        "Cuti",
        "Alpha",
    ];
    for (col, h) in headers.iter().enumerate() {
        s1.write_string_with_format(4, col as u16, *h, &header_fmt)
            .map_err(|e| AppError::Internal(format!("XLSX error: {e}")))?;
    }

    let mut row_idx: u32 = 5;
    for (idx, item) in recap.summary.iter().enumerate() {
        s1.write_number_with_format(row_idx, 0, (idx + 1) as f64, &num_fmt)
            .map_err(|e| AppError::Internal(format!("XLSX error: {e}")))?;
        s1.write_string_with_format(row_idx, 1, item.nip.as_deref().unwrap_or("-"), &cell_fmt)
            .map_err(|e| AppError::Internal(format!("XLSX error: {e}")))?;
        s1.write_string_with_format(row_idx, 2, &item.full_name, &cell_fmt)
            .map_err(|e| AppError::Internal(format!("XLSX error: {e}")))?;
        s1.write_number_with_format(row_idx, 3, item.effective_days as f64, &num_fmt)
            .map_err(|e| AppError::Internal(format!("XLSX error: {e}")))?;
        s1.write_number_with_format(row_idx, 4, item.hadir as f64, &num_fmt)
            .map_err(|e| AppError::Internal(format!("XLSX error: {e}")))?;
        s1.write_number_with_format(row_idx, 5, item.terlambat as f64, &num_fmt)
            .map_err(|e| AppError::Internal(format!("XLSX error: {e}")))?;
        s1.write_number_with_format(row_idx, 6, item.izin as f64, &num_fmt)
            .map_err(|e| AppError::Internal(format!("XLSX error: {e}")))?;
        s1.write_number_with_format(row_idx, 7, item.sakit as f64, &num_fmt)
            .map_err(|e| AppError::Internal(format!("XLSX error: {e}")))?;
        s1.write_number_with_format(row_idx, 8, item.cuti as f64, &num_fmt)
            .map_err(|e| AppError::Internal(format!("XLSX error: {e}")))?;
        s1.write_number_with_format(row_idx, 9, item.alpha as f64, &num_fmt)
            .map_err(|e| AppError::Internal(format!("XLSX error: {e}")))?;
        row_idx += 1;
    }

    // Principal Signature Block
    let sig_row = row_idx + 2;
    let city_date = format!("{}, {}", settings.city, NaiveDate::from(recap.end_date));
    s1.write_string(sig_row, 7, &city_date).ok();
    s1.write_string(sig_row + 1, 7, "Kepala Sekolah,").ok();
    s1.write_string(
        sig_row + 5,
        7,
        settings
            .principal_name
            .as_deref()
            .unwrap_or("______________________"),
    )
    .ok();
    s1.write_string(
        sig_row + 6,
        7,
        &format!(
            "NIP. {}",
            settings.principal_nip.as_deref().unwrap_or("-")
        ),
    )
    .ok();

    s1.set_column_width(0, 5).ok();
    s1.set_column_width(1, 20).ok();
    s1.set_column_width(2, 30).ok();
    for c in 3..=9 {
        s1.set_column_width(c, 12).ok();
    }

    // Sheet 2: Detail Harian
    let s2 = workbook.add_worksheet();
    s2.set_name("Detail Harian")
        .map_err(|e| AppError::Internal(format!("XLSX worksheet error: {e}")))?;

    let tz: Tz = settings
        .timezone
        .parse()
        .unwrap_or(chrono_tz::Asia::Jakarta);

    let d_headers = [
        "Tanggal",
        "NIP",
        "Nama Guru",
        "Status",
        "Check-In",
        "Check-Out",
        "Terlambat (mnt)",
        "Bypass Geofence",
    ];
    for (col, h) in d_headers.iter().enumerate() {
        s2.write_string_with_format(0, col as u16, *h, &header_fmt)
            .map_err(|e| AppError::Internal(format!("XLSX error: {e}")))?;
    }

    for (idx, item) in recap.daily.iter().enumerate() {
        let r = (idx + 1) as u32;
        let check_in_str = item
            .check_in_at
            .map(|dt| dt.with_timezone(&tz).format("%H:%M:%S").to_string())
            .unwrap_or_else(|| "-".to_string());
        let check_out_str = item
            .check_out_at
            .map(|dt| dt.with_timezone(&tz).format("%H:%M:%S").to_string())
            .unwrap_or_else(|| "-".to_string());

        s2.write_string_with_format(r, 0, &item.work_date.to_string(), &cell_fmt).ok();
        s2.write_string_with_format(r, 1, item.nip.as_deref().unwrap_or("-"), &cell_fmt).ok();
        s2.write_string_with_format(r, 2, &item.full_name, &cell_fmt).ok();
        s2.write_string_with_format(r, 3, &item.effective_status, &num_fmt).ok();
        s2.write_string_with_format(r, 4, &check_in_str, &num_fmt).ok();
        s2.write_string_with_format(r, 5, &check_out_str, &num_fmt).ok();
        s2.write_number_with_format(r, 6, item.late_minutes as f64, &num_fmt).ok();
        s2.write_string_with_format(
            r,
            7,
            if item.geofence_bypassed { "Ya" } else { "Tidak" },
            &num_fmt,
        )
        .ok();
    }

    s2.set_column_width(0, 14).ok();
    s2.set_column_width(1, 20).ok();
    s2.set_column_width(2, 30).ok();
    s2.set_column_width(3, 14).ok();
    s2.set_column_width(4, 12).ok();
    s2.set_column_width(5, 12).ok();
    s2.set_column_width(6, 16).ok();
    s2.set_column_width(7, 16).ok();

    workbook
        .save_to_buffer()
        .map_err(|e| AppError::Internal(format!("Gagal generate XLSX: {e}")))
}
