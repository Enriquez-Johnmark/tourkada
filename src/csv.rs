use laravel::http::Download;

pub fn download(name: String, rows: &str) -> Download {
    Download::new(name, file(rows))
}

/// Excel reads a file as UTF-8 only when it starts with this mark, and names here use many alphabets.
pub fn file(rows: &str) -> String {
    format!("\u{feff}{rows}")
}

pub fn row(values: impl IntoIterator<Item = impl AsRef<str>>) -> String {
    let cells: Vec<String> = values.into_iter().map(|value| cell(value.as_ref())).collect();

    format!("{}\r\n", cells.join(","))
}

/// A spreadsheet runs a value that starts like a formula, and a guest could type one. An apostrophe makes it plain text.
fn cell(value: &str) -> String {
    let is_number = value
        .chars()
        .all(|letter| letter.is_ascii_digit() || matches!(letter, '+' | '-' | ' ' | '(' | ')' | '.'));
    let guard = if value.starts_with(['=', '+', '-', '@', '\t', '\r']) && !is_number {
        "'"
    } else {
        ""
    };

    format!("\"{guard}{}\"", value.replace('"', "\"\""))
}
