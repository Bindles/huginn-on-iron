use super::calendar::{days_from_civil, CalendarDate};
use super::*;

#[test]
fn base64_helpers_round_trip_and_decode_strictly() {
    assert_eq!(b64_encode(b"hello"), "aGVsbG8=");
    assert_eq!(b64_decode("aGVsbG8=").as_deref(), Some(b"hello".as_slice()));
    assert_eq!(b64_urlsafe_encode(b"hello"), "aGVsbG8");
    assert_eq!(
        b64_urlsafe_decode("aGVsbG8").as_deref(),
        Some(b"hello".as_slice())
    );
    assert_eq!(b64_urlsafe_encode(&[251, 255]), "-_8");
    assert_eq!(
        b64_urlsafe_decode("-_8").as_deref(),
        Some([251, 255].as_slice())
    );
    assert_eq!(b64_decode("!!!"), None);
    assert_eq!(b64_urlsafe_decode("a"), None);
    assert_eq!(b64_urlsafe_decode(""), Some(Vec::new()));
}

#[test]
fn keyset_page_tokens_match_json_cutoffs() {
    let values = vec![
        KeysetValue::String("dog".into()),
        KeysetValue::String("Denis".into()),
        KeysetValue::Int(44),
    ];
    let token = encode_page(&values);
    assert_eq!(token, "WyJkb2ciLCJEZW5pcyIsNDRd");
    assert_eq!(decode_page(Some(&token)), Some(values));

    assert_eq!(
        decode_page(Some("WyJjYXQiLCJFbGxhIiwxOF0")),
        Some(vec![
            KeysetValue::String("cat".into()),
            KeysetValue::String("Ella".into()),
            KeysetValue::Int(18),
        ])
    );
    assert_eq!(decode_page(None), None);
    assert_eq!(decode_page(Some("NOT_BASE64")), None);
    assert_eq!(decode_page(Some("aGVsbG8")), None);
    assert_eq!(decode_page(Some(&b64_urlsafe_encode(br#"{"id":5}"#))), None);
    assert_eq!(decode_page(Some(&b64_urlsafe_encode(b"5"))), None);
    assert_eq!(
        decode_page(Some(&b64_urlsafe_encode(b"[1,6]"))),
        Some(vec![KeysetValue::Int(1), KeysetValue::Int(6)])
    );
    assert_eq!(
        decode_page(Some(&b64_urlsafe_encode(br#"["x",true,null]"#))),
        Some(vec![
            KeysetValue::String("x".into()),
            KeysetValue::Bool(true),
            KeysetValue::Null
        ])
    );
}

#[test]
fn keyset_predicates_match_pagy_sql() {
    let plan = KeysetPlan::new(vec![
        ("animal".into(), SortDirection::Asc),
        ("name".into(), SortDirection::Desc),
        ("id".into(), SortDirection::Asc),
    ])
    .unwrap()
    .with_table("pets");
    let predicate = plan.compose_predicate(None);
    assert_eq!(
        predicate,
        "\"pets\".\"animal\" >= :animal AND ((\"pets\".\"animal\" = :animal AND \"pets\".\"name\" = :name AND \"pets\".\"id\" > :id) OR (\"pets\".\"animal\" = :animal AND \"pets\".\"name\" < :name) OR (\"pets\".\"animal\" > :animal))"
    );
    let prefixed = plan.compose_predicate(Some("prior_"));
    assert!(prefixed.contains("\"pets\".\"animal\" >= :prior_animal AND"));
    assert!(prefixed.contains(":prior_id"));
    assert!(prefixed.contains(":prior_name"));
    assert!(prefixed.contains("\"pets\".\"animal\" > :prior_animal"));

    let single = KeysetPlan::new(vec![("id".into(), SortDirection::Asc)])
        .unwrap()
        .with_table("pets");
    assert_eq!(single.compose_predicate(None), "(\"pets\".\"id\" > :id)");
    assert!(!single.compose_predicate(None).contains(">="));

    let desc = KeysetPlan::new(vec![
        ("animal".into(), SortDirection::Desc),
        ("id".into(), SortDirection::Desc),
    ])
    .unwrap()
    .with_table("pets");
    assert!(desc
        .compose_predicate(None)
        .starts_with("\"pets\".\"animal\" <= :animal AND ("));

    let tuple_plan = KeysetPlan::new(vec![
        ("animal".into(), SortDirection::Asc),
        ("name".into(), SortDirection::Asc),
        ("id".into(), SortDirection::Asc),
    ])
    .unwrap()
    .with_table("pets")
    .with_tuple_comparison(true);
    assert_eq!(
        tuple_plan.compose_predicate(None),
        "(\"pets\".\"animal\", \"pets\".\"name\", \"pets\".\"id\") > (:animal, :name, :id)"
    );
    assert_eq!(
        tuple_plan.compose_predicate(Some("prior_")),
        "(\"pets\".\"animal\", \"pets\".\"name\", \"pets\".\"id\") > (:prior_animal, :prior_name, :prior_id)"
    );
    let mixed_tuple = plan.clone().with_tuple_comparison(true);
    assert!(mixed_tuple.compose_predicate(None).contains(" OR "));

    let backticks = KeysetPlan::new(vec![("id".into(), SortDirection::Asc)])
        .unwrap()
        .with_table("pets")
        .with_identifier_style(keyset::IdentifierStyle::Backtick);
    assert_eq!(backticks.compose_predicate(None), "(`pets`.`id` > :id)");

    let arguments = plan.arguments_from(
        &[
            KeysetValue::String("cat".into()),
            KeysetValue::String("Ella".into()),
            KeysetValue::Int(28),
        ],
        Some("prior_"),
    );
    assert_eq!(
        arguments,
        vec![
            (
                "prior_animal".to_string(),
                KeysetValue::String("cat".into())
            ),
            ("prior_name".to_string(), KeysetValue::String("Ella".into())),
            ("prior_id".to_string(), KeysetValue::Int(28)),
        ]
    );

    assert!(matches!(
        KeysetPlan::new(Vec::new()),
        Err(PagyError::Internal(message)) if message == "the set must be ordered"
    ));
}

#[test]
fn keyset_plan_pages_sorted_rows_and_rejects_bad_cursors() {
    #[derive(Clone)]
    struct Row {
        animal: &'static str,
        name: &'static str,
        id: i64,
    }
    let rows = vec![
        Row {
            animal: "dog",
            name: "Denis",
            id: 44,
        },
        Row {
            animal: "cat",
            name: "Ella",
            id: 18,
        },
        Row {
            animal: "cat",
            name: "Ella",
            id: 13,
        },
        Row {
            animal: "cat",
            name: "Bob",
            id: 2,
        },
        Row {
            animal: "dog",
            name: "Alice",
            id: 1,
        },
    ];
    let plan = KeysetPlan::new(vec![
        ("animal".into(), SortDirection::Asc),
        ("name".into(), SortDirection::Asc),
        ("id".into(), SortDirection::Asc),
    ])
    .unwrap();
    let key = |row: &Row| {
        vec![
            KeysetValue::from(row.animal),
            KeysetValue::from(row.name),
            KeysetValue::Int(row.id),
        ]
    };
    let first = keyset_page(&rows, &plan, 2, None, key).unwrap();
    assert_eq!(first.indices, vec![3, 2]);
    assert_eq!(
        first.next.as_deref(),
        Some(encode_page(&key(&rows[2])).as_str())
    );

    let second = keyset_page(&rows, &plan, 2, first.next.as_deref(), key).unwrap();
    assert_eq!(second.indices, vec![1, 4]);
    let third = keyset_page(&rows, &plan, 2, second.next.as_deref(), key).unwrap();
    assert_eq!(third.indices, vec![0]);
    assert_eq!(third.next, None);

    let from_cutoff = keyset_page(&rows, &plan, 10, Some("WyJjYXQiLCJFbGxhIiwxOF0"), key).unwrap();
    assert_eq!(from_cutoff.indices, vec![4, 0]);
    assert_eq!(from_cutoff.next, None);

    for bad in [
        "NOT_BASE64",
        "aGVsbG8",
        &encode_page(&[KeysetValue::from("cat")]),
    ] {
        let page = keyset_page(&rows, &plan, 2, Some(bad), key).unwrap();
        assert_eq!(page.indices, vec![3, 2], "cursor={bad}");
    }

    let empty_rows: Vec<Row> = Vec::new();
    let empty = keyset_page(&empty_rows, &plan, 2, None, key).unwrap();
    assert!(empty.indices.is_empty());
    assert_eq!(empty.next, None);
    assert!(matches!(
        keyset_page(&rows, &plan, 0, None, key),
        Err(PagyError::Option { .. })
    ));
}

#[test]
fn keyset_descending_sort_and_serialized_cutoff() {
    #[derive(Clone)]
    struct Row {
        id: i64,
        score: i64,
    }
    let rows = vec![
        Row { id: 1, score: 5 },
        Row { id: 2, score: 9 },
        Row { id: 3, score: 5 },
    ];
    let plan = KeysetPlan::new(vec![
        ("score".into(), SortDirection::Desc),
        ("id".into(), SortDirection::Asc),
    ])
    .unwrap();
    let page = keyset_page(&rows, &plan, 2, None, |row| {
        vec![
            KeysetValue::Int(row.score),
            KeysetValue::String(format!("id-{}", row.id)),
        ]
    })
    .unwrap();
    assert_eq!(page.indices, vec![1, 0]);
    assert!(page.next.is_some());
    let second = keyset_page(&rows, &plan, 2, page.next.as_deref(), |row| {
        vec![
            KeysetValue::Int(row.score),
            KeysetValue::String(format!("id-{}", row.id)),
        ]
    })
    .unwrap();
    assert_eq!(second.indices, vec![2]);
    assert_eq!(second.next, None);
}

const OFFSET: i32 = -5 * 3600;

fn local_ts(year: i32, month: u32, day: u32, hour: u32, minute: u32, second: u32) -> i64 {
    days_from_civil(year, month, day) * 86_400
        + i64::from(hour) * 3600
        + i64::from(minute) * 60
        + i64::from(second)
        - i64::from(OFFSET)
}

fn period() -> (i64, i64) {
    (
        local_ts(2021, 10, 21, 13, 18, 23),
        local_ts(2023, 11, 13, 15, 43, 40),
    )
}

fn opts() -> CalendarUnitOptions {
    CalendarUnitOptions::new(period().0, period().1).with_utc_offset(OFFSET)
}

#[test]
fn year_calendar_unit_computes_bounds_pages_and_labels() {
    let year = CalendarUnit::year(opts()).unwrap();
    assert_eq!(year.initial(), local_ts(2021, 1, 1, 0, 0, 0));
    assert_eq!(year.final_time(), local_ts(2024, 1, 1, 0, 0, 0));
    assert_eq!(year.last(), 3);
    assert_eq!(year.from(), local_ts(2021, 1, 1, 0, 0, 0));
    assert_eq!(year.to(), local_ts(2022, 1, 1, 0, 0, 0));
    assert_eq!(year.previous(), None);
    assert_eq!(year.next(), Some(2));
    assert_eq!(year.page_label(1), "2021");
    assert_eq!(
        year.localize(local_ts(2022, 1, 1, 0, 0, 0), Some("%Y-%m")),
        "2022-01"
    );

    let page2 = CalendarUnit::year(opts().with_page(2)).unwrap();
    assert_eq!(page2.from(), local_ts(2022, 1, 1, 0, 0, 0));
    assert_eq!(page2.to(), local_ts(2023, 1, 1, 0, 0, 0));

    let desc = CalendarUnit::year(opts().with_order(CalendarOrder::Desc)).unwrap();
    assert_eq!(desc.from(), local_ts(2023, 1, 1, 0, 0, 0));
    assert_eq!(desc.to(), local_ts(2024, 1, 1, 0, 0, 0));
    assert_eq!(desc.time_offset_for(1), 2);

    assert_eq!(
        year.page_at(local_ts(2022, 5, 1, 0, 0, 0), false).unwrap(),
        2
    );
    assert_eq!(
        year.page_at(days_from_civil(2022, 1, 1) * 86_400 + 3 * 3600, false)
            .unwrap(),
        1
    );
    assert_eq!(
        year.page_at(local_ts(2023, 12, 31, 23, 59, 59), false)
            .unwrap(),
        3
    );
    assert_eq!(
        year.page_at(local_ts(2020, 1, 1, 0, 0, 0), true).unwrap(),
        1
    );
    assert_eq!(
        year.page_at(local_ts(2030, 1, 1, 0, 0, 0), true).unwrap(),
        3
    );

    let error = year
        .page_at(local_ts(2020, 1, 1, 0, 0, 0), false)
        .unwrap_err();
    let message = error.to_string();
    assert!(
        message.starts_with(
            "expected :time in 2021-01-01 00:00:00 -0500...2024-01-01 00:00:00 -0500; got "
        ),
        "{message}"
    );

    let page1_period = year.active_period();
    assert_eq!(page1_period.0, period().0);
    assert_eq!(page1_period.1, local_ts(2021, 12, 31, 23, 59, 59));
    let page2_period = page2.active_period();
    assert_eq!(page2_period.0, page2.from());
    assert_eq!(page2_period.1, page2.to() - 1);

    let empty = CalendarUnit::year(opts().with_page(10)).unwrap();
    assert_eq!(empty.in_count(), Some(0));
    assert_eq!(empty.from(), empty.final_time());
    assert_eq!(empty.to(), empty.final_time());
    assert_eq!((empty.previous(), empty.next()), (Some(3), None));
    let empty_desc =
        CalendarUnit::year(opts().with_page(10).with_order(CalendarOrder::Desc)).unwrap();
    assert_eq!(empty_desc.from(), empty_desc.initial());
    assert_eq!(empty_desc.to(), empty_desc.initial());

    let clamped =
        CalendarUnit::year(opts().with_page(10).with_overflow(Overflow::LastPage)).unwrap();
    assert_eq!(
        (clamped.page(), clamped.from()),
        (3, local_ts(2023, 1, 1, 0, 0, 0))
    );
    assert!(matches!(
        CalendarUnit::year(opts().with_page(10).with_overflow(Overflow::Exception)),
        Err(PagyError::Range { .. })
    ));
    assert!(matches!(
        CalendarUnit::year(opts().with_page(0)),
        Err(PagyError::Option { .. })
    ));
}

#[test]
fn calendar_units_handle_month_week_day_and_quarter() {
    let month = CalendarUnit::month(opts()).unwrap();
    assert_eq!(month.initial(), local_ts(2021, 10, 1, 0, 0, 0));
    assert_eq!(month.final_time(), local_ts(2023, 12, 1, 0, 0, 0));
    assert_eq!(month.last(), 26);
    assert_eq!(month.from(), local_ts(2021, 10, 1, 0, 0, 0));
    assert_eq!(month.to(), local_ts(2021, 11, 1, 0, 0, 0));
    let month2 = CalendarUnit::month(opts().with_page(2)).unwrap();
    assert_eq!(month2.from(), local_ts(2021, 11, 1, 0, 0, 0));
    assert_eq!(month2.to(), local_ts(2021, 12, 1, 0, 0, 0));
    let month_desc = CalendarUnit::month(opts().with_order(CalendarOrder::Desc)).unwrap();
    assert_eq!(month_desc.from(), local_ts(2023, 11, 1, 0, 0, 0));
    assert_eq!(month_desc.to(), local_ts(2023, 12, 1, 0, 0, 0));
    assert_eq!(
        month
            .page_at(local_ts(2021, 10, 21, 0, 0, 0), false)
            .unwrap(),
        1
    );
    assert_eq!(
        month.page_at(local_ts(2022, 1, 1, 0, 0, 0), false).unwrap(),
        4
    );
    assert_eq!(
        month
            .page_at(local_ts(2023, 11, 13, 0, 0, 0), false)
            .unwrap(),
        26
    );
    assert_eq!(month.page_label(1), "Oct");

    let week = CalendarUnit::week(opts().with_week_start(WeekStart::Sunday)).unwrap();
    assert_eq!(week.initial(), local_ts(2021, 10, 17, 0, 0, 0));
    assert_eq!(week.final_time(), local_ts(2023, 11, 19, 0, 0, 0));
    assert_eq!(week.last(), 109);
    assert_eq!(week.from(), local_ts(2021, 10, 17, 0, 0, 0));
    assert_eq!(week.to(), local_ts(2021, 10, 24, 0, 0, 0));
    let week2 = CalendarUnit::week(opts().with_week_start(WeekStart::Sunday).with_page(2)).unwrap();
    assert_eq!(week2.from(), local_ts(2021, 10, 24, 0, 0, 0));
    assert_eq!(week2.to(), local_ts(2021, 10, 31, 0, 0, 0));
    let week_desc = CalendarUnit::week(
        opts()
            .with_week_start(WeekStart::Sunday)
            .with_order(CalendarOrder::Desc),
    )
    .unwrap();
    assert_eq!(week_desc.from(), local_ts(2023, 11, 12, 0, 0, 0));
    assert_eq!(week_desc.to(), local_ts(2023, 11, 19, 0, 0, 0));
    assert_eq!(
        week.page_at(local_ts(2021, 10, 21, 0, 0, 0), false)
            .unwrap(),
        1
    );
    assert_eq!(
        week.page_at(local_ts(2021, 10, 26, 0, 0, 0), false)
            .unwrap(),
        2
    );
    assert_eq!(
        week.page_at(local_ts(2023, 11, 13, 0, 0, 0), false)
            .unwrap(),
        109
    );
    assert!(week.page_label(1).starts_with("2021-"));

    let day = CalendarUnit::day(opts()).unwrap();
    assert_eq!(day.initial(), local_ts(2021, 10, 21, 0, 0, 0));
    assert_eq!(day.final_time(), local_ts(2023, 11, 14, 0, 0, 0));
    let expected_days = days_from_civil(2023, 11, 14) - days_from_civil(2021, 10, 21);
    assert_eq!(day.last() as i64, expected_days);
    assert_eq!(day.from(), local_ts(2021, 10, 21, 0, 0, 0));
    assert_eq!(day.to(), local_ts(2021, 10, 22, 0, 0, 0));
    let day2 = CalendarUnit::day(opts().with_page(2)).unwrap();
    assert_eq!(day2.from(), local_ts(2021, 10, 22, 0, 0, 0));
    assert_eq!(day2.to(), local_ts(2021, 10, 23, 0, 0, 0));
    let day_desc = CalendarUnit::day(opts().with_order(CalendarOrder::Desc)).unwrap();
    assert_eq!(day_desc.from(), local_ts(2023, 11, 13, 0, 0, 0));
    assert_eq!(day_desc.to(), local_ts(2023, 11, 14, 0, 0, 0));
    assert_eq!(
        day.page_at(local_ts(2021, 10, 21, 13, 0, 0), false)
            .unwrap(),
        1
    );
    assert_eq!(
        day.page_at(local_ts(2023, 11, 13, 12, 0, 0), false)
            .unwrap(),
        day.last()
    );
    assert_eq!(day.page_label(1), "21");

    let quarter = CalendarUnit::quarter(opts()).unwrap();
    assert_eq!(quarter.initial(), local_ts(2021, 10, 1, 0, 0, 0));
    assert_eq!(quarter.final_time(), local_ts(2024, 1, 1, 0, 0, 0));
    assert_eq!(quarter.last(), 9);
    assert_eq!(quarter.from(), local_ts(2021, 10, 1, 0, 0, 0));
    assert_eq!(quarter.to(), local_ts(2022, 1, 1, 0, 0, 0));
    assert_eq!(quarter.page_label(1), "Q4");
    assert_eq!(quarter.localize(quarter.from(), Some("%Y Q%q")), "2021 Q4");
    assert_eq!(
        quarter
            .page_at(local_ts(2021, 10, 21, 0, 0, 0), false)
            .unwrap(),
        1
    );
    assert_eq!(
        quarter
            .page_at(local_ts(2022, 1, 1, 0, 0, 0), false)
            .unwrap(),
        2
    );
    assert_eq!(
        quarter
            .page_at(local_ts(2023, 11, 13, 0, 0, 0), false)
            .unwrap(),
        9
    );
    assert_eq!(
        CalendarUnit::quarter(opts().with_page(5)).unwrap().from(),
        local_ts(2022, 10, 1, 0, 0, 0)
    );
    assert_eq!(
        CalendarUnit::quarter(opts().with_page(6)).unwrap().from(),
        local_ts(2023, 1, 1, 0, 0, 0)
    );
}

#[test]
fn calendar_validates_period_and_series_slots() {
    let reversed = CalendarUnit::month(CalendarUnitOptions::new(10, 5));
    assert!(matches!(reversed, Err(PagyError::Option { .. })));
    let year = CalendarUnit::year(opts().with_page(3)).unwrap();
    assert_eq!(
        year.series_slots(4, true),
        vec![PageSlot::Page(1), PageSlot::Page(2), PageSlot::Page(3),]
    );
    let long = CalendarUnit::year(
        CalendarUnitOptions::new(local_ts(2000, 1, 1, 0, 0, 0), local_ts(2025, 1, 1, 0, 0, 0))
            .with_utc_offset(OFFSET)
            .with_page(10),
    )
    .unwrap();
    assert_eq!(
        long.series_from_options(),
        (6..=15).map(PageSlot::Page).collect::<Vec<_>>()
    );
    assert_eq!(
        long.series_slots(7, false),
        vec![
            PageSlot::Page(1),
            PageSlot::Gap,
            PageSlot::Page(9),
            PageSlot::Page(10),
            PageSlot::Page(11),
            PageSlot::Gap,
            PageSlot::Page(26),
        ]
    );

    let date = CalendarDate::new(2024, 2, 29).unwrap();
    assert_eq!(date.to_days(), days_from_civil(2024, 2, 29));
    assert_eq!(CalendarDate::from_days(date.to_days()), date);
    assert_eq!(date.weekday_monday(), 3);
    assert!(CalendarDate::new(2023, 2, 29).is_none());
    assert!(CalendarDate::new(2024, 13, 1).is_none());
}

#[test]
fn nested_calendar_resolves_pages_and_url_at() {
    let request = Request::from_options(RequestOptions::new(
        "http://example.com",
        "/foo",
        Params::from_pairs([("year_page", "2"), ("month_page", "3"), ("page", "4")]),
    ));
    let options = opts().with_request(request);
    let calendar =
        Calendar::new(&[CalendarUnitKind::Month, CalendarUnitKind::Year], options).unwrap();
    assert_eq!(calendar.units.len(), 2);
    assert_eq!(calendar.units[0].0, CalendarUnitKind::Year);
    let year = calendar.unit(CalendarUnitKind::Year).unwrap();
    assert_eq!(year.page(), 2);
    assert_eq!(year.from(), local_ts(2022, 1, 1, 0, 0, 0));
    let month = calendar.unit(CalendarUnitKind::Month).unwrap();
    assert_eq!(month.page(), 3);
    assert_eq!(month.from(), local_ts(2022, 3, 1, 0, 0, 0));
    assert_eq!(calendar.showtime(), Some(month.from()));
    assert_eq!(calendar.from(), Some(month.from()));
    assert_eq!(calendar.to(), Some(month.to()));

    let url = calendar
        .url_at(local_ts(2022, 5, 15, 0, 0, 0), &UrlOptions::default())
        .unwrap();
    assert_eq!(url, "/foo?year_page=2&month_page=5");
    let absolute = calendar
        .url_at(
            local_ts(2022, 5, 15, 0, 0, 0),
            &UrlOptions::default()
                .with_absolute(true)
                .with_fragment("cal"),
        )
        .unwrap();
    assert_eq!(
        absolute,
        "http://example.com/foo?year_page=2&month_page=5#cal"
    );
    assert!(matches!(
        Calendar::new(&[], opts()),
        Err(PagyError::Internal(_))
    ));
}
