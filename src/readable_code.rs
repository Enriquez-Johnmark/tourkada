/// Letters and digits that nobody confuses on paper or on the phone, so there is no 0, O, 1, I or L.
pub const LETTERS: &str = "23456789ABCDEFGHJKMNPQRSTUVWXYZ";

/// A random code that a person can copy by hand.
pub fn generate(length: usize) -> String {
    pick(LETTERS, length)
}

/// A random number to type, such as "042917".
pub fn digits(length: usize) -> String {
    pick("0123456789", length)
}

fn pick(letters: &str, length: usize) -> String {
    let mut code = String::new();

    while code.len() < length {
        code.extend(
            laravel::str::random(length * 2)
                .chars()
                .filter(|letter| letters.contains(*letter))
                .take(length - code.len()),
        );
    }

    code
}
