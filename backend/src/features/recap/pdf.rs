use printpdf::*;

use crate::db::entities::school_settings;
use crate::features::recap::dto::RecapResponse;
use crate::shared::error::AppResult;

fn text_ops(x_mm: f32, y_mm: f32, size_pt: f32, font: BuiltinFont, text: &str) -> Vec<Op> {
    vec![
        Op::StartTextSection,
        Op::SetTextCursor {
            pos: Point::new(Mm(x_mm), Mm(y_mm)),
        },
        Op::SetFont {
            font: PdfFontHandle::Builtin(font),
            size: Pt(size_pt),
        },
        Op::ShowText {
            items: vec![TextItem::Text(text.to_string())],
        },
        Op::EndTextSection,
    ]
}

pub fn render_recap_pdf(
    settings: &school_settings::Model,
    recap: &RecapResponse,
) -> AppResult<Vec<u8>> {
    let mut doc = PdfDocument::new("Rekap Kehadiran Guru TapGuru");
    let mut pages = Vec::new();
    let mut ops = Vec::new();

    // Kop Surat Sekolah
    ops.push(Op::SetFillColor {
        col: Color::Rgb(Rgb::new(0.08, 0.12, 0.2, None)),
    });
    ops.extend(text_ops(
        18.0,
        276.0,
        14.0,
        BuiltinFont::HelveticaBold,
        &settings.school_name.to_uppercase(),
    ));

    let kop_sub = format!(
        "NPSN: {} | {}",
        settings.npsn.as_deref().unwrap_or("-"),
        settings.address
    );
    ops.extend(text_ops(18.0, 270.0, 9.0, BuiltinFont::Helvetica, &kop_sub));

    let kop_city = format!(
        "{}, {} {} | Telp: {}",
        settings.city,
        settings.province,
        settings.postal_code.as_deref().unwrap_or(""),
        settings.phone.as_deref().unwrap_or("-")
    );
    ops.extend(text_ops(
        18.0,
        265.0,
        9.0,
        BuiltinFont::Helvetica,
        &kop_city,
    ));

    // Horizontal Divider
    ops.push(Op::SetOutlineColor {
        col: Color::Rgb(Rgb::new(0.2, 0.25, 0.35, None)),
    });
    ops.push(Op::SetOutlineThickness { pt: Pt(1.2) });
    ops.push(Op::DrawLine {
        line: Line {
            points: vec![
                LinePoint {
                    p: Point::new(Mm(18.0), Mm(261.0)),
                    bezier: false,
                },
                LinePoint {
                    p: Point::new(Mm(192.0), Mm(261.0)),
                    bezier: false,
                },
            ],
            is_closed: false,
        },
    });

    // Title
    ops.extend(text_ops(
        18.0,
        252.0,
        11.0,
        BuiltinFont::HelveticaBold,
        "LAPORAN REKAPITULASI KEHADIRAN GURU",
    ));
    ops.extend(text_ops(
        18.0,
        246.5,
        9.5,
        BuiltinFont::Helvetica,
        &format!("Periode: {} s.d. {}", recap.start_date, recap.end_date),
    ));

    // Table Header
    let mut y = 236.0_f32;
    let draw_table_header = |ops_buf: &mut Vec<Op>, header_y: f32| {
        ops_buf.push(Op::SetFillColor {
            col: Color::Rgb(Rgb::new(0.88, 0.91, 0.96, None)),
        });
        ops_buf.push(Op::DrawRectangle {
            rectangle: Rect {
                x: Mm(18.0).into(),
                y: Mm(header_y - 2.0).into(),
                width: Mm(174.0).into(),
                height: Mm(7.0).into(),
                mode: Some(PaintMode::Fill),
                winding_order: Some(WindingOrder::NonZero),
            },
        });
        ops_buf.push(Op::SetFillColor {
            col: Color::Rgb(Rgb::new(0.08, 0.12, 0.2, None)),
        });
        ops_buf.extend(text_ops(20.0, header_y, 8.5, BuiltinFont::HelveticaBold, "No"));
        ops_buf.extend(text_ops(29.0, header_y, 8.5, BuiltinFont::HelveticaBold, "Nama Guru"));
        ops_buf.extend(text_ops(96.0, header_y, 8.5, BuiltinFont::HelveticaBold, "NIP"));
        ops_buf.extend(text_ops(131.0, header_y, 8.5, BuiltinFont::HelveticaBold, "H"));
        ops_buf.extend(text_ops(141.0, header_y, 8.5, BuiltinFont::HelveticaBold, "T"));
        ops_buf.extend(text_ops(151.0, header_y, 8.5, BuiltinFont::HelveticaBold, "I"));
        ops_buf.extend(text_ops(161.0, header_y, 8.5, BuiltinFont::HelveticaBold, "S"));
        ops_buf.extend(text_ops(171.0, header_y, 8.5, BuiltinFont::HelveticaBold, "C"));
        ops_buf.extend(text_ops(181.0, header_y, 8.5, BuiltinFont::HelveticaBold, "A"));
    };

    draw_table_header(&mut ops, y);
    y -= 8.0;

    for (idx, item) in recap.summary.iter().enumerate() {
        if y < 52.0 {
            pages.push(PdfPage::new(Mm(210.0), Mm(297.0), ops));
            ops = Vec::new();
            y = 274.0;
            draw_table_header(&mut ops, y);
            y -= 8.0;
        }

        let name_short: String = item.full_name.chars().take(34).collect();
        let nip_str = item.nip.as_deref().unwrap_or("-");

        ops.extend(text_ops(
            20.0,
            y,
            8.5,
            BuiltinFont::Helvetica,
            &(idx + 1).to_string(),
        ));
        ops.extend(text_ops(
            29.0,
            y,
            8.5,
            BuiltinFont::Helvetica,
            &name_short,
        ));
        ops.extend(text_ops(96.0, y, 8.5, BuiltinFont::Helvetica, nip_str));
        ops.extend(text_ops(
            131.0,
            y,
            8.5,
            BuiltinFont::Helvetica,
            &item.hadir.to_string(),
        ));
        ops.extend(text_ops(
            141.0,
            y,
            8.5,
            BuiltinFont::Helvetica,
            &item.terlambat.to_string(),
        ));
        ops.extend(text_ops(
            151.0,
            y,
            8.5,
            BuiltinFont::Helvetica,
            &item.izin.to_string(),
        ));
        ops.extend(text_ops(
            161.0,
            y,
            8.5,
            BuiltinFont::Helvetica,
            &item.sakit.to_string(),
        ));
        ops.extend(text_ops(
            171.0,
            y,
            8.5,
            BuiltinFont::Helvetica,
            &item.cuti.to_string(),
        ));
        ops.extend(text_ops(
            181.0,
            y,
            8.5,
            BuiltinFont::Helvetica,
            &item.alpha.to_string(),
        ));

        y -= 6.5;
    }

    // Legend + Signature block
    let sig_y = (y - 12.0).max(46.0);
    ops.extend(text_ops(
        18.0,
        sig_y,
        8.0,
        BuiltinFont::Helvetica,
        "Keterangan: H=Hadir, T=Terlambat, I=Izin, S=Sakit, C=Cuti, A=Alpha",
    ));
    ops.extend(text_ops(
        130.0,
        sig_y - 6.0,
        9.0,
        BuiltinFont::Helvetica,
        &format!("{}, {}", settings.city, recap.end_date),
    ));
    ops.extend(text_ops(
        130.0,
        sig_y - 11.0,
        9.0,
        BuiltinFont::Helvetica,
        "Kepala Sekolah,",
    ));
    ops.extend(text_ops(
        130.0,
        sig_y - 28.0,
        9.0,
        BuiltinFont::HelveticaBold,
        settings
            .principal_name
            .as_deref()
            .unwrap_or("______________________"),
    ));
    ops.extend(text_ops(
        130.0,
        sig_y - 33.0,
        8.5,
        BuiltinFont::Helvetica,
        &format!("NIP. {}", settings.principal_nip.as_deref().unwrap_or("-")),
    ));

    pages.push(PdfPage::new(Mm(210.0), Mm(297.0), ops));

    let mut warnings = Vec::new();
    let pdf_bytes = doc
        .with_pages(pages)
        .save(&PdfSaveOptions::default(), &mut warnings);

    Ok(pdf_bytes)
}
