//! Diodorus — OCR for PDFs and photos, out as Markdown, tables and JSON.
//!
//! Rust CLI, std only, zero dependencies. Diodorus drives a local OCR
//! model runtime installed by `diodorus setup`; your documents never
//! leave your machine. The reading-order, heading, paragraph and table
//! reconstruction that turns raw recognised lines into Markdown happens
//! here, in Rust.
//!
//! Free demo: one file at a time, 3 files a day, up to 3 pages, Markdown
//! or plain text, light model tier, English.
//! Pro (US$9/month): batch folders, unlimited pages, JSON with boxes and
//! confidence, CSV table export, the high-accuracy tier, the document
//! vision engine, and every language. Unlock with the monthly code
//! emailed after payment: `diodorus unlock CODE`. Only SHA-256 hashes
//! of codes ship here.

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{exit, Command};
use std::time::{SystemTime, UNIX_EPOCH};

const VERSION: &str = "1.0.0";
const FREE_FILES_PER_DAY: u32 = 3;
const FREE_MAX_PAGES: u32 = 3;
const DOC_EXTS: &[&str] = &[
    "pdf", "png", "jpg", "jpeg", "webp", "bmp", "tif", "tiff", "gif",
];
const LANGS: &[&str] = &[
    "en", "ch", "japan", "korean", "latin", "cyrillic", "eslav", "arabic",
    "devanagari", "th", "el", "ta", "te",
];

// month -> sha256(unlock code)
const CODE_HASHES: &[(&str, &str)] = &[
    ("2026-12", "95ba2b6fbb2cb2f6f074e0599df5d8de80b40374b63761590ebcd0242ee19fb6"),
    ("2027-01", "08331c9bdbdc5cd596f921c80cbf2242d78b429c1748730342c97b12a62d9555"),
    ("2027-02", "6fc0ca78ab05ef99e7bcaa24cc9791cc0e8864d8eae05500f713e14e1fd5eec0"),
    ("2027-03", "969acca090df5195c24dc6e9aad8f5c94804461221bfdf2a96bad68014a94f82"),
    ("2027-04", "18b6956889198d9c33f333034ebaeff59f15c5b50b000f6f1611bf945031f5a4"),
    ("2027-05", "40248e124435943c4a10cfd4a5ddb7443ac4d9868b08b5ec06c256e224699805"),
    ("2027-06", "0b4cc9acd198d1a3451db0264ac960cc65012dec67eaed3e8e65556165b2f5fb"),
    ("2027-07", "5870eab285faf20ebadc537e60f1bf3f06eaf06ded03dd354fc709fd1e79b92f"),
    ("2027-08", "c440c487e258d88f6628dc3c1e6b3417708df5632a21ac71be6231dcfc403583"),
    ("2027-09", "f91aba5acb9eb7e0926f6fec36c7d418375941a303fcfc7c1cab26eaa481e960"),
    ("2027-10", "8701267d567e831d3dd5abe13d3ee066ad915036e7bb7b693958933376d531c2"),
    ("2027-11", "f6d14000f48710238c686bf6771d8f2bbaf135fe0dc7129738f4dab42271afc2"),
    ("2027-12", "3b6e32b4b46eee0e98462dffdb79a2b045bac062ad46c1c54ef0dfa36dc469c5"),
    ("2028-01", "0e6a358f7f82397e64e5d245e1ab001393069b97c1725215797d708663b9e91c"),
    ("2028-02", "d9e7cb5b5a6169b5d34ac3936ca2ef7faa1812aaabe740eb827ac714cf6f5aa4"),
    ("2028-03", "289fa831bf78e93f045fed9a5f2d36fe0307790f2ce6c7241f1611ae8d051aeb"),
    ("2028-04", "0e28d45b840a9a286bcb0e3baeda93954ea71f1875911f72a2ac71228537138d"),
    ("2028-05", "bd3a6230c1e3e744b94d9141c30ccc51ec49f83af02fb25e5e7bbadff1189e9a"),
    ("2028-06", "777d80fba4e892d85e6e5b81b1cdc26ed82ac60f51ec1755a8d06859b1a7de75"),
    ("2028-07", "77b1ab945cca426f4501f3179f0463baa209c7ced234e92c26066b83cd4e6d37"),
    ("2028-08", "9c527cd74b66e1bbb5f6f24b481e0a447144732d5aeb946810f93a03b9d12cf1"),
    ("2028-09", "7d313917414dd303f068873e2558a61480565b7ec1608812c4f2a50a0ca22934"),
    ("2028-10", "6254f2c391e839594f4e3688b3a8b71b5ca714191dff2ca81d44917c547e61b4"),
    ("2028-11", "0605c28c34bbbce0fb33099e806f31b64016852650707ee2cb5c67c79a660e1b"),
    ("2028-12", "5d4bdbb92db902674cf641aaa979d8cd7c91afe2b9d6f5201fc4c4696cfeff01"),
];

// Filled in once the Singapore Stripe link and Payhip listing are live
// (see STORE-COPY.md). Until then the upsell routes buyers to email.
const STRIPE_PRO_URL: &str = "https://buy.stripe.com/bJe3co42r7G10xj0nhbbG0B";
const PAYHIP_URL: &str = "https://payhip.com/b/BoiKl";

fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let bitlen = (data.len() as u64) * 8;
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bitlen.to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[4 * i], chunk[4 * i + 1], chunk[4 * i + 2], chunk[4 * i + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (i, v) in [a, b, c, d, e, f, g, hh].iter().enumerate() {
            h[i] = h[i].wrapping_add(*v);
        }
    }
    h.iter().map(|v| format!("{v:08x}")).collect()
}

