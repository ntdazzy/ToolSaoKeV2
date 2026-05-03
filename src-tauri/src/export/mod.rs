use calamine::{open_workbook_auto, Data, Reader};
use rust_xlsxwriter::{Color, Format, Workbook, Worksheet};

use crate::commands::ExportRow;

pub fn export_grid(
    headers: &[String],
    rows: &[ExportRow],
    output_path: &str,
    highlight_unmatched: bool,
    sheet_name: &str,
    attached_statement_path: Option<&str>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut workbook = Workbook::new();

    // Sheet chính
    let sheet = workbook.add_worksheet().set_name(sheet_name)?;
    write_main_sheet(sheet, headers, rows, highlight_unmatched)?;

    // Sheet phụ: bản gốc sao kê (nếu có)
    if let Some(path) = attached_statement_path {
        match copy_statement_sheet(&mut workbook, path) {
            Ok(_) => log::info!("Đã đính kèm sao kê gốc: {}", path),
            Err(e) => log::warn!("Không đính kèm được sao kê gốc {}: {}", path, e),
        }
    }

    workbook.save(output_path)?;
    Ok(())
}

fn write_main_sheet(
    sheet: &mut Worksheet,
    headers: &[String],
    rows: &[ExportRow],
    highlight_unmatched: bool,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let header_format = Format::new()
        .set_bold()
        .set_background_color(Color::RGB(0xE5EFFB));
    let unmatched_format = Format::new().set_background_color(Color::RGB(0xFCA5A5));
    let review_format = Format::new().set_background_color(Color::RGB(0xFEF3C7));
    let matched_format = Format::new().set_background_color(Color::RGB(0xDCFCE7));

    for (col_idx, header) in headers.iter().enumerate() {
        sheet.write_string_with_format(0, col_idx as u16, header, &header_format)?;
    }

    for (row_idx, row) in rows.iter().enumerate() {
        let excel_row = (row_idx as u32) + 1;
        let format = if highlight_unmatched && row.status == "unmatched" {
            Some(&unmatched_format)
        } else if row.status == "review" {
            Some(&review_format)
        } else if row.status == "matched" {
            Some(&matched_format)
        } else {
            None
        };
        for (col_idx, cell_value) in row.display_values.iter().enumerate() {
            if let Some(fmt) = format {
                sheet.write_string_with_format(excel_row, col_idx as u16, cell_value, fmt)?;
            } else {
                sheet.write_string(excel_row, col_idx as u16, cell_value)?;
            }
        }
    }

    for (col_idx, header) in headers.iter().enumerate() {
        let max_len = rows
            .iter()
            .filter_map(|r| r.display_values.get(col_idx))
            .map(|v| v.chars().count())
            .max()
            .unwrap_or(0)
            .max(header.chars().count())
            + 2;
        sheet.set_column_width(col_idx as u16, max_len.min(40) as f64)?;
    }
    Ok(())
}

/// Copy sheet đầu tiên của file `path` vào sheet "SaoKe_Goc" trong workbook.
/// Chỉ copy values (không copy format) — đủ để kế toán đối chiếu raw data.
fn copy_statement_sheet(
    workbook: &mut Workbook,
    path: &str,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut wb = open_workbook_auto(path).map_err(|e| format!("calamine open: {e}"))?;
    let sheet_name = wb
        .sheet_names()
        .first()
        .cloned()
        .ok_or_else(|| "không có sheet".to_string())?;
    let range = wb
        .worksheet_range(&sheet_name)
        .map_err(|e| format!("calamine read: {e}"))?;

    let sheet = workbook.add_worksheet().set_name("SaoKe_Goc")?;
    let header_format = Format::new()
        .set_bold()
        .set_background_color(Color::RGB(0xE5EFFB));

    let mut max_len_per_col: Vec<usize> = Vec::new();
    for (row_idx, row) in range.rows().enumerate() {
        for (col_idx, cell) in row.iter().enumerate() {
            if max_len_per_col.len() <= col_idx {
                max_len_per_col.resize(col_idx + 1, 8);
            }
            let r = row_idx as u32;
            let c = col_idx as u16;
            match cell {
                Data::Empty => {}
                Data::String(s) => {
                    if row_idx < 25 {
                        sheet.write_string_with_format(r, c, s, &header_format)?;
                    } else {
                        sheet.write_string(r, c, s)?;
                    }
                    max_len_per_col[col_idx] = max_len_per_col[col_idx].max(s.chars().count());
                }
                Data::Int(i) => {
                    sheet.write_number(r, c, *i as f64)?;
                    max_len_per_col[col_idx] = max_len_per_col[col_idx].max(i.to_string().len());
                }
                Data::Float(f) => {
                    sheet.write_number(r, c, *f)?;
                    max_len_per_col[col_idx] = max_len_per_col[col_idx].max(format!("{}", f).len());
                }
                Data::Bool(b) => {
                    sheet.write_boolean(r, c, *b)?;
                }
                Data::DateTime(dt) => {
                    let s = format!("{}", dt.as_f64());
                    sheet.write_string(r, c, &s)?;
                }
                Data::DateTimeIso(s) | Data::DurationIso(s) => {
                    sheet.write_string(r, c, s)?;
                    max_len_per_col[col_idx] = max_len_per_col[col_idx].max(s.chars().count());
                }
                Data::Error(e) => {
                    sheet.write_string(r, c, &format!("#ERR:{:?}", e))?;
                }
            }
        }
    }

    for (col_idx, len) in max_len_per_col.iter().enumerate() {
        sheet.set_column_width(col_idx as u16, ((*len + 2).min(50)) as f64)?;
    }
    Ok(())
}
