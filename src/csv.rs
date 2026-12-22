use laravel::http::Download;

/// A spreadsheet file of these rows.
pub fn download(name: String, rows: &str) -> Download {
    // Excel reads the file as UTF-8 only when it starts with this mark, and names here use many alphabets...
    Download::new(name, format!("\u{feff}{rows}"))
}

pub fn row<const N: usize>(values: [&str; N]) -> String {
    let cells = values.map(cell);

    format!("{}\r\n", cells.join(","))
}

/// A spreadsheet runs a value that starts like a formula, and a guest could type one. An apostrophe makes it plain text.
fn cell(value: &str) -> String {
    let is_phone = value
        .chars()
        .all(|letter| letter.is_ascii_digit() || matches!(letter, '+' | '-' | ' ' | '(' | ')'));
    let guard = if value.starts_with(['=', '+', '-', '@', '\t', '\r']) && !is_phone {
        "'"
    } else {
        ""
    };

    format!("\"{guard}{}\"", value.replace('"', "\"\""))
}