fn today() -> (i64, u32, u32) {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let z = secs.div_euclid(86400) + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn this_month() -> String {
    let (y, m, _) = today();
    format!("{y:04}-{m:02}")
}

fn state_dir() -> PathBuf {
    let base = env::var_os("DIODORUS_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            env::var_os("HOME")
                .map(|h| PathBuf::from(h).join(".diodorus"))
                .unwrap_or_else(|| PathBuf::from(".diodorus"))
        });
    let _ = fs::create_dir_all(&base);
    base
}

fn code_month(code: &str) -> Option<&'static str> {
    let digest = sha256_hex(code.trim().to_uppercase().as_bytes());
    CODE_HASHES
        .iter()
        .find(|(_, hash)| *hash == digest)
        .map(|(month, _)| *month)
}

fn pro_month() -> Option<String> {
    if let Ok(code) = env::var("DIODORUS_PRO_CODE") {
        if let Some(month) = code_month(&code) {
            if month >= this_month().as_str() {
                return Some(month.to_string());
            }
        }
    }
    let text = fs::read_to_string(state_dir().join("pro.json")).ok()?;
    let month = json_string_field(&text, "month")?;
    if month >= this_month() {
        Some(month)
    } else {
        None
    }
}

fn is_pro() -> bool {
    pro_month().is_some()
}

fn upsell(feature: &str) -> String {
    let mut lines = vec![
        format!("{feature} is a Diodorus Pro feature (US$9/month)."),
        "Pro unlocks: batch folders, unlimited pages, JSON with boxes and confidence, CSV table export, the high-accuracy tier, the document vision engine, and every language, with no daily limit.".to_string(),
    ];
    if !STRIPE_PRO_URL.is_empty() {
        lines.push(format!("Subscribe: {STRIPE_PRO_URL}"));
    }
    if !PAYHIP_URL.is_empty() {
        lines.push(format!("Or buy on Payhip: {PAYHIP_URL}"));
    }
    if STRIPE_PRO_URL.is_empty() && PAYHIP_URL.is_empty() {
        lines.push("To subscribe, email amexsimoes@gmail.com and you will be sent the checkout link and your unlock code.".to_string());
    }
    lines.push("After payment you are emailed a monthly unlock code:  diodorus unlock CODE".to_string());
    lines.join("\n")
}

fn free_used_today() -> u32 {
    let (y, m, d) = today();
    let date = format!("{y:04}-{m:02}-{d:02}");
    if let Ok(text) = fs::read_to_string(state_dir().join("usage.json")) {
        if json_string_field(&text, "date").as_deref() == Some(date.as_str()) {
            return json_number_field(&text, "files").unwrap_or(0.0) as u32;
        }
    }
    0
}

fn record_free_file() {
    let (y, m, d) = today();
    let used = free_used_today() + 1;
    let _ = fs::write(
        state_dir().join("usage.json"),
        format!("{{\"date\":\"{y:04}-{m:02}-{d:02}\",\"files\":{used}}}"),
    );
}

// --- minimal JSON reading (runtime output) ---

fn json_string_field(text: &str, field: &str) -> Option<String> {
    let needle = format!("\"{field}\"");
    let at = text.find(&needle)? + needle.len();
    let rest = text[at..].trim_start().strip_prefix(':')?.trim_start();
    parse_json_string(rest).map(|(s, _)| s)
}

fn json_number_field(text: &str, field: &str) -> Option<f64> {
    let needle = format!("\"{field}\"");
    let at = text.find(&needle)? + needle.len();
    let rest = text[at..].trim_start().strip_prefix(':')?.trim_start();
    let end = rest
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == 'E' || c == '+'))
        .unwrap_or(rest.len());
    rest[..end].parse().ok()
}

fn json_bool_field(text: &str, field: &str) -> bool {
    let needle = format!("\"{field}\"");
    if let Some(at) = text.find(&needle) {
        let rest = text[at + needle.len()..].trim_start();
        if let Some(rest) = rest.strip_prefix(':') {
            return rest.trim_start().starts_with("true");
        }
    }
    false
}

fn parse_json_string(s: &str) -> Option<(String, usize)> {
    let mut chars = s.char_indices();
    if chars.next()?.1 != '"' {
        return None;
    }
    let mut out = String::new();
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return Some((out, i + 1)),
            '\\' => match chars.next()?.1 {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => out.push('\r'),
                'b' => out.push('\u{0008}'),
                'f' => out.push('\u{000c}'),
                '/' => out.push('/'),
                'u' => {
                    let hex: String = chars.by_ref().take(4).map(|(_, c)| c).collect();
                    if let Some(ch) = u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                        out.push(ch);
                    }
                }
                other => out.push(other),
            },
            _ => out.push(c),
        }
    }
    None
}

