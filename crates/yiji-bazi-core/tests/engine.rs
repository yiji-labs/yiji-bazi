use yiji_bazi_core::{
    BirthInput, ColumnKind, DayContextInput, EarthlyBranch, EngineVersions, HeavenlyStem,
    HourPrecision, LuckDirection, LuckStartAge, Pillar, active_luck_cycle, build_relation_graph,
    build_structure_signature, calculate_chart, calculate_day_context, calculate_day_stars,
    calculate_luck_cycle_timeline, calculate_luck_start, compare_signatures, hidden_stems,
    luck_cycles, ten_god,
};

fn versions() -> EngineVersions {
    EngineVersions::default()
}

fn birth_input(local_datetime: &str, hour_known: bool) -> DayContextInput {
    DayContextInput {
        local_datetime: local_datetime.into(),
        iana_timezone: "Asia/Shanghai".into(),
        hour_known,
        day_boundary: "midnight".into(),
        hour_precision: Default::default(),
    }
}

#[test]
fn calculates_confirmed_2026_08_10_context() {
    let actual =
        calculate_day_context(birth_input("2026-08-10T12:00:00", true), versions()).unwrap();
    assert_eq!(actual.year_pillar.key(), "pillar.bing_wu");
    assert_eq!(actual.month_pillar.key(), "pillar.bing_shen");
    assert_eq!(actual.day_pillar.key(), "pillar.bing_chen");
    assert_eq!(actual.columns[4].kind, ColumnKind::MajorLuck);
    assert_eq!(actual.columns[7].kind, ColumnKind::TransitDay);
}

#[test]
fn builds_relations_without_fortune_labels() {
    let graph = build_relation_graph(
        &[
            Pillar::new(HeavenlyStem::Jia, EarthlyBranch::Zi),
            Pillar::new(HeavenlyStem::Bing, EarthlyBranch::Wu),
            Pillar::new(HeavenlyStem::Geng, EarthlyBranch::Yin),
            Pillar::new(HeavenlyStem::Ren, EarthlyBranch::Hai),
        ],
        "relations-1.0.0",
    );
    assert!(graph.edges.iter().any(|edge| edge.kind == "clash"));
    assert!(graph.edges.iter().any(|edge| edge.kind == "stem-clash"));
    assert!(
        !serde_json::to_string(&graph)
            .unwrap()
            .contains("fortuneLabel")
    );
    assert!(
        graph
            .edges
            .iter()
            .all(|edge| edge.rule_id.starts_with("branch.") || edge.rule_id.starts_with("stem."))
    );
}

#[test]
fn signature_similarity_is_explainable_and_symmetric() {
    let graph = build_relation_graph(
        &[
            Pillar::new(HeavenlyStem::Jia, EarthlyBranch::Zi),
            Pillar::new(HeavenlyStem::Bing, EarthlyBranch::Wu),
        ],
        "relations-1.0.0",
    );
    let a = build_structure_signature("entry-a", &graph, versions());
    let b = build_structure_signature("entry-b", &graph, versions());
    let ab = compare_signatures(&a, &b);
    let ba = compare_signatures(&b, &a);
    assert_eq!(ab.score, 1.0);
    assert_eq!(ab.score, ba.score);
    assert!(!ab.shared.is_empty());
}

#[test]
fn invalid_timezone_is_explicit() {
    let error = calculate_day_context(
        DayContextInput {
            local_datetime: "2026-08-10T12:00:00".into(),
            iana_timezone: "Mars/Olympus".into(),
            hour_known: true,
            day_boundary: "midnight".into(),
            hour_precision: Default::default(),
        },
        versions(),
    )
    .unwrap_err();
    assert_eq!(error.code(), "INVALID_TIMEZONE");
}

#[test]
fn reference_chart_has_ten_gods_hidden_stems_and_eight_columns() {
    let chart = calculate_chart(
        BirthInput {
            natal: [
                Some(Pillar::new(HeavenlyStem::Gui, EarthlyBranch::You)),
                Some(Pillar::new(HeavenlyStem::Jia, EarthlyBranch::Yin)),
                Some(Pillar::new(HeavenlyStem::Geng, EarthlyBranch::Wu)),
                Some(Pillar::new(HeavenlyStem::Ding, EarthlyBranch::Hai)),
            ],
            major_luck: Pillar::new(HeavenlyStem::Xin, EarthlyBranch::Hai),
            transit: [
                Pillar::new(HeavenlyStem::Bing, EarthlyBranch::Wu),
                Pillar::new(HeavenlyStem::Bing, EarthlyBranch::Shen),
                Pillar::new(HeavenlyStem::Bing, EarthlyBranch::Chen),
            ],
        },
        versions(),
    )
    .unwrap();
    assert_eq!(chart.columns.len(), 8);
    assert_eq!(
        chart.columns[0].ten_god.as_deref(),
        Some("ten_god.shang_guan")
    );
    assert_eq!(
        chart.columns[1].ten_god.as_deref(),
        Some("ten_god.pian_cai")
    );
    assert_eq!(chart.columns[2].ten_god.as_deref(), Some("ten_god.ri_yuan"));
    assert_eq!(
        chart.columns[3].ten_god.as_deref(),
        Some("ten_god.zheng_guan")
    );
    assert_eq!(
        chart.columns[1].hidden_stems,
        vec![HeavenlyStem::Jia, HeavenlyStem::Bing, HeavenlyStem::Wu]
    );
    assert!(!chart.relation_graph.edges.is_empty());
}

