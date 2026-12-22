use laravel::validation::{Field, RuleError, ValidationRule};

/// Two-letter codes of the world's countries and territories (ISO 3166-1).
pub const COUNTRIES: &str = "AD AE AF AG AI AL AM AO AQ AR AS AT AU AW AX AZ BA BB BD BE BF BG BH BI BJ BL BM BN BO BQ BR BS BT \
    BV BW BY BZ CA CC CD CF CG CH CI CK CL CM CN CO CR CU CV CW CX CY CZ DE DJ DK DM DO DZ EC EE EG EH ER ES ET FI FJ FK \
    FM FO FR GA GB GD GE GF GG GH GI GL GM GN GP GQ GR GS GT GU GW GY HK HM HN HR HT HU ID IE IL IM IN IO IQ IR IS IT JE \
    JM JO JP KE KG KH KI KM KN KP KR KW KY KZ LA LB LC LI LK LR LS LT LU LV LY MA MC MD ME MF MG MH MK ML MM MN MO MP MQ \
    MR MS MT MU MV MW MX MY MZ NA NC NE NF NG NI NL NO NP NR NU NZ OM PA PE PF PG PH PK PL PM PN PR PS PT PW PY QA RE RO \
    RS RU RW SA SB SC SD SE SG SH SI SJ SK SL SM SN SO SR SS ST SV SX SY SZ TC TD TF TG TH TJ TK TL TM TN TO TR TT TV TW \
    TZ UA UG UM US UY UZ VA VC VE VG VI VN VU WF WS YE YT ZA ZM ZW";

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

        if COUNTRIES.split_whitespace().any(|country| country == code) {
            Ok(())
        } else {
            Err(field.reject("Choose a country from the list."))
        }
    }
}
