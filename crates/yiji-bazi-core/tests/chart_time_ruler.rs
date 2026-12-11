use yiji_bazi_core::{HeavenlyStem, chart_time_ruler};

#[test]
fn solar_months_cover_each_day_once_and_cross_the_calendar_year() {
    let ruler = chart_time_ruler(HeavenlyStem::Yi, 2026, "Asia/Shanghai", "zi-start").unwrap();
    let months = ruler["months"].as_array().unwrap();
    assert_eq!(months.len(), 12);
    let days: Vec<_> = months
        .iter()
        .flat_map(|m| m["days"].as_array().unwrap())
        .collect();
    let dates: std::collections::BTreeSet<_> =
        days.iter().map(|d| d["date"].as_str().unwrap()).collect();
    assert_eq!(dates.len(), days.len());
    assert_eq!(days.len(), 365);
    assert!(
        months[11]["days"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["date"].as_str().unwrap().starts_with("2027-"))
    );
    assert_eq!(ruler["luckColumns"].as_array().unwrap().len(), 60);
    assert!(
        !months[0]["column"]["hiddenDetails"]
            .as_array()
            .unwrap()
            .is_empty()
    );
}