/// Split the named top-level array into its object strings.
fn array_objects(json: &str, array: &str) -> Vec<String> {
    let needle = format!("\"{array}\"");
    let Some(at) = json.find(&needle) else {
        return Vec::new();
    };
    let Some(open) = json[at..].find('[') else {
        return Vec::new();
    };
    let body = &json[at + open..];
    let mut depth = 0i32;
    let mut in_str = false;
    let mut esc = false;
    let mut end = body.len();
    for (i, c) in body.char_indices() {
        if in_str {
            if esc {
                esc = false;
            } else if c == '\\' {
                esc = true;
            } else if c == '"' {
                in_str = false;
            }
            continue;
        }
        match c {
            '"' => in_str = true,
            '[' | '{' => depth += 1,
            ']' | '}' => {
                depth -= 1;
                if depth == 0 {
                    end = i + 1;
                    break;
                }
            }
            _ => {}
        }
    }
    let body = &body[..end];
    let mut objects = Vec::new();
    let mut rest = body;
    while let Some(open) = rest.find('{') {
        let obj = &rest[open..];
        let mut depth = 0i32;
        let mut in_str = false;
        let mut esc = false;
        let mut obj_end = obj.len();
        for (i, c) in obj.char_indices() {
            if in_str {
                if esc {
                    esc = false;
                } else if c == '\\' {
                    esc = true;
                } else if c == '"' {
                    in_str = false;
                }
                continue;
            }
            match c {
                '"' => in_str = true,
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        obj_end = i + 1;
                        break;
                    }
                }
                _ => {}
            }
        }
        objects.push(obj[..obj_end].to_string());
        rest = &rest[open + obj_end..];
    }
    objects
}

fn json_number_array(text: &str, field: &str) -> Vec<f64> {
    let needle = format!("\"{field}\"");
    let Some(at) = text.find(&needle) else {
        return Vec::new();
    };
    let Some(open) = text[at..].find('[') else {
        return Vec::new();
    };
    let body = &text[at + open + 1..];
    let Some(close) = body.find(']') else {
        return Vec::new();
    };
    body[..close]
        .split(',')
        .filter_map(|v| v.trim().parse::<f64>().ok())
        .collect()
}

fn json_escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

// --- document model and layout reconstruction (the Rust part) ---

#[derive(Debug, Clone)]
struct Line {
    page: u32,
    text: String,
    score: f64,
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
}

impl Line {
    fn height(&self) -> f64 {
        (self.y1 - self.y0).max(1.0)
    }
    fn y_center(&self) -> f64 {
        (self.y0 + self.y1) / 2.0
    }
}

struct Document {
    lines: Vec<Line>,
    markdown_pages: BTreeMap<u32, String>,
    page_count: u32,
    truncated: bool,
}

fn parse_document(json: &str) -> Document {
    let mut lines = Vec::new();
    for obj in array_objects(json, "lines") {
        let Some(text) = json_string_field(&obj, "text") else {
            continue;
        };
        if text.trim().is_empty() {
            continue;
        }
        let b = json_number_array(&obj, "box");
        let (x0, y0, x1, y1) = if b.len() >= 4 {
            (b[0], b[1], b[2], b[3])
        } else {
            (0.0, lines.len() as f64 * 20.0, 100.0, lines.len() as f64 * 20.0 + 16.0)
        };
        lines.push(Line {
            page: json_number_field(&obj, "page").unwrap_or(1.0) as u32,
            text: text.trim().to_string(),
            score: json_number_field(&obj, "score").unwrap_or(0.0),
            x0,
            y0,
            x1,
            y1,
        });
    }
    let mut markdown_pages = BTreeMap::new();
    for obj in array_objects(json, "markdown_pages") {
        if let (Some(page), Some(md)) = (
            json_number_field(&obj, "page"),
            json_string_field(&obj, "markdown"),
        ) {
            markdown_pages.insert(page as u32, md);
        }
    }
    Document {
        lines,
        markdown_pages,
        page_count: json_number_field(json, "page_count").unwrap_or(1.0) as u32,
        truncated: json_bool_field(json, "truncated"),
    }
}

/// Group one page's lines into visual rows (cells side by side on a row
/// are what become table columns).
fn rows_for_page(lines: &[Line]) -> Vec<Vec<Line>> {
    let mut sorted: Vec<Line> = lines.to_vec();
    sorted.sort_by(|a, b| {
        a.y_center()
            .partial_cmp(&b.y_center())
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.x0.partial_cmp(&b.x0).unwrap_or(std::cmp::Ordering::Equal))
    });
    let mut rows: Vec<Vec<Line>> = Vec::new();
    for line in sorted {
        let joined = match rows.last_mut() {
            Some(row) => {
                let ref_line = &row[0];
                let overlap = (ref_line.y1.min(line.y1) - ref_line.y0.max(line.y0)).max(0.0);
                let min_h = ref_line.height().min(line.height());
                if overlap > 0.5 * min_h
                    || (ref_line.y_center() - line.y_center()).abs() < 0.6 * min_h
                {
                    row.push(line.clone());
                    true
                } else {
                    false
                }
            }
            None => false,
        };
        if !joined {
            rows.push(vec![line]);
        }
    }
    for row in &mut rows {
        row.sort_by(|a, b| a.x0.partial_cmp(&b.x0).unwrap_or(std::cmp::Ordering::Equal));
    }
    rows
}

fn median_height(lines: &[Line]) -> f64 {
    if lines.is_empty() {
        return 16.0;
    }
    let mut hs: Vec<f64> = lines.iter().map(|l| l.height()).collect();
    hs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    hs[hs.len() / 2]
}

fn md_escape_cell(s: &str) -> String {
    s.replace('|', "\\|").replace('\n', " ")
}

