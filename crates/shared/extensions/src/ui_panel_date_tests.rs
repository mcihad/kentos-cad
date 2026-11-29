//! ui_panel.rs's `date_tests` (kept beside it so the file stays under the size limit; plan/bakim.md BK-40).

use super::*;

#[test]
fn a_date_is_a_real_day_written_either_way() {
    assert_eq!(iso_date("2024-02-29"), Some((2024, 2, 29)));
    assert_eq!(iso_date("2023-02-29"), None, "not a leap year");
    assert_eq!(iso_date("2026-13-01"), None);
    assert_eq!(iso_date("2026-1-01"), None, "ISO writes two digits");
    assert_eq!(typed_date("15.11.2026").as_deref(), Some("2026-11-15"));
    assert_eq!(typed_date(" 5.1.2026 ").as_deref(), Some("2026-01-05"));
    assert_eq!(typed_date("2026-11-15").as_deref(), Some("2026-11-15"));
    assert_eq!(typed_date("31.04.2026"), None, "April has thirty days");
    assert_eq!(typed_date("15/11/2026"), None);
}

#[test]
fn a_time_and_a_moment_are_written_either_way() {
    assert_eq!(iso_time("14:30"), Some((14, 30)));
    assert_eq!(iso_time("24:00"), None);
    assert_eq!(iso_time("9:05"), None, "a value writes two digits");
    assert_eq!(typed_time("9:05").as_deref(), Some("09:05"));
    assert_eq!(typed_time(" 14.30 ").as_deref(), Some("14:30"));
    assert_eq!(typed_time("14:3"), None);
    assert_eq!(typed_time("1430"), None);
    assert_eq!(
        iso_date_time("2026-11-15T14:30"),
        Some(((2026, 11, 15), (14, 30)))
    );
    assert_eq!(iso_date_time("2026-11-15 14:30"), None, "a value writes T");
    for typed in [
        "15.11.2026 14:30",
        "2026-11-15 14:30",
        "2026-11-15T14:30",
        "15.11.2026  9.05",
    ] {
        assert!(typed_date_time(typed).is_some(), "{typed}");
    }
    assert_eq!(
        typed_date_time("15.11.2026 9.05").as_deref(),
        Some("2026-11-15T09:05")
    );
    assert_eq!(typed_date_time("15.11.2026"), None, "a time too");
    assert_eq!(typed_date_time("31.04.2026 10:00"), None);
}
