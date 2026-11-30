//! Human-readable big-number and rate formatting helpers.

const SUFFIXES: [&str; 5] = ["K", "M", "B", "T", "Qa"];
const THRESHOLDS: [f64; 5] = [1e3, 1e6, 1e9, 1e12, 1e15];

/// Formats a non-negative energy/cost value into compact display text.
///
/// Values `<= 0.0` or `NaN` format as `"0"`. Positive infinity formats as `"inf"`.
/// Values `< 1_000` display as rounded integers, `1e3..1e18` use `K/M/B/T/Qa`
/// with two decimal places, and `>= 1e18` use scientific notation (`1.23e18`).
pub fn format_number(value: f64) -> String {
    if value.is_nan() || value <= 0.0 {
        return "0".to_string();
    }
    if value.is_infinite() {
        return "inf".to_string();
    }

    let rounded = value.round();
    if rounded < 1_000.0 {
        return format!("{rounded:.0}");
    }

    for (idx, (&threshold, &suffix)) in THRESHOLDS.iter().zip(SUFFIXES.iter()).enumerate() {
        let next_threshold = if idx + 1 < THRESHOLDS.len() {
            THRESHOLDS[idx + 1]
        } else {
            1e18
        };
        if value < next_threshold {
            let scaled = value / threshold;
            // Promote to the next tier if 2-decimal rounding would hit 1000.00.
            if (scaled * 100.0).round() < 100_000.0 {
                return format!("{scaled:.2}{suffix}");
            }
        }
    }

    format!("{value:.2e}")
}

/// Formats an energy-per-second rate into compact display text with `/s`.
pub fn format_rate(value: f64) -> String {
    if value.is_nan() || value <= 0.0 {
        return "0.0/s".to_string();
    }
    if value.is_infinite() {
        return "inf/s".to_string();
    }
    if value < 100.0 {
        let one_decimal = (value * 10.0).round() / 10.0;
        if one_decimal < 100.0 {
            return format!("{one_decimal:.1}/s");
        }
    }
    format!("{}/s", format_number(value))
}

/// Formats an altitude in meters into compact human-readable text.
///
/// Values `<= 0.0` or `NaN` format as `"0.0m"`.
/// - `< 100.0`: 1 decimal place (`"14.6m"`)
/// - `100.0..1_000.0`: rounded integer (`"245m"`)
/// - `1_000.0..1_000_000.0`: kilometers with 2 decimals (`"1.45km"`)
/// - `1e6..1e9`: megameters (`"2.50Mm"`)
/// - `1e9..1e12`: gigameters (`"10.00Gm"`)
/// - `1e12..1e15`: terameters (`"2.50Tm"`)
/// - `>= 1e15`: scientific notation (`"1.50e15m"`)
pub fn format_altitude(meters: f64) -> String {
    if meters.is_nan() || meters <= 0.0 {
        return "0.0m".to_string();
    }
    if meters.is_infinite() {
        return "infm".to_string();
    }
    if meters < 100.0 {
        let one_decimal = (meters * 10.0).round() / 10.0;
        if one_decimal < 100.0 {
            return format!("{one_decimal:.1}m");
        }
    }
    if meters < 1_000.0 {
        let rounded = meters.round();
        if rounded < 1_000.0 {
            return format!("{rounded:.0}m");
        }
    }
    if meters < 1_000_000.0 {
        let km = meters / 1_000.0;
        if (km * 100.0).round() < 100_000.0 {
            return format!("{km:.2}km");
        }
    }
    if meters < 1_000_000_000.0 {
        let mm = meters / 1_000_000.0;
        if (mm * 100.0).round() < 100_000.0 {
            return format!("{mm:.2}Mm");
        }
    }
    if meters < 1_000_000_000_000.0 {
        let gm = meters / 1_000_000_000.0;
        if (gm * 100.0).round() < 100_000.0 {
            return format!("{gm:.2}Gm");
        }
    }
    if meters < 1_000_000_000_000_000.0 {
        let tm = meters / 1_000_000_000_000.0;
        if (tm * 100.0).round() < 100_000.0 {
            return format!("{tm:.2}Tm");
        }
    }
    format!("{meters:.2e}m")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_number_handles_edge_cases_and_tiers() {
        assert_eq!(format_number(0.0), "0");
        assert_eq!(format_number(-5.0), "0");
        assert_eq!(format_number(f64::NAN), "0");
        assert_eq!(format_number(f64::NEG_INFINITY), "0");
        assert_eq!(format_number(f64::INFINITY), "inf");

        assert_eq!(format_number(42.0), "42");
        assert_eq!(format_number(999.0), "999");
        assert_eq!(format_number(999.6), "1.00K");
        assert_eq!(format_number(1_250.0), "1.25K");
        assert_eq!(format_number(4_800_000.0), "4.80M");
        assert_eq!(format_number(3_500_000_000.0), "3.50B");
        assert_eq!(format_number(7_250_000_000_000.0), "7.25T");
        assert_eq!(format_number(9_100_000_000_000_000.0), "9.10Qa");
        assert_eq!(format_number(1e18), "1.00e18");
        assert_eq!(format_number(1.234e18), "1.23e18");
    }

    #[test]
    fn format_rate_handles_low_and_high_rates() {
        assert_eq!(format_rate(0.0), "0.0/s");
        assert_eq!(format_rate(-3.2), "0.0/s");
        assert_rate_eq(f64::NAN, "0.0/s");
        assert_eq!(format_rate(f64::INFINITY), "inf/s");
        assert_eq!(format_rate(1.4), "1.4/s");
        assert_eq!(format_rate(99.9), "99.9/s");
        assert_eq!(format_rate(100.0), "100/s");
        assert_eq!(format_rate(1_250.0), "1.25K/s");
    }

    fn assert_rate_eq(val: f64, expected: &str) {
        assert_eq!(format_rate(val), expected);
    }

    #[test]
    fn format_altitude_handles_ranges_and_edge_cases() {
        assert_eq!(format_altitude(0.0), "0.0m");
        assert_eq!(format_altitude(-12.5), "0.0m");
        assert_eq!(format_altitude(f64::NAN), "0.0m");
        assert_eq!(format_altitude(f64::NEG_INFINITY), "0.0m");
        assert_eq!(format_altitude(f64::INFINITY), "infm");
        assert_eq!(format_altitude(14.6), "14.6m");
        assert_eq!(format_altitude(99.9), "99.9m");
        assert_eq!(format_altitude(100.0), "100m");
        assert_eq!(format_altitude(420.0), "420m");
        assert_eq!(format_altitude(1_450.0), "1.45km");
        assert_eq!(format_altitude(2_500_000.0), "2.50Mm");
        assert_eq!(format_altitude(999_999_999.9), "1.00Gm");
        assert_eq!(format_altitude(10_000_000_000.0), "10.00Gm");
        assert_eq!(format_altitude(2_500_000_000_000.0), "2.50Tm");
        assert_eq!(format_altitude(1.5e15), "1.50e15m");
    }
}