fn csv_escape(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

/// Render one page of recognised lines as Markdown: headings by relative
/// type size, runs of multi-cell rows as tables, the rest as paragraphs.
fn page_markdown(lines: &[Line]) -> String {
    if lines.is_empty() {
        return String::new();
    }
    let rows = rows_for_page(lines);
    let med = median_height(lines);
    let mut out: Vec<String> = Vec::new();
    let mut para: Vec<String> = Vec::new();
    let mut prev_bottom: Option<f64> = None;
    let mut i = 0;
    let flush_para = |para: &mut Vec<String>, out: &mut Vec<String>| {
        if !para.is_empty() {
            out.push(para.join(" "));
            para.clear();
        }
    };
    while i < rows.len() {
        let row = &rows[i];
        // Table run: >=2 consecutive rows, each with >=2 cells, same count.
        if row.len() >= 2 {
            let cols = row.len();
            let mut j = i + 1;
            // A table's columns line up: each row's cell starts must sit
            // near the first row's, or it is just prose split in two.
            while j < rows.len()
                && rows[j].len() == cols
                && rows[j]
                    .iter()
                    .zip(row.iter())
                    .all(|(cell, head)| (cell.x0 - head.x0).abs() <= 64.0)
            {
                j += 1;
            }
            if j - i >= 2 {
                flush_para(&mut para, &mut out);
                let header: Vec<String> =
                    rows[i].iter().map(|c| md_escape_cell(&c.text)).collect();
                let mut table = vec![
                    format!("| {} |", header.join(" | ")),
                    format!("|{}|", vec![" --- "; cols].join("|")),
                ];
                for r in &rows[i + 1..j] {
                    let cells: Vec<String> =
                        r.iter().map(|c| md_escape_cell(&c.text)).collect();
                    table.push(format!("| {} |", cells.join(" | ")));
                }
                out.push(table.join("\n"));
                prev_bottom = rows[j - 1].iter().map(|c| c.y1).fold(None, |a: Option<f64>, y| {
                    Some(a.map_or(y, |v| v.max(y)))
                });
                i = j;
                continue;
            }
        }
        let text = row
            .iter()
            .map(|c| c.text.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        let h = row.iter().map(|c| c.height()).fold(0.0f64, f64::max);
        let top = row.iter().map(|c| c.y0).fold(f64::INFINITY, f64::min);
        if row.len() == 1 && h >= 1.6 * med && text.chars().count() <= 120 {
            flush_para(&mut para, &mut out);
            let level = if h >= 2.2 * med { "#" } else { "##" };
            out.push(format!("{level} {text}"));
        } else {
            if let Some(prev) = prev_bottom {
                if top - prev > 1.8 * med {
                    flush_para(&mut para, &mut out);
                }
            }
            para.push(text);
        }
        prev_bottom = Some(row.iter().map(|c| c.y1).fold(0.0f64, f64::max));
        i += 1;
    }
    flush_para(&mut para, &mut out);
    out.join("\n\n")
}

fn document_markdown(doc: &Document) -> String {
    let mut pages: Vec<u32> = doc.lines.iter().map(|l| l.page).collect();
    pages.extend(doc.markdown_pages.keys().copied());
    pages.sort_unstable();
    pages.dedup();
    if pages.is_empty() {
        pages.push(1);
    }
    let mut parts = Vec::new();
    for page in pages {
        if let Some(md) = doc.markdown_pages.get(&page) {
            parts.push(md.trim().to_string());
        } else {
            let lines: Vec<Line> =
                doc.lines.iter().filter(|l| l.page == page).cloned().collect();
            parts.push(page_markdown(&lines));
        }
    }
    let mut out = parts.join("\n\n---\n\n");
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out
}

fn document_text(doc: &Document) -> String {
    if !doc.markdown_pages.is_empty() && doc.lines.is_empty() {
        // Vision engine gave Markdown only: strip the obvious markup.
        let md = document_markdown(doc);
        let mut out = String::new();
        for line in md.lines() {
            let t = line.trim().trim_start_matches('#').trim();
            if t.starts_with("|---") || t.starts_with("| ---") {
                continue;
            }
            out.push_str(&t.replace('|', "\t"));
            out.push('\n');
        }
        return out;
    }
    let mut pages: Vec<u32> = doc.lines.iter().map(|l| l.page).collect();
    pages.sort_unstable();
    pages.dedup();
    let mut parts = Vec::new();
    for page in pages {
        let lines: Vec<Line> = doc.lines.iter().filter(|l| l.page == page).cloned().collect();
        let rows = rows_for_page(&lines);
        parts.push(
            rows.iter()
                .map(|r| {
                    r.iter()
                        .map(|c| c.text.as_str())
                        .collect::<Vec<_>>()
                        .join("\t")
                })
                .collect::<Vec<_>>()
                .join("\n"),
        );
    }
    let mut out = parts.join("\n\n");
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out
}

fn document_csv(doc: &Document) -> String {
    let mut pages: Vec<u32> = doc.lines.iter().map(|l| l.page).collect();
    pages.sort_unstable();
    pages.dedup();
    let mut out = String::new();
    for page in pages {
        let lines: Vec<Line> = doc.lines.iter().filter(|l| l.page == page).cloned().collect();
        for row in rows_for_page(&lines) {
            if row.len() >= 2 {
                out.push_str(
                    &row.iter()
                        .map(|c| csv_escape(&c.text))
                        .collect::<Vec<_>>()
                        .join(","),
                );
                out.push('\n');
            }
        }
    }
    if out.is_empty() {
        // No table-shaped rows: one recognised line per CSV row.
        for l in &doc.lines {
            out.push_str(&csv_escape(&l.text));
            out.push('\n');
        }
    }
    out
}

fn document_json(doc: &Document, file: &Path) -> String {
    let lines: Vec<String> = doc
        .lines
        .iter()
        .map(|l| {
            format!(
                "{{\"page\":{},\"text\":\"{}\",\"score\":{:.4},\"box\":[{:.0},{:.0},{:.0},{:.0}]}}",
                l.page,
                json_escape(&l.text),
                l.score,
                l.x0,
                l.y0,
                l.x1,
                l.y1
            )
        })
        .collect();
    format!(
        "{{\"file\":\"{}\",\"page_count\":{},\"truncated\":{},\"lines\":[{}],\"markdown\":\"{}\"}}\n",
        json_escape(&file.display().to_string()),
        doc.page_count,
        doc.truncated,
        lines.join(","),
        json_escape(document_markdown(doc).trim())
    )
}

fn render(doc: &Document, file: &Path, fmt: &str) -> String {
    match fmt {
        "md" => document_markdown(doc),
        "txt" => document_text(doc),
        "json" => document_json(doc, file),
        "csv" => document_csv(doc),
        _ => unreachable!(),
    }
}

// --- the local model runtime ---

/// Runner script written into the state dir and executed by the local
/// interpreter. It loads the OCR models, reads one file (rendering PDF
/// pages first), and prints one JSON object: recognised lines with
/// boxes and scores, or per-page Markdown from the vision engine.
/// Attribution for the underlying models is in ATTRIBUTION.md.
const RUNNER: &str = r#"
import argparse, json, os, sys, tempfile

def eprint(*a):
    print(*a, file=sys.stderr)

REC_MODELS = {
    "en": "en_PP-OCRv5_mobile_rec",
    "ch": "PP-OCRv5_mobile_rec",
    "japan": "PP-OCRv5_mobile_rec",
    "korean": "korean_PP-OCRv5_mobile_rec",
    "latin": "latin_PP-OCRv5_mobile_rec",
    "cyrillic": "cyrillic_PP-OCRv5_mobile_rec",
    "eslav": "eslav_PP-OCRv5_mobile_rec",
    "arabic": "arabic_PP-OCRv5_mobile_rec",
    "devanagari": "devanagari_PP-OCRv5_mobile_rec",
    "th": "th_PP-OCRv5_mobile_rec",
    "el": "el_PP-OCRv5_mobile_rec",
    "ta": "ta_PP-OCRv5_mobile_rec",
    "te": "te_PP-OCRv5_mobile_rec",
}

def page_images(path, max_pages):
    if not path.lower().endswith(".pdf"):
        return [path], 1, False, None
    import pypdfium2 as pdfium
    pdf = pdfium.PdfDocument(path)
    total = len(pdf)
    take = total if max_pages <= 0 else min(total, max_pages)
    tmp = tempfile.mkdtemp(prefix="diodorus-")
    images = []
    for i in range(take):
        page = pdf[i]
        bitmap = page.render(scale=200 / 72)
        out = os.path.join(tmp, "page-%04d.png" % (i + 1))
        bitmap.to_pil().save(out)
        images.append(out)
    return images, total, take < total, tmp

def box_of(res, idx):
    boxes = res.get("rec_boxes") if hasattr(res, "get") else None
    if boxes is not None and len(boxes) > idx:
        b = [float(v) for v in list(boxes[idx])[:4]]
        if len(b) == 4:
            return b
    polys = res.get("rec_polys") if hasattr(res, "get") else None
    if polys is not None and len(polys) > idx:
        pts = [(float(p[0]), float(p[1])) for p in polys[idx]]
        xs = [p[0] for p in pts]; ys = [p[1] for p in pts]
        return [min(xs), min(ys), max(xs), max(ys)]
    return [0.0, idx * 20.0, 100.0, idx * 20.0 + 16.0]

def run_lines(images, lang, tier):
    from paddleocr import PaddleOCR
    if tier == "server":
        det = "PP-OCRv5_server_det"
        rec = "PP-OCRv5_server_rec" if lang in ("en", "ch", "japan") else REC_MODELS[lang]
    else:
        det = "PP-OCRv5_mobile_det"
        rec = REC_MODELS[lang]
    ocr = PaddleOCR(
        text_detection_model_name=det,
        text_recognition_model_name=rec,
        use_doc_orientation_classify=True,
        use_doc_unwarping=False,  # flat pages: unwarping clips edges; vision engine handles warped photos
        use_textline_orientation=True,
    )
    lines = []
    for page_no, image in enumerate(images, 1):
        for res in ocr.predict(image):
            texts = list(res.get("rec_texts") or [])
            scores = list(res.get("rec_scores") or [])
            for i, text in enumerate(texts):
                lines.append({
                    "page": page_no,
                    "text": str(text),
                    "score": float(scores[i]) if i < len(scores) else 0.0,
                    "box": box_of(res, i),
                })
    return lines

def markdown_of(res):
    md = None
    try:
        md = res.markdown
    except Exception:
        md = None
    if md is None and hasattr(res, "get"):
        md = res.get("markdown")
    if isinstance(md, dict):
        for key in ("markdown_texts", "markdown_text", "text"):
            if md.get(key):
                return str(md[key])
    if isinstance(md, str) and md.strip():
        return md
    # Fall back to the structure result's own Markdown dump.
    tmp = tempfile.mkdtemp(prefix="diodorus-md-")
    try:
        res.save_to_markdown(save_path=tmp)
        for root, _dirs, files in os.walk(tmp):
            for name in sorted(files):
                if name.endswith(".md"):
                    with open(os.path.join(root, name), encoding="utf-8") as fh:
                        return fh.read()
    except Exception as exc:
        eprint("markdown export failed:", exc)
    return ""

def run_vision(images):
    from paddleocr import PaddleOCRVL
    pipeline = PaddleOCRVL()
    pages = []
    for page_no, image in enumerate(images, 1):
        md_parts = []
        for res in pipeline.predict(image):
            md = markdown_of(res)
            if md.strip():
                md_parts.append(md.strip())
        pages.append({"page": page_no, "markdown": "\n\n".join(md_parts)})
    return pages

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--input", required=True)
    ap.add_argument("--lang", default="en")
    ap.add_argument("--tier", default="mobile")
    ap.add_argument("--engine", default="lines")
    ap.add_argument("--max-pages", type=int, default=0)
    args = ap.parse_args()
    images, total, truncated, _tmp = page_images(args.input, args.max_pages)
    out = {"lines": [], "markdown_pages": [], "page_count": total,
           "truncated": truncated}
    if args.engine == "vl":
        out["markdown_pages"] = run_vision(images)
    else:
        out["lines"] = run_lines(images, args.lang, args.tier)
    json.dump(out, sys.stdout, ensure_ascii=False)
    sys.stdout.write("\n")

if __name__ == "__main__":
    main()
"#;

fn run_runtime(
    file: &Path,
    lang: &str,
    tier: &str,
    engine: &str,
    max_pages: u32,
) -> Result<Document, String> {
    let mut cmd;
    if let Ok(runtime) = env::var("DIODORUS_RUNTIME") {
        // Stand-in runtime for tests and alternative local engines: same
        // arguments, same JSON on stdout.
        cmd = Command::new(&runtime);
    } else {
        let runner = state_dir().join("runner.py");
        let _ = fs::write(&runner, RUNNER);
        let python = env::var("DIODORUS_PYTHON").unwrap_or_else(|_| "python3".to_string());
        cmd = Command::new(&python);
        cmd.arg(&runner);
    }
    cmd.arg("--input")
        .arg(file)
        .arg("--lang")
        .arg(lang)
        .arg("--tier")
        .arg(tier)
        .arg("--engine")
        .arg(engine)
        .arg("--max-pages")
        .arg(max_pages.to_string());
    let output = cmd.output().map_err(|e| {
        format!(
            "The OCR runtime is not installed ({e}).\nInstall it with:  diodorus setup"
        )
    })?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let tail: Vec<&str> = stderr.lines().rev().take(12).collect();
        let tail: Vec<&str> = tail.into_iter().rev().collect();
        return Err(format!(
            "OCR failed on {}.\n{}\nIf the runtime is missing, install it with:  diodorus setup",
            file.display(),
            tail.join("\n")
        ));
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    // The runtime may print log lines before the JSON object; take the
    // last line that looks like our document object.
    let json_line = stdout
        .lines()
        .rev()
        .find(|l| l.trim_start().starts_with('{') && l.contains("\"lines\""))
        .unwrap_or("");
    if json_line.is_empty() {
        return Err(format!(
            "OCR runtime returned no readable result for {}.",
            file.display()
        ));
    }
    Ok(parse_document(json_line))
}

fn collect_inputs(inputs: &[String]) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    for raw in inputs {
        let p = PathBuf::from(raw);
        if p.is_dir() {
            let mut entries: Vec<PathBuf> = fs::read_dir(&p)
                .map_err(|e| format!("Cannot read folder {raw}: {e}"))?
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|f| {
                    f.extension()
                        .and_then(|x| x.to_str())
                        .map(|x| DOC_EXTS.contains(&x.to_lowercase().as_str()))
                        .unwrap_or(false)
                })
                .collect();
            entries.sort();
            files.extend(entries);
        } else if p.exists() {
            files.push(p);
        } else {
            return Err(format!("No such file: {raw}"));
        }
    }
    Ok(files)
}