#[test]
fn luck_cycles_cover_120_years_and_follow_direction() {
    assert_eq!(hidden_stems(EarthlyBranch::You), vec![HeavenlyStem::Xin]);
    assert_eq!(
        ten_god(HeavenlyStem::Geng, HeavenlyStem::Gui),
        "ten_god.shang_guan"
    );
    let forward = luck_cycles(
        Pillar::new(HeavenlyStem::Jia, EarthlyBranch::Yin),
        LuckDirection::Forward,
        3,
    );
    let reverse = luck_cycles(
        Pillar::new(HeavenlyStem::Jia, EarthlyBranch::Yin),
        LuckDirection::Reverse,
        3,
    );
    assert_eq!(forward[0].pillar.key(), "pillar.yi_mao");
    assert_eq!(reverse[0].pillar.key(), "pillar.gui_chou");
    assert_eq!(forward.len(), 12);
    assert_eq!(forward[11].start_age, 113);
    assert_eq!(forward[11].end_age, 122);
}

#[test]
fn luck_start_uses_adjacent_solar_term_boundary() {
    let birth = birth_input("1990-01-01T12:00:00", true);
    let forward = calculate_luck_start(&birth, LuckDirection::Forward).unwrap();
    let reverse = calculate_luck_start(&birth, LuckDirection::Reverse).unwrap();

    assert_eq!(forward.solar_term, "solar_term.xiao_han");
    assert_eq!(
        forward.age,
        LuckStartAge {
            years: 1,
            months: 5,
            days: 23
        }
    );
    assert_eq!(forward.age.to_iso8601(), "P1Y5M23D");
    assert!(forward.starts_at.starts_with("1991-06-24T12:00:00"));
    assert!(forward.exact);
    assert_eq!(reverse.solar_term, "solar_term.da_xue");
    assert!(reverse.age.years >= 8 && reverse.age.years <= 9);
}

#[test]
fn dated_luck_cycles_switch_on_calculated_start_instant() {
    let birth = birth_input("1990-01-01T12:00:00", true);
    let month_pillar = calculate_day_context(birth.clone(), versions())
        .unwrap()
        .month_pillar;
    let timeline =
        calculate_luck_cycle_timeline(month_pillar, &birth, LuckDirection::Forward).unwrap();

    assert_eq!(timeline.cycles[0].pillar.key(), "pillar.ding_chou");
    assert_eq!(timeline.cycles[1].pillar.key(), "pillar.wu_yin");
    assert!(
        active_luck_cycle(&timeline, &birth_input("1991-06-24T11:59:59", true))
            .unwrap()
            .is_none()
    );
    assert_eq!(
        active_luck_cycle(&timeline, &birth_input("1991-06-24T12:00:00", true))
            .unwrap()
            .unwrap()
            .sequence,
        1
    );
    assert_eq!(
        active_luck_cycle(&timeline, &birth_input("2001-06-24T12:00:00", true))
            .unwrap()
            .unwrap()
            .sequence,
        2
    );
}

#[test]
fn strips_historical_dst_before_reading_pillars() {
    let cases = [
        (
            "1988-07-15T13:00:00",
            "Asia/Shanghai",
            "pillar.xin_wei",
            "pillar.jia_wu",
        ),
        (
            "1988-11-15T13:00:00",
            "Asia/Shanghai",
            "pillar.jia_xu",
            "pillar.xin_wei",
        ),
        (
            "1988-07-15T00:30:00",
            "Asia/Shanghai",
            "pillar.geng_wu",
            "pillar.bing_zi",
        ),
        (
            "1990-06-15T12:00:00",
            "Asia/Shanghai",
            "pillar.xin_hai",
            "pillar.jia_wu",
        ),
        (
            "1988-07-15T13:00:00",
            "Asia/Taipei",
            "pillar.xin_wei",
            "pillar.yi_wei",
        ),
    ];
    for (local, zone, expected_day, expected_hour) in cases {
        let context = calculate_day_context(
            DayContextInput {
                local_datetime: local.into(),
                iana_timezone: zone.into(),
                hour_known: true,
                day_boundary: "midnight".into(),
                hour_precision: HourPrecision::Minute,
            },
            versions(),
        )
        .unwrap();
        assert_eq!(context.day_pillar.key(), expected_day);
        assert_eq!(context.hour_pillar.unwrap().key(), expected_hour);
    }
}

#[test]
fn day_stars_evaluates_natal_subject_against_target_date() {
    let stars = calculate_day_stars(
        birth_input("1993-02-20T22:00:00", true),
        birth_input("2026-09-01T12:00:00", true),
        versions(),
    )
    .unwrap();
    assert_eq!(stars.local_date, "2026-09-01");
    assert!(stars.life_stage.key.starts_with("life_stage."));
    assert!(stars.life_stage.rule_id.starts_with("life_stage."));
}

#[test]
fn pillar_parse_handles_hanzi_and_slugs() {
    assert_eq!(
        Pillar::parse("甲子").unwrap(),
        Pillar::new(HeavenlyStem::Jia, EarthlyBranch::Zi)
    );
    assert_eq!(
        Pillar::parse("bing-wu").unwrap(),
        Pillar::new(HeavenlyStem::Bing, EarthlyBranch::Wu)
    );
    assert_eq!(
        Pillar::parse("pillar.geng_shen").unwrap(),
        Pillar::new(HeavenlyStem::Geng, EarthlyBranch::Shen)
    );
    assert!(Pillar::parse("invalid").is_err());
}
