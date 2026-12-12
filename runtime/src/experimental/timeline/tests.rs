//! Translations of the original `tests/periods.spec.ts` and the `appLanguage` case of
//! `tests/config.spec.ts`, plus formatting cases checked against Node.

use super::js_number::to_fixed;
use super::periods::*;
use super::policy::*;

fn report() -> ReportCoverage {
    ReportCoverage {
        level: 0.0,
        start: 0.0,
        end: 3_660_000.0,
        policy: "[60000,5,3]".into(),
        ranges: None,
    }
}

fn activity() -> Activity {
    Activity {
        start: 0.0,
        older_work_ms: 0.0,
        ranges: vec![(0.0, 24000.0)],
        open: Some(3_624_000.0),
    }
}

#[test]
fn keeps_closed_activity_separate_from_the_configured_period() {
    assert_eq!(
        active_ranges(
            &Activity {
                open: None,
                ..activity()
            },
            1000.0,
            60000.0
        ),
        [(1000.0, 24000.0)]
    );
    assert_eq!(
        saved_period(&ReportCoverage {
            level: 2.0,
            ..report()
        }),
        Some(900_000.0)
    );
    assert_eq!(
        saved_period(&ReportCoverage {
            level: 3.0,
            ..report()
        }),
        None
    );
    assert_eq!(
        saved_period(&ReportCoverage {
            policy: "legacy-policy".into(),
            ..report()
        }),
        None
    );
    assert_eq!(
        report_periods(60001.0, &[2.5, 2.0]),
        [60001.0, 150_003.0, 300_006.0]
    );
}

#[test]
fn report_ranges_follow_saved_and_live_work() {
    assert_eq!(
        report_ranges(&report(), Some(&activity())),
        Some(vec![(0.0, 24000.0), (3_624_000.0, 3_660_000.0)])
    );
    let saved = ReportCoverage {
        ranges: Some(vec![(0.0, 60000.0)]),
        ..report()
    };
    let recovered = Activity {
        start: 0.0,
        older_work_ms: 0.0,
        ranges: vec![(0.0, 1000.0)],
        open: None,
    };
    assert_eq!(
        report_ranges(&saved, Some(&recovered)),
        Some(vec![(0.0, 60000.0)])
    );
    assert_eq!(report_ranges(&report(), None), None);
    let live = Activity {
        start: 10000.0,
        older_work_ms: 0.0,
        ranges: vec![(20000.0, 30000.0), (30000.0, 40000.0)],
        open: Some(50000.0),
    };
    assert_eq!(
        active_ranges(&live, 25000.0, 60000.0),
        [(25000.0, 40000.0), (50000.0, 60000.0)]
    );
}

#[test]
fn languages_and_formatting() {
    assert_eq!(app_language("it-IT"), "en");
    assert_eq!(app_language("zh-TW"), "zh-CN");
    assert_eq!(app_language("PT-br"), "pt");
    assert_eq!(to_fixed(0.125, 2), "0.13");
    assert_eq!(to_fixed(1.005, 2), "1.00");
    assert_eq!(to_fixed(-1.5, 0), "-2");
    assert_eq!(format_period(5_400_000.0), "1.5h");
    assert_eq!(format_period(900_000.0), "15m");
    assert_eq!(format_period(1234.0), "1.23s");
    assert_eq!(format_period(f64::NAN), "NaNs");
    assert_eq!(format_duration(59_999.0), "59s");
    assert_eq!(format_duration(61_000.0), "1m 1s");
    assert_eq!(format_duration(3_723_000.0), "1h 2m");
    assert_eq!(format_duration(-5.0), "0s");
    assert!(valid_report_periods(&report_periods(
        DEFAULT_REPORT_INTERVAL_MS,
        &DEFAULT_ROLLUP_FACTORS
    )));
    assert!(!valid_report_periods(&[60000.0, 60000.0]));
    assert!(!valid_report_periods(&[]));
}

/// Review nit: `Math.round` keeps the sign bit on (-0.5, -0] and rounds negative halves up.
#[test]
fn math_round_negative_halves_and_sign_bit() {
    use super::js_number::js_round;
    let r = js_round(-0.5);
    assert_eq!(r, 0.0);
    assert!(r.is_sign_negative());
    assert!(js_round(-0.2).is_sign_negative());
    assert!(js_round(-0.0).is_sign_negative());
    assert!(!js_round(0.4).is_sign_negative());
    assert_eq!(js_round(-1.5), -1.0);
    assert_eq!(js_round(-2.5), -2.0);
    assert_eq!(js_round(-2.5000001), -3.0);
    assert_eq!(js_round(2.5), 3.0);
}