fn usage() {
    println!(
        "Diodorus {VERSION} — OCR for PDFs and photos: Markdown, tables, JSON\n\nUSAGE:\n  diodorus setup                     fetch the OCR runtime and light model (~21 MB)\n  diodorus setup --vision            also fetch the document vision engine (Pro, large)\n  diodorus ocr FILE                  free demo: one file, Markdown, 3 files/day, 3 pages\n  diodorus ocr scan.pdf -o scan.md\n  diodorus ocr photo.jpg --format txt\n  diodorus unlock CODE               unlock Pro (US$9/month)\n  diodorus status\n\nPRO:\n  diodorus ocr invoices/ --format json --output-dir out/\n  diodorus ocr report.pdf --format csv -o tables.csv\n  diodorus ocr report.pdf --tier server        high-accuracy tier\n  diodorus ocr report.pdf --engine vl          document vision engine: layout, tables, formulas\n  diodorus ocr lettre.png --lang latin         en ch japan korean latin cyrillic eslav\n                                               arabic devanagari th el ta te\n\nPro is US$9/month: batch, unlimited pages, JSON/CSV, server tier,\nvision engine, every language, no daily limit.\nSupport: amexsimoes@gmail.com"
    );
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    exit(run(&args));
}

fn run(args: &[String]) -> i32 {
    match args.first().map(|s| s.as_str()) {
        Some("--version") | Some("-V") => {
            println!("diodorus {VERSION}");
            0
        }
        Some("setup") => setup(args.iter().any(|a| a == "--vision")),
        Some("unlock") => {
            let Some(code) = args.get(1) else {
                eprintln!("Usage: diodorus unlock CODE");
                return 2;
            };
            match code_month(code) {
                None => {
                    eprintln!("That code is not recognised.");
                    2
                }
                Some(month) if month < this_month().as_str() => {
                    eprintln!("That code expired at the end of {month}.");
                    2
                }
                Some(month) => {
                    let _ = fs::write(
                        state_dir().join("pro.json"),
                        format!(
                            "{{\"month\":\"{month}\",\"code_sha256\":\"{}\"}}",
                            sha256_hex(code.trim().to_uppercase().as_bytes())
                        ),
                    );
                    println!("Diodorus Pro unlocked through the end of {month}. Thank you.");
                    0
                }
            }
        }
        Some("status") => {
            match pro_month() {
                Some(month) => println!("Pro: unlocked through the end of {month}."),
                None => {
                    println!(
                        "Free demo: {}/{FREE_FILES_PER_DAY} files used today. Pro is US$9/month (batch, unlimited pages, JSON/CSV, server tier, vision engine, every language, no daily limit).",
                        free_used_today()
                    );
                    println!("{}", upsell("Pro"));
                }
            }
            0
        }
        Some("ocr") => ocr(&args[1..]),
        _ => {
            usage();
            0
        }
    }
}

