/// A size in binary units: one decimal place below 10, none from 10 up.
pub fn human(bytes: u64) -> String {
    const UNITS: [&str; 6] = ["K", "M", "G", "T", "P", "E"];
    if bytes < 1024 {
        return format!("{bytes}B");
    }
    let mut value = bytes as f64 / 1024.0;
    let mut unit = 0;
    while value.round() >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if value < 9.95 {
        format!("{value:.1}{}", UNITS[unit])
    } else {
        format!("{value:.0}{}", UNITS[unit])
    }
}

#[cfg(test)]
mod tests {
    use super::human;

    const K: u64 = 1024;
    const M: u64 = K * K;
    const G: u64 = M * K;

    #[test]
    fn sizes_below_a_kibibyte_are_in_bytes() {
        assert_eq!(human(0), "0B");
        assert_eq!(human(1023), "1023B");
    }

    #[test]
    fn sizes_below_ten_units_have_one_decimal_place() {
        assert_eq!(human(K), "1.0K");
        assert_eq!(human(K + K / 2), "1.5K");
        assert_eq!(human(3 * G + 4 * G / 10), "3.4G");
    }

    #[test]
    fn sizes_from_ten_units_up_have_no_decimal_place() {
        assert_eq!(human(10 * K), "10K");
        assert_eq!(human(212 * M), "212M");
        assert_eq!(human(38 * G + G / 5), "38G");
    }

    #[test]
    fn a_size_that_rounds_to_1024_moves_to_the_next_unit() {
        assert_eq!(human(M - 1), "1.0M");
        assert_eq!(human(G - 1), "1.0G");
    }
}
