/// Pure-Rust PDF 1.4 generator for bundling clean, crisp printable PDFs
/// of all official AAUB MDA-8051 and MDA-8086 lab manuals inside the portable .exe.

use crate::manuals::Experiment;

fn to_ascii_pdf(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        let mapped = match ch {
            '→' => "->",
            '←' => "<-",
            '↔' => "<->",
            '–' | '—' => "-",
            '’' | '‘' => "'",
            '“' | '”' => "\"",
            '•' => "*",
            '►' => ">",
            '±' => "+/-",
            'µ' => "u",
            c if c.is_ascii() => {
                out.push(c);
                continue;
            }
            _ => "?",
        };
        out.push_str(mapped);
    }
    out
}

fn escape_pdf_str(s: &str) -> String {
    let ascii = to_ascii_pdf(s);
    let mut out = String::with_capacity(ascii.len() + 8);
    for ch in ascii.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '(' => out.push_str("\\("),
            ')' => out.push_str("\\)"),
            c if (c as u32) >= 32 && (c as u32) <= 126 => out.push(c),
            _ => out.push(' '),
        }
    }
    out
}

fn wrap_text(text: &str, max_chars: usize) -> Vec<String> {
    let mut lines = Vec::new();
    for para in text.lines() {
        let trimmed = para.trim_end();
        if trimmed.is_empty() {
            lines.push(String::new());
            continue;
        }
        let mut cur = String::new();
        for word in trimmed.split_whitespace() {
            if cur.is_empty() {
                cur.push_str(word);
            } else if cur.len() + 1 + word.len() <= max_chars {
                cur.push(' ');
                cur.push_str(word);
            } else {
                lines.push(cur);
                cur = word.to_string();
            }
        }
        if !cur.is_empty() {
            lines.push(cur);
        }
    }
    lines
}

#[derive(Clone)]
enum PdfBlock {
    Heading(String),
    Body(String),
    CodeLine(String),
    TableRow(String, String),
    Spacer(f32),
}