fn setup(vision: bool) -> i32 {
    println!("Fetching the OCR runtime and models (one-time download)...");
    let python = env::var("DIODORUS_PYTHON").unwrap_or_else(|_| "python3".to_string());
    // Pinned: the runtime/framework pairing verified for the 3.x line;
    // see ATTRIBUTION.md for what is being installed and its licence.
    let ocr_pkg = if vision {
        "paddleocr[doc-parser]==3.8.0"
    } else {
        "paddleocr==3.8.0"
    };
    match Command::new(&python)
        .args([
            "-m",
            "pip",
            "install",
            "-U",
            "paddlepaddle==3.2.0",
            ocr_pkg,
            "pypdfium2",
        ])
        .status()
    {
        Ok(status) if status.success() => {
            println!("Done. The light model (~21 MB) downloads on first use.");
            println!("Try:  diodorus ocr your-scan.pdf -o your-scan.md");
            0
        }
        Ok(status) => status.code().unwrap_or(1),
        Err(e) => {
            eprintln!("Could not run {python}: {e}");
            1
        }
    }
}

fn ocr(args: &[String]) -> i32 {
    let mut inputs: Vec<String> = Vec::new();
    let mut fmt = "md".to_string();
    let mut lang = "en".to_string();
    let mut tier = "mobile".to_string();
    let mut engine = "lines".to_string();
    let mut output: Option<String> = None;
    let mut output_dir: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--format" => {
                i += 1;
                match args.get(i).map(|s| s.as_str()) {
                    Some(f @ ("md" | "txt" | "json" | "csv")) => fmt = f.to_string(),
                    _ => {
                        eprintln!("--format must be md, txt, json or csv");
                        return 2;
                    }
                }
            }
            "--lang" => {
                i += 1;
                match args.get(i) {
                    Some(l) if LANGS.contains(&l.as_str()) => lang = l.clone(),
                    _ => {
                        eprintln!("--lang must be one of: {}", LANGS.join(" "));
                        return 2;
                    }
                }
            }
            "--tier" => {
                i += 1;
                match args.get(i).map(|s| s.as_str()) {
                    Some(t @ ("mobile" | "server")) => tier = t.to_string(),
                    _ => {
                        eprintln!("--tier must be mobile or server");
                        return 2;
                    }
                }
            }
            "--engine" => {
                i += 1;
                match args.get(i).map(|s| s.as_str()) {
                    Some("vl") => engine = "vl".to_string(),
                    Some("lines") => engine = "lines".to_string(),
                    _ => {
                        eprintln!("--engine must be lines or vl");
                        return 2;
                    }
                }
            }
            "-o" | "--output" => {
                i += 1;
                output = args.get(i).cloned();
            }
            "--output-dir" => {
                i += 1;
                output_dir = args.get(i).cloned();
            }
            other => inputs.push(other.to_string()),
        }
        i += 1;
    }
    if inputs.is_empty() {
        eprintln!("Usage: diodorus ocr FILE [--format md|txt|json|csv] [-o out.md]");
        return 2;
    }
    let files = match collect_inputs(&inputs) {
        Ok(f) if !f.is_empty() => f,
        Ok(_) => {
            eprintln!("No PDF or image files found.");
            return 2;
        }
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };

    let pro = is_pro();
    if !pro {
        if files.len() > 1 || output_dir.is_some() {
            eprintln!("{}", upsell("Batch OCR"));
            return 3;
        }
        if fmt == "json" || fmt == "csv" {
            eprintln!("{}", upsell("JSON and CSV export"));
            return 3;
        }
        if tier == "server" {
            eprintln!("{}", upsell("The high-accuracy tier"));
            return 3;
        }
        if engine == "vl" {
            eprintln!("{}", upsell("The document vision engine"));
            return 3;
        }
        if lang != "en" {
            eprintln!("{}", upsell("Languages beyond English"));
            return 3;
        }
        if free_used_today() >= FREE_FILES_PER_DAY {
            eprintln!("Free demo limit reached: {FREE_FILES_PER_DAY} files a day.");
            eprintln!("{}", upsell("Unlimited OCR"));
            return 3;
        }
    }

    if let Some(dir) = &output_dir {
        let _ = fs::create_dir_all(dir);
    }
    let max_pages = if pro { 0 } else { FREE_MAX_PAGES };
    for file in &files {
        let doc = match run_runtime(file, &lang, &tier, &engine, max_pages) {
            Ok(d) => d,
            Err(e) => {
                eprintln!("{e}");
                return 1;
            }
        };
        if doc.truncated {
            eprintln!(
                "Note: {} has {} pages; the free demo reads the first {FREE_MAX_PAGES}. Pro reads them all.",
                file.display(),
                doc.page_count
            );
        }
        let rendered = render(&doc, file, &fmt);
        if let Some(dir) = &output_dir {
            let stem = file.file_stem().unwrap_or_default().to_string_lossy();
            let dest = Path::new(dir).join(format!("{stem}.{fmt}"));
            if let Err(e) = fs::write(&dest, &rendered) {
                eprintln!("Cannot write {}: {e}", dest.display());
                return 1;
            }
            eprintln!("{} -> {}", file.display(), dest.display());
        } else if let Some(out) = &output {
            if let Err(e) = fs::write(out, &rendered) {
                eprintln!("Cannot write {out}: {e}");
                return 1;
            }
            eprintln!("Wrote {out}");
        } else {
            print!("{rendered}");
        }
        if !pro {
            record_free_file();
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(text: &str, x0: f64, y0: f64, x1: f64, y1: f64) -> Line {
        Line {
            page: 1,
            text: text.to_string(),
            score: 0.99,
            x0,
            y0,
            x1,
            y1,
        }
    }

    #[test]
    fn sha256_known_vectors() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn unknown_code_rejected() {
        assert!(code_month("DIO-NOPE-NOPE-NOPE").is_none());
        assert_eq!(CODE_HASHES.len(), 25);
    }

    #[test]
    fn upsell_names_price_and_support() {
        let u = upsell("Batch OCR");
        assert!(u.contains("US$9/month"));
        assert!(u.contains("amexsimoes@gmail.com"));
    }

    #[test]
    fn parse_runtime_json() {
        let json = r#"{"lines":[{"page":1,"text":"Invoice 42","score":0.98,"box":[10,10,200,40]},{"page":2,"text":"Total $9","score":0.9,"box":[10,10,200,30]}],"markdown_pages":[],"page_count":2,"truncated":false}"#;
        let doc = parse_document(json);
        assert_eq!(doc.lines.len(), 2);
        assert_eq!(doc.lines[1].page, 2);
        assert_eq!(doc.page_count, 2);
        assert!(!doc.truncated);
    }

    #[test]
    fn markdown_heading_paragraph_and_table() {
        let lines = vec![
            line("Quarterly Report", 10.0, 0.0, 400.0, 44.0), // big type
            line("Revenue grew in every region", 10.0, 70.0, 500.0, 90.0),
            line("and costs fell again.", 10.0, 96.0, 500.0, 116.0),
            line("Item", 10.0, 160.0, 120.0, 180.0),
            line("Qty", 200.0, 160.0, 260.0, 180.0),
            line("Price", 320.0, 160.0, 400.0, 180.0),
            line("Corn", 10.0, 190.0, 120.0, 210.0),
            line("12", 200.0, 190.0, 260.0, 210.0),
            line("$9", 320.0, 190.0, 400.0, 210.0),
            line("Oil", 10.0, 220.0, 120.0, 240.0),
            line("3", 200.0, 220.0, 260.0, 240.0),
            line("$4", 320.0, 220.0, 400.0, 240.0),
        ];
        let md = page_markdown(&lines);
        assert!(md.contains("# Quarterly Report"), "{md}");
        assert!(md.contains("Revenue grew in every region and costs fell again."), "{md}");
        assert!(md.contains("| Item | Qty | Price |\n| --- | --- | --- |\n| Corn | 12 | $9 |"), "{md}");
        assert!(md.contains("| Corn | 12 | $9 |"), "{md}");
    }

    #[test]
    fn split_prose_is_not_a_table() {
        let lines = vec![
            line("Quarterly", 60.0, 0.0, 300.0, 50.0),
            line("Report", 320.0, 0.0, 500.0, 50.0),
            line("Revenue", 60.0, 70.0, 200.0, 110.0),
            line("grew in every region", 220.0, 70.0, 600.0, 110.0),
        ];
        let md = page_markdown(&lines);
        assert!(!md.contains("| ---"), "{md}");
    }

    #[test]
    fn csv_and_json_render() {
        let doc = Document {
            lines: vec![
                line("Name", 10.0, 0.0, 100.0, 20.0),
                line("Note", 200.0, 0.0, 300.0, 20.0),
                line("Corn, gold", 10.0, 30.0, 100.0, 50.0),
                line("said \"hi\"", 200.0, 30.0, 300.0, 50.0),
            ],
            markdown_pages: BTreeMap::new(),
            page_count: 1,
            truncated: false,
        };
        let csv = document_csv(&doc);
        assert!(csv.contains("\"Corn, gold\",\"said \"\"hi\"\"\""), "{csv}");
        let json = document_json(&doc, Path::new("a.pdf"));
        assert!(json.contains("\"score\":0.9900"), "{json}");
        assert!(json.contains("\"markdown\""), "{json}");
    }

    #[test]
    fn vision_markdown_passthrough() {
        let mut md = BTreeMap::new();
        md.insert(1u32, "# Title\n\n| A | B |\n| --- | --- |\n| 1 | 2 |".to_string());
        let doc = Document {
            lines: Vec::new(),
            markdown_pages: md,
            page_count: 1,
            truncated: false,
        };
        assert!(document_markdown(&doc).contains("| A | B |"));
        assert!(document_text(&doc).contains("Title"));
    }
}
