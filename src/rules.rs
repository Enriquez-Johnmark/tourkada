use laravel::time::civil::Date;
use laravel::validation::{Field, InputValue, RuleError, ValidationRule};

use crate::actions::gift_vouchers;
use crate::{countries, philippine_time};

/// A phone number from any country, however it is written.
pub struct PhoneNumber;

impl ValidationRule for PhoneNumber {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let digits = field
            .value
            .and_then(|value| value.as_str())
            .map_or(0, |number| number.chars().filter(char::is_ascii_digit).count());

        if digits < 5 {
            return Err(field.reject("Enter a phone number with its country code, such as +63 917 555 0101."));
        }

        Ok(())
    }
}

pub struct Country;

impl ValidationRule for Country {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let code = field.value.and_then(|value| value.as_str()).unwrap_or_default();

        if countries::name_of(code).is_some() {
            Ok(())
        } else {
            Err(field.reject("Choose a country from the list."))
        }
    }
}

/// What a gift voucher can be worth.
pub struct VoucherAmount;

impl ValidationRule for VoucherAmount {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let amount: i64 = field
            .value
            .and_then(|value| value.deserialize().ok())
            .unwrap_or_default();

        if (gift_vouchers::LEAST_CENTAVOS..=gift_vouchers::MOST_CENTAVOS).contains(&amount) {
            Ok(())
        } else {
            Err(field.reject("Choose an amount from ₱500 to ₱100,000."))
        }
    }
}

/// A day on which someone alive today can have been born.
pub struct Birthday;

impl ValidationRule for Birthday {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let day = field
            .value
            .and_then(|value| value.as_str())
            .and_then(|text| text.parse::<Date>().ok());
        let today = philippine_time::today().unwrap_or_default();

        if day.is_none_or(|day| day.year() < 1900 || day > today) {
            return Err(field.reject("Enter the guest's date of birth."));
        }

        Ok(())
    }
}

/// Rows of cancellation fees that cover every day and never get cheaper as the trip comes closer.
pub struct FeeTable;

impl ValidationRule for FeeTable {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        // The rules on each row report a number that is missing or isn't one...
        let rows: Option<Vec<(i64, i64)>> = field.value.and_then(|value| value.as_array()).and_then(|rows| {
            rows.iter()
                .map(|row| {
                    let row = row.as_object()?;

                    Some((whole(row.get("days_before")?)?, whole(row.get("percent")?)?))
                })
                .collect()
        });
        let Some(rows) = rows else {
            return Ok(());
        };

        if rows.last().is_none_or(|(days, _)| *days != 0) {
            return Err(field.reject("The last row must be for the day of the trip."));
        }

        if rows.windows(2).any(|pair| pair[0].0 <= pair[1].0) {
            return Err(field.reject("Use each number of days once, with the most days first."));
        }

        if rows.windows(2).any(|pair| pair[0].1 > pair[1].1) {
            return Err(field.reject("The fee can't go down as the trip comes closer."));
        }

        Ok(())
    }
}

/// A whole number, which a plain form sends as text.
fn whole(value: &InputValue) -> Option<i64> {
    match value.as_str() {
        Some(text) => text.trim().parse().ok(),
        None => value.as_number()?.as_i64(),
    }
}

/// White text sits on the brand color and the color is used for text on white, so it can't be pale.
pub struct ReadableColor;

impl ValidationRule for ReadableColor {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(color) = field
            .value
            .and_then(|value| value.as_str())
            .filter(|color| !color.is_empty())
        else {
            return Ok(());
        };

        match contrast_with_white(color) {
            None => Err(field.reject("Enter a color such as #9b2c1f.")),
            Some(contrast) if contrast < 4.5 => {
                Err(field.reject("This color is too light to read with white text. Choose a darker one."))
            }
            Some(_) => Ok(()),
        }
    }
}

/// The WCAG contrast ratio, from 1 to 21.
fn contrast_with_white(color: &str) -> Option<f64> {
    let digits = color
        .strip_prefix('#')
        .filter(|digits| digits.len() == 6 && digits.bytes().all(|byte| byte.is_ascii_hexdigit()))?;
    let rgb = u32::from_str_radix(digits, 16).ok()?;
    let linear = |shift: u32| {
        let channel = f64::from((rgb >> shift) & 0xff) / 255.0;

        if channel <= 0.04045 {
            channel / 12.92
        } else {
            ((channel + 0.055) / 1.055).powf(2.4)
        }
    };
    let luminance = 0.2126 * linear(16) + 0.7152 * linear(8) + 0.0722 * linear(0);

    Some(1.05 / (luminance + 0.05))
}

/// A Philippine tax number, whose last digits are the code of the branch.
pub struct TaxNumber;

impl ValidationRule for TaxNumber {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let number = field.value.and_then(|value| value.as_str()).unwrap_or_default();

        if tax_number(number).is_some() {
            Ok(())
        } else {
            Err(field.reject("Enter the TIN as on your BIR certificate, such as 123-456-789-00000."))
        }
    }
}

/// A TIN as the BIR writes it, such as 123-456-789-00000. The head office has the code 00000. `None` when it isn't one.
pub fn tax_number(text: &str) -> Option<String> {
    let mut digits = String::new();

    for letter in text.trim().chars() {
        match letter {
            '0'..='9' => digits.push(letter),
            '-' | ' ' | '.' => {}
            _ => return None,
        }
    }

    // Older certificates have a shorter code for the branch, or none...
    if !matches!(digits.len(), 9 | 12..=14) {
        return None;
    }

    let (person, branch) = digits.split_at(9);

    Some(format!(
        "{}-{}-{}-{branch:0>5}",
        &person[..3],
        &person[3..6],
        &person[6..]
    ))
}