/// Generate a multi-page PDF 1.4 byte buffer for a lab manual experiment.
pub fn generate_manual_pdf(exp: &Experiment) -> Vec<u8> {
    let mut blocks: Vec<PdfBlock> = Vec::new();

    blocks.push(PdfBlock::Heading("Objectives".to_string()));
    for (i, obj) in exp.objectives.iter().enumerate() {
        for (j, line) in wrap_text(obj, 78).into_iter().enumerate() {
            let prefix = if j == 0 {
                format!("{}) ", (b'a' + (i as u8)) as char)
            } else {
                "   ".to_string()
            };
            blocks.push(PdfBlock::Body(format!("{}{}", prefix, line)));
        }
    }
    blocks.push(PdfBlock::Spacer(8.0));

    blocks.push(PdfBlock::Heading("Theory & Hardware Architecture".to_string()));
    for t in &exp.theory_sections {
        for line in wrap_text(t, 82) {
            blocks.push(PdfBlock::Body(line));
        }
        blocks.push(PdfBlock::Spacer(4.0));
    }

    if !exp.wiring_guide.is_empty() {
        blocks.push(PdfBlock::Spacer(4.0));
        blocks.push(PdfBlock::Heading("Kit Setup & Port / Pin Mapping".to_string()));
        for (k, v) in &exp.wiring_guide {
            blocks.push(PdfBlock::TableRow(k.clone(), v.clone()));
        }
    }

    blocks.push(PdfBlock::Spacer(8.0));
    blocks.push(PdfBlock::Heading("Instructions / Assembly Program".to_string()));
    for line in exp.template_code.lines() {
        let clipped: String = to_ascii_pdf(line).chars().take(76).collect();
        blocks.push(PdfBlock::CodeLine(clipped));
    }

    if !exp.procedure_steps.is_empty() {
        blocks.push(PdfBlock::Spacer(8.0));
        blocks.push(PdfBlock::Heading("Experiment Procedures".to_string()));
        for (i, step) in exp.procedure_steps.iter().enumerate() {
            for (j, line) in wrap_text(step, 78).into_iter().enumerate() {
                let prefix = if j == 0 {
                    format!("{}. ", i + 1)
                } else {
                    "   ".to_string()
                };
                blocks.push(PdfBlock::Body(format!("{}{}", prefix, line)));
            }
        }
    }

    if !exp.homework_prompts.is_empty() {
        blocks.push(PdfBlock::Spacer(8.0));
        blocks.push(PdfBlock::Heading("Home Work".to_string()));
        for (i, hw) in exp.homework_prompts.iter().enumerate() {
            for (j, line) in wrap_text(hw, 78).into_iter().enumerate() {
                let prefix = if j == 0 {
                    format!("{}. ", i + 1)
                } else {
                    "   ".to_string()
                };
                blocks.push(PdfBlock::Body(format!("{}{}", prefix, line)));
            }
        }
    }

    // Paginate blocks onto A4 (595 x 842)
    let mut pages_ops: Vec<String> = Vec::new();
    let mut cur_ops = String::new();
    let margin_x = 48.0f32;

    let start_page = |ops: &mut String, is_first: bool| {
        ops.clear();
        // Top institutional banner
        ops.push_str("0.04 0.14 0.42 rg\n");
        ops.push_str("42 786 511 32 re f\n");
        ops.push_str("1 1 1 rg\n");
        ops.push_str("BT /F2 11 Tf 52 805 Td (AVIATION AND AEROSPACE UNIVERSITY, BANGLADESH (AAUB)) Tj ET\n");
        ops.push_str("BT /F1 9 Tf 52 792 Td (Microprocessor and Microcontroller Sessional  |  MIDAS Engineering Kit Manual) Tj ET\n");
        ops.push_str("0 0 0 rg\n");

        if is_first {
            let title_line = format!("{}: {}", exp.number, exp.title);
            for (idx, wline) in wrap_text(&title_line, 66).into_iter().take(2).enumerate() {
                let ty = 764.0 - (idx as f32) * 16.0;
                ops.push_str(&format!(
                    "BT /F2 12 Tf 48 {:.1} Td ({}) Tj ET\n",
                    ty,
                    escape_pdf_str(&wline)
                ));
            }
            ops.push_str("0.2 0.2 0.2 RG 1 w 48 734 m 547 734 l S\n");
            714.0
        } else {
            let hdr = format!("{} - {} (cont.)", exp.chip.short_name(), exp.number);
            ops.push_str(&format!(
                "BT /F2 10 Tf 48 768 Td ({}) Tj ET\n",
                escape_pdf_str(&hdr)
            ));
            ops.push_str("0.5 0.5 0.5 RG 0.6 w 48 760 m 547 760 l S\n");
            742.0
        }
    };

    let mut y = start_page(&mut cur_ops, true);

    for blk in blocks {
        let needed = match &blk {
            PdfBlock::Heading(_) => 22.0,
            PdfBlock::Body(_) => 14.0,
            PdfBlock::CodeLine(_) => 12.5,
            PdfBlock::TableRow(_, _) => 16.0,
            PdfBlock::Spacer(h) => *h,
        };
        if y - needed < 56.0 {
            pages_ops.push(cur_ops.clone());
            y = start_page(&mut cur_ops, false);
        }

        match blk {
            PdfBlock::Heading(h) => {
                y -= 4.0;
                cur_ops.push_str("0.04 0.14 0.42 rg\n");
                cur_ops.push_str(&format!(
                    "BT /F2 11 Tf {:.1} {:.1} Td ({}) Tj ET\n",
                    margin_x,
                    y,
                    escape_pdf_str(&h)
                ));
                cur_ops.push_str("0 0 0 rg\n");
                y -= 16.0;
            }
            PdfBlock::Body(line) => {
                if !line.is_empty() {
                    cur_ops.push_str(&format!(
                        "BT /F1 9.5 Tf {:.1} {:.1} Td ({}) Tj ET\n",
                        margin_x,
                        y,
                        escape_pdf_str(&line)
                    ));
                }
                y -= 13.5;
            }
            PdfBlock::CodeLine(line) => {
                cur_ops.push_str(&format!("0.95 0.96 0.98 rg 50 {:.1} 495 12 re f 0 0 0 rg\n", y - 2.5));
                cur_ops.push_str(&format!(
                    "BT /F3 8.5 Tf 56 {:.1} Td ({}) Tj ET\n",
                    y,
                    escape_pdf_str(&line)
                ));
                y -= 12.0;
            }
            PdfBlock::TableRow(col1, col2) => {
                cur_ops.push_str(&format!("0.92 0.92 0.92 rg 48 {:.1} 499 15 re f 0 0 0 rg\n", y - 3.0));
                cur_ops.push_str(&format!(
                    "BT /F2 8.5 Tf 54 {:.1} Td ({}) Tj ET\n",
                    y,
                    escape_pdf_str(&col1)
                ));
                cur_ops.push_str(&format!(
                    "BT /F1 8.5 Tf 195 {:.1} Td ({}) Tj ET\n",
                    y,
                    escape_pdf_str(&col2)
                ));
                y -= 16.0;
            }
            PdfBlock::Spacer(h) => {
                y -= h;
            }
        }
    }
    pages_ops.push(cur_ops);

    let total_pages = pages_ops.len();
    for (idx, ops) in pages_ops.iter_mut().enumerate() {
        ops.push_str("0.4 0.4 0.4 rg\n");
        ops.push_str(&format!(
            "BT /F1 8 Tf 48 30 Td (MicoSIM5186 Bundled Lab Manual  |  Page {} of {}) Tj ET\n",
            idx + 1,
            total_pages
        ));
    }

    // Assemble PDF objects
    let mut pdf = Vec::new();
    pdf.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");
    let mut offsets: Vec<usize> = vec![0]; // 1-based obj index; index 0 is free

    let page_obj_start = 7usize;
    let mut kids_refs = String::new();
    for i in 0..total_pages {
        let p_id = page_obj_start + i * 2;
        kids_refs.push_str(&format!("{} 0 R ", p_id));
    }

    let push_obj = |pdf: &mut Vec<u8>, offsets: &mut Vec<usize>, id: usize, body: &[u8]| {
        offsets.push(pdf.len());
        pdf.extend_from_slice(format!("{} 0 obj\n", id).as_bytes());
        pdf.extend_from_slice(body);
        pdf.extend_from_slice(b"\nendobj\n");
    };

    push_obj(&mut pdf, &mut offsets, 1, b"<< /Type /Catalog /Pages 2 0 R >>");
    push_obj(
        &mut pdf,
        &mut offsets,
        2,
        format!("<< /Type /Pages /Kids [ {}] /Count {} >>", kids_refs, total_pages).as_bytes(),
    );
    push_obj(
        &mut pdf,
        &mut offsets,
        3,
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>",
    );
    push_obj(
        &mut pdf,
        &mut offsets,
        4,
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>",
    );
    push_obj(
        &mut pdf,
        &mut offsets,
        5,
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Courier /Encoding /WinAnsiEncoding >>",
    );
    push_obj(
        &mut pdf,
        &mut offsets,
        6,
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Courier-Bold /Encoding /WinAnsiEncoding >>",
    );

    for (i, stream_str) in pages_ops.iter().enumerate() {
        let p_id = page_obj_start + i * 2;
        let c_id = p_id + 1;
        let page_dict = format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 3 0 R /F2 4 0 R /F3 5 0 R /F4 6 0 R >> >> /Contents {} 0 R >>",
            c_id
        );
        push_obj(&mut pdf, &mut offsets, p_id, page_dict.as_bytes());
        let stream_bytes = stream_str.as_bytes();
        let mut content_obj = format!("<< /Length {} >>\nstream\n", stream_bytes.len()).into_bytes();
        content_obj.extend_from_slice(stream_bytes);
        content_obj.extend_from_slice(b"\nendstream");
        push_obj(&mut pdf, &mut offsets, c_id, &content_obj);
    }

    let xref_pos = pdf.len();
    let num_objs = offsets.len();
    pdf.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", num_objs).as_bytes());
    for &off in &offsets[1..] {
        pdf.extend_from_slice(format!("{:010} 00000 n \n", off).as_bytes());
    }
    pdf.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n",
            num_objs, xref_pos
        )
        .as_bytes(),
    );

    pdf
}
