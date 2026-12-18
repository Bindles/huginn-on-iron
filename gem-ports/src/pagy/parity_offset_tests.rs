use super::url::compose_url_core;
use super::*;

fn offset(count: usize, page: usize, limit: usize) -> Offset {
    Offset::from_count(count, page, limit).unwrap()
}

fn offset_at(request: Request, options: OffsetOptions) -> Offset {
    Offset::new(options.with_request(request)).unwrap()
}

#[test]
fn offset_metadata_matches_pagy() {
    let first = offset(100, 1, 20);
    assert_eq!((first.page(), first.limit(), first.last()), (1, 20, 5));
    assert_eq!((first.offset(), first.from(), first.to()), (0, 1, 20));
    assert_eq!(
        (first.in_count(), first.previous(), first.next()),
        (20, None, Some(2))
    );

    let second = offset(100, 2, 10);
    assert_eq!((second.last(), second.offset()), (10, 10));
    assert_eq!(
        (second.from(), second.to(), second.in_count()),
        (11, 20, 10)
    );
    assert_eq!((second.previous(), second.next()), (Some(1), Some(3)));

    let last = offset(100, 10, 10);
    assert_eq!((last.from(), last.to()), (91, 100));
    assert_eq!((last.previous(), last.next()), (Some(9), None));

    let empty = offset(0, 1, 20);
    assert_eq!((empty.last(), empty.offset()), (1, 0));
    assert_eq!((empty.from(), empty.to(), empty.in_count()), (0, 0, 0));
    assert_eq!((empty.previous(), empty.next()), (None, None));
}

#[test]
fn offset_overflow_modes_and_max_offset() {
    let empty = Offset::from_count(100, 11, 10).unwrap();
    assert_eq!((empty.page, empty.last), (11, 10));
    assert_eq!(
        (empty.offset, empty.from, empty.to, empty.in_count),
        (100, 0, 0, 0)
    );
    assert_eq!((empty.previous, empty.next), (Some(10), None));

    let huge_page = Offset::from_count(100, usize::MAX, 10).unwrap();
    assert_eq!(huge_page.offset, 100);
    assert_eq!(huge_page.in_count, 0);
    let huge = Offset::from_count(usize::MAX, usize::MAX, 10).unwrap();
    assert_eq!(huge.offset, MAX_OFFSET);
    assert_eq!(huge.in_count, 0);

    let last_page =
        Offset::new(OffsetOptions::new(100, 100, 10).with_overflow(Overflow::LastPage)).unwrap();
    assert_eq!((last_page.page, last_page.last), (10, 10));
    assert_eq!((last_page.from, last_page.to), (91, 100));
    assert_eq!((last_page.previous, last_page.next), (Some(9), None));

    let exception =
        Offset::new(OffsetOptions::new(100, 100, 10).with_overflow(Overflow::Exception))
            .unwrap_err();
    assert!(matches!(exception, PagyError::Range { .. }));
    assert_eq!(exception.to_string(), "expected :page in 1..10; got 100");

    let error =
        Offset::new(OffsetOptions::new(100, 100, 10).with_overflow(Overflow::Error)).unwrap_err();
    assert_eq!(
        error,
        PagyError::PageOverflow {
            page: 100,
            last_page: 10
        }
    );

    let capped = Offset::new(OffsetOptions::new(100, 1, 10).with_max_pages(5)).unwrap();
    assert_eq!((capped.last, capped.next), (5, Some(2)));
    let beyond_cap = Offset::from_count(100, 6, 10)
        .unwrap()
        .options
        .clone()
        .with_max_pages(5)
        .into_offset()
        .unwrap();
    assert_eq!(beyond_cap.in_count, 0);
}

trait OptionsExt {
    fn into_offset(self) -> Result<Offset, PagyError>;
}

impl OptionsExt for OffsetOptions {
    fn into_offset(self) -> Result<Offset, PagyError> {
        Offset::new(self)
    }
}

#[test]
fn offset_validates_options_and_slices() {
    assert!(matches!(
        Offset::new(OffsetOptions::new(10, 1, 0)),
        Err(PagyError::Option { .. })
    ));
    assert!(matches!(
        Offset::new(OffsetOptions::new(10, 0, 10)),
        Err(PagyError::Option { .. })
    ));
    let items: Vec<usize> = (1..=20).collect();
    let pagy = offset(20, 2, 5);
    assert_eq!(pagy.offset_limit(), (5, 5));
    assert_eq!(pagy.slice(&items), &[6, 7, 8, 9, 10]);
    assert_eq!(pagy.records(&items), vec![6, 7, 8, 9, 10]);

    let empty = offset(20, 9, 5);
    assert!(empty.slice(&items).is_empty());
    assert!(empty.records(&items).is_empty());
}

#[test]
fn slot_series_matches_pagy_43() {
    let cases: &[(usize, usize, usize, bool, &[PageSlot])] = &[
        (
            1,
            5,
            7,
            false,
            &[
                PageSlot::Page(1),
                PageSlot::Page(2),
                PageSlot::Page(3),
                PageSlot::Page(4),
                PageSlot::Page(5),
            ],
        ),
        (
            1,
            20,
            7,
            false,
            &[
                PageSlot::Page(1),
                PageSlot::Page(2),
                PageSlot::Page(3),
                PageSlot::Page(4),
                PageSlot::Page(5),
                PageSlot::Gap,
                PageSlot::Page(20),
            ],
        ),
        (
            4,
            20,
            7,
            false,
            &[
                PageSlot::Page(1),
                PageSlot::Page(2),
                PageSlot::Page(3),
                PageSlot::Page(4),
                PageSlot::Page(5),
                PageSlot::Gap,
                PageSlot::Page(20),
            ],
        ),
        (
            5,
            20,
            7,
            false,
            &[
                PageSlot::Page(1),
                PageSlot::Gap,
                PageSlot::Page(4),
                PageSlot::Page(5),
                PageSlot::Page(6),
                PageSlot::Gap,
                PageSlot::Page(20),
            ],
        ),
        (
            17,
            20,
            7,
            false,
            &[
                PageSlot::Page(1),
                PageSlot::Gap,
                PageSlot::Page(16),
                PageSlot::Page(17),
                PageSlot::Page(18),
                PageSlot::Page(19),
                PageSlot::Page(20),
            ],
        ),
        (
            1,
            10,
            4,
            false,
            &[
                PageSlot::Page(1),
                PageSlot::Page(2),
                PageSlot::Page(3),
                PageSlot::Page(4),
            ],
        ),
        (
            5,
            10,
            4,
            false,
            &[
                PageSlot::Page(4),
                PageSlot::Page(5),
                PageSlot::Page(6),
                PageSlot::Page(7),
            ],
        ),
        (
            5,
            20,
            7,
            true,
            &[
                PageSlot::Page(2),
                PageSlot::Page(3),
                PageSlot::Page(4),
                PageSlot::Page(5),
                PageSlot::Page(6),
                PageSlot::Page(7),
                PageSlot::Page(8),
            ],
        ),
    ];
    for &(page, last, slots, compact, expected) in cases {
        let count = last * 10;
        let pagy = offset(count, page, 10);
        assert_eq!(
            pagy.series_slots(slots, compact),
            expected,
            "page={page} last={last} slots={slots} compact={compact}"
        );
    }
    let zero_slots = offset(100, 1, 10);
    assert!(zero_slots.series_slots(0, false).is_empty());
    let beyond =
        Offset::new(OffsetOptions::new(100, 20, 10).with_overflow(Overflow::EmptyPage)).unwrap();
    assert_eq!(
        beyond.series_slots(5, false),
        vec![
            PageSlot::Page(6),
            PageSlot::Page(7),
            PageSlot::Page(8),
            PageSlot::Page(9),
            PageSlot::Page(10),
        ]
    );
}

#[test]
fn request_resolves_page_and_limit() {
    let request = Request::new("http://example.com", "/foo", Params::new());
    assert_eq!(request.resolve_page(), 1);
    assert_eq!(request.resolve_page_raw(), None);
    assert_eq!(
        Request::new("", "", Params::from_pairs([("page", "")])).resolve_page(),
        1
    );
    assert_eq!(
        Request::new("", "", Params::from_pairs([("page", "0")])).resolve_page(),
        1
    );
    assert_eq!(
        Request::new("", "", Params::from_pairs([("page", "5")])).resolve_page(),
        5
    );
    assert_eq!(
        Request::new("", "", Params::from_pairs([("page", "2 100")])).resolve_page_raw(),
        Some("2 100".into())
    );

    let nested = Request::from_options(
        RequestOptions::new(
            "",
            "",
            Params::from_pairs([("search", Params::from_pairs([("page", "10")]))]),
        )
        .with_root_key("search"),
    );
    assert_eq!(nested.resolve_page(), 10);

    let dropped = Request::from_options(
        RequestOptions::new("", "", Params::from_pairs([("page", "2"), ("a", "1")]))
            .with_root_key("page"),
    );
    assert_eq!(dropped.params.get("page"), None);
    assert_eq!(
        dropped.params.get("a").and_then(ParamValue::as_str),
        Some("1")
    );
    assert_eq!(dropped.resolve_page(), 1);

    let keyed = Request::new(
        "",
        "",
        Params::from_pairs([("page", "5"), ("year_page", "2")]),
    );
    assert_eq!(keyed.resolve_page_for("year_page"), 2);

    let merged = Request::from_get_post(
        "http://rack.com",
        "/bar",
        &Params::from_pairs([("a", "1")]),
        &Params::from_pairs([("b", "2")]),
        Some("stored_cookie"),
    );
    assert_eq!(merged.resolve_page(), 1);
    assert_eq!(merged.cookie.as_deref(), Some("stored_cookie"));
    assert_eq!(merged.params.to_query(), "a=1&b=2");

    let parsed = Request::from_query("http://x", "/foo?a=1&search[page]=3", None);
    assert_eq!(parsed.path, "/foo");
    assert_eq!(
        parsed.params.get("a").and_then(ParamValue::as_str),
        Some("1")
    );
    assert_eq!(
        parsed
            .params
            .get_in(&["search", "page"])
            .and_then(ParamValue::as_str),
        Some("3")
    );
}

#[test]
fn request_resolves_client_limit() {
    let request = Request::from_options(
        RequestOptions::new("", "", Params::from_pairs([("limit", "100")])).with_limit(25),
    );
    assert_eq!(request.resolve_limit(), 25);

    let within = Request::from_options(
        RequestOptions::new("", "", Params::from_pairs([("limit", "30")])).with_client_limit(50),
    );
    assert_eq!(within.resolve_limit(), 30);

    let clamps = Request::from_options(
        RequestOptions::new("", "", Params::from_pairs([("limit", "100")])).with_client_limit(50),
    );
    assert_eq!(clamps.resolve_limit(), 50);

    let nested = Request::from_options(
        RequestOptions::new(
            "",
            "",
            Params::from_pairs([("search", Params::from_pairs([("limit", "40")]))]),
        )
        .with_root_key("search")
        .with_client_limit(50),
    );
    assert_eq!(nested.resolve_limit(), 40);

    let negative = Request::from_options(
        RequestOptions::new("", "", Params::from_pairs([("limit", "-5")]))
            .with_limit(20)
            .with_client_limit(50),
    );
    assert_eq!(negative.resolve_limit(), 20);

    let non_map = Request::from_options(
        RequestOptions::new(
            "",
            "",
            Params::from_pairs([("search", "foo"), ("limit", "30")]),
        )
        .with_root_key("search")
        .with_client_limit(50),
    );
    assert_eq!(non_map.resolve_limit(), 30);
}

#[test]
fn query_escaping_and_nested_query_building() {
    assert_eq!(percent_escape("a b"), "a+b");
    assert_eq!(percent_escape("/?&"), "%2F%3F%26");
    assert_eq!(percent_escape("a*b~c"), "a*b%7Ec");
    assert_eq!(percent_escape("café"), "caf%C3%A9");

    let mut params = Params::from_pairs([("a", "1"), ("b", "c")]);
    assert_eq!(params.to_query(), "a=1&b=c");
    params.remove("b");

    let mut nested = Params::new();
    nested.insert("b", 1i64);
    let mut array = Params::from_pairs([("a", nested)]);
    array.insert("c", vec![ParamValue::Int(2), ParamValue::Int(3)]);
    assert_eq!(array.to_query(), "a%5Bb%5D=1&c%5B%5D=2&c%5B%5D=3");
    assert_eq!(Params::from_pairs([("a", Params::new())]).to_query(), "");
    assert_eq!(
        Params::from_pairs([("a", ParamValue::Null)]).to_query(),
        "a"
    );
    let mut nil_nested = Params::new();
    nil_nested.insert("b", ParamValue::Null);
    assert_eq!(
        Params::from_pairs([("a", nil_nested)]).to_query(),
        "a%5Bb%5D"
    );
    assert_eq!(
        Params::from_pairs([("page", ParamValue::Escaped("P & L".into()))]).to_query(),
        "page=P & L"
    );
    assert_eq!(
        Params::from_pairs([("page", "P & L")]).to_query(),
        "page=P+%26+L"
    );
}

#[test]
fn compose_page_url_handles_params_root_key_and_options() {
    let request = Request::new(
        "http://example.com",
        "/foo",
        Params::from_pairs([("a", "b")]),
    );
    let pagy = offset_at(request, OffsetOptions::new(100, 1, 20));
    let opts = UrlOptions::default();
    assert_eq!(pagy.compose_page_url(Some(2), &opts), "/foo?a=b&page=2");
    assert_eq!(pagy.compose_page_url(None, &opts), "/foo?a=b");

    let replaced = offset_at(
        Request::new("", "/foo", Params::from_pairs([("page", "1")])),
        OffsetOptions::new(100, 1, 20),
    );
    assert_eq!(replaced.compose_page_url(Some(2), &opts), "/foo?page=2");

    let entities = offset_at(
        Request::new(
            "",
            "/foo",
            Params::from_pairs([("a", "1"), ("not_a", "&not")]),
        ),
        OffsetOptions::new(100, 1, 20),
    );
    assert_eq!(
        entities.compose_page_url(Some(2), &opts),
        "/foo?a=1&not_a=%26not&page=2"
    );

    let nested = offset_at(
        Request::new("", "/foo", Params::new()),
        OffsetOptions::new(100, 1, 20).with_root_key("search"),
    );
    assert_eq!(
        nested.compose_page_url(Some(2), &opts),
        "/foo?search%5Bpage%5D=2"
    );

    let nested_request = Request::new(
        "",
        "/foo",
        Params::from_pairs([("search", Params::from_pairs([("term", "foo")]))]),
    );
    let nested_existing = offset_at(
        nested_request.clone(),
        OffsetOptions::new(100, 1, 20).with_root_key("search"),
    );
    assert_eq!(
        nested_existing.compose_page_url(Some(3), &opts),
        "/foo?search%5Bterm%5D=foo&search%5Bpage%5D=3"
    );
    assert_eq!(nested_request.params.to_query(), "search%5Bterm%5D=foo");

    let absolute = UrlOptions::default().with_absolute(true);
    assert_eq!(
        pagy.compose_page_url(Some(2), &absolute),
        "http://example.com/foo?a=b&page=2"
    );
    assert_eq!(
        pagy.compose_page_url(Some(2), &UrlOptions::default().with_fragment("#target")),
        "/foo?a=b&page=2#target"
    );
    assert_eq!(
        pagy.compose_page_url(Some(2), &UrlOptions::default().with_fragment("top")),
        "/foo?a=b&page=2#top"
    );
    assert_eq!(
        pagy.compose_page_url(Some(2), &UrlOptions::default().with_path("/bar")),
        "/bar?a=b&page=2"
    );

    let mut p2 = Params::from_pairs([("a", "b"), ("c", "d")]);
    let mut request_params = Params::new();
    for (key, value) in p2.iter() {
        request_params.insert(key, value.clone());
    }
    p2.remove("a");
    let querified = offset_at(
        Request::new("", "/foo", request_params),
        OffsetOptions::new(100, 1, 20),
    );
    let url = querified.compose_page_url_with(Some(2), &opts, |params| {
        params.remove("a");
    });
    assert_eq!(url, "/foo?c=d&page=2");

    let client_limit = offset_at(
        Request::new("", "/foo", Params::new()),
        OffsetOptions::new(100, 1, 10).with_client_limit(50),
    );
    assert_eq!(
        client_limit.compose_page_url(Some(2), &opts),
        "/foo?page=2&limit=10"
    );
    assert_eq!(pagy.compose_page_template(&opts), "/foo?a=b&page=P ");
}

#[test]
fn page_urls_and_urls_hash_follow_previous_and_next() {
    let pagy = offset_at(
        Request::new("https://example.com", "/foo", Params::new()),
        OffsetOptions::new(100, 3, 20),
    );
    let opts = UrlOptions::default();
    assert_eq!(
        pagy.page_url(PageSelector::First, &opts).as_deref(),
        Some("/foo")
    );
    assert_eq!(
        pagy.page_url(PageSelector::Previous, &opts).as_deref(),
        Some("/foo?page=2")
    );
    assert_eq!(
        pagy.page_url(PageSelector::Current, &opts).as_deref(),
        Some("/foo?page=3")
    );
    assert_eq!(
        pagy.page_url(PageSelector::Page(5), &opts).as_deref(),
        Some("/foo?page=5")
    );
    assert_eq!(
        pagy.page_url(PageSelector::Next, &opts).as_deref(),
        Some("/foo?page=4")
    );
    assert_eq!(
        pagy.page_url(PageSelector::Last, &opts).as_deref(),
        Some("/foo?page=5")
    );

    let urls = pagy.urls_hash();
    assert_eq!(urls.first, "/foo");
    assert_eq!(urls.previous.as_deref(), Some("/foo?page=2"));
    assert_eq!(urls.next.as_deref(), Some("/foo?page=4"));
    assert_eq!(urls.last.as_deref(), Some("/foo?page=5"));
    assert_eq!(
        urls.pairs()
            .iter()
            .map(|(key, _)| key.as_str())
            .collect::<Vec<_>>(),
        vec!["first", "previous", "next", "last"]
    );

    let first = offset_at(
        Request::new("https://example.com", "/foo", Params::new()),
        OffsetOptions::new(100, 1, 20),
    );
    assert_eq!(first.page_url(PageSelector::Previous, &opts), None);
    assert!(first.urls_hash().previous.is_none());
    let last = offset_at(
        Request::new("https://example.com", "/foo", Params::new()),
        OffsetOptions::new(100, 5, 20),
    );
    assert_eq!(last.page_url(PageSelector::Next, &opts), None);
    assert!(last.urls_hash().next.is_none());

    let jsonapi = offset_at(
        Request::new("https://example.com", "/foo", Params::new()),
        OffsetOptions::new(100, 3, 20).with_jsonapi(true),
    );
    let api_urls = jsonapi.urls_hash();
    assert_eq!(
        api_urls
            .pairs()
            .iter()
            .map(|(key, _)| key.as_str())
            .collect::<Vec<_>>(),
        vec!["first", "prev", "next", "last"]
    );
    assert!(api_urls.previous.unwrap().contains("page%5Bpage%5D=2"));
}

#[test]
fn headers_hash_has_defaults_custom_map_and_jsonapi_rel() {
    let pagy = offset_at(
        Request::new("https://example.com", "/foo", Params::new()),
        OffsetOptions::new(100, 3, 20),
    );
    let headers = pagy.headers_hash();
    assert_eq!(
        headers.get("link"),
        Some(
            "<https://example.com/foo>; rel=\"first\", <https://example.com/foo?page=2>; rel=\"prev\", <https://example.com/foo?page=4>; rel=\"next\", <https://example.com/foo?page=5>; rel=\"last\""
        )
    );
    assert_eq!(headers.get("current-page"), Some("3"));
    assert_eq!(headers.get("page-limit"), Some("20"));
    assert_eq!(headers.get("total-pages"), Some("5"));
    assert_eq!(headers.get("total-count"), Some("100"));
    assert_eq!(
        headers.keys(),
        vec![
            "link",
            "current-page",
            "page-limit",
            "total-count",
            "total-pages"
        ]
    );

    let custom = pagy.headers_hash_with(
        &[("page", Some("X-Page")), ("limit", Some("X-Limit"))],
        &UrlOptions::default(),
    );
    assert_eq!(custom.get("X-Page"), Some("3"));
    assert_eq!(custom.get("X-Limit"), Some("20"));
    assert!(!custom.contains("current-page"));
    let ignored = pagy.headers_hash_map(&[("page", None)]);
    assert_eq!(ignored.keys(), vec!["link"]);

    let calendar_option = offset_at(
        Request::new("https://example.com", "/foo", Params::new()),
        OffsetOptions {
            calendar: true,
            ..OffsetOptions::new(100, 1, 20)
        },
    );
    assert!(!calendar_option.headers_hash().contains("page-limit"));
    assert_eq!(
        calendar_option.headers_hash().get("total-count"),
        Some("100")
    );
}

#[test]
fn data_hash_reports_values_urls_and_filters_calendar_keys() {
    let pagy = offset_at(
        Request::new("https://example.com", "/foo", Params::new()),
        OffsetOptions::new(100, 3, 20).with_absolute(true),
    );
    let opts = UrlOptions::default().with_absolute(true);
    let data = pagy.data_hash(None, &opts).unwrap();
    assert_eq!(data.get("count").and_then(DataValue::as_usize), Some(100));
    assert_eq!(data.get("page").and_then(DataValue::as_usize), Some(3));
    assert_eq!(data.get("previous").and_then(DataValue::as_usize), Some(2));
    assert_eq!(data.get("next").and_then(DataValue::as_usize), Some(4));
    assert_eq!(
        data.get("url_template").and_then(DataValue::as_str),
        Some("https://example.com/foo?page=P ")
    );
    let base = "https://example.com/foo?page=";
    assert_eq!(
        data.get("page_url").and_then(DataValue::as_str),
        Some("https://example.com/foo?page=3")
    );
    assert_eq!(
        data.get("current_url").and_then(DataValue::as_str),
        Some("https://example.com/foo?page=3")
    );
    assert_eq!(
        data.get("first_url").and_then(DataValue::as_str),
        Some("https://example.com/foo")
    );
    assert_eq!(
        data.get("previous_url").and_then(DataValue::as_str),
        Some("https://example.com/foo?page=2")
    );
    assert_eq!(
        data.get("next_url").and_then(DataValue::as_str),
        Some(&format!("{base}4")[..])
    );
    assert_eq!(
        data.get("last_url").and_then(DataValue::as_str),
        Some("https://example.com/foo?page=5")
    );

    let keys_only = pagy.data_hash(Some(&["page", "limit"]), &opts).unwrap();
    assert_eq!(keys_only.keys(), vec!["page", "limit"]);
    assert_eq!(
        keys_only.get("limit").and_then(DataValue::as_usize),
        Some(20)
    );

    let calendar = offset_at(
        Request::new("", "/foo", Params::new()),
        OffsetOptions {
            calendar: true,
            ..OffsetOptions::new(100, 3, 20)
        },
    );
    let filtered = calendar.data_hash(None, &UrlOptions::default()).unwrap();
    assert!(filtered.get("count").is_none());
    assert!(filtered.get("limit").is_none());
    assert_eq!(filtered.get("page").and_then(DataValue::as_usize), Some(3));

    assert!(matches!(
        pagy.data_hash(Some(&["unknown_key"]), &opts),
        Err(PagyError::Option { .. })
    ));
}

#[test]
fn info_tags_and_nav_helpers_render() {
    let empty = offset(0, 1, 10);
    assert_eq!(
        empty.info_tag(None, None),
        "<span class=\"pagy info\">No items found</span>"
    );
    let single = offset(5, 1, 10);
    assert_eq!(
        single.info_tag(None, None),
        "<span class=\"pagy info\">Displaying 5 items</span>"
    );
    let multiple = offset(100, 1, 20);
    assert_eq!(
        multiple.info_tag(None, None),
        "<span class=\"pagy info\">Displaying items 1-20 of 100 in total</span>"
    );
    assert_eq!(
        empty.info_tag(Some("my-info"), Some("products")),
        "<span id=\"my-info\" class=\"pagy info\">No products found</span>"
    );

    let pagy = offset_at(
        Request::new("", "/foo", Params::new()),
        OffsetOptions::new(100, 3, 20),
    );
    let opts = UrlOptions::default();
    assert_eq!(
        pagy.previous_tag(&opts),
        "<a href=\"/foo?page=2\" rel=\"prev\" aria-label=\"Previous\">&lt;</a>"
    );
    assert_eq!(
        pagy.next_tag(&opts),
        "<a href=\"/foo?page=4\" rel=\"next\" aria-label=\"Next\">&gt;</a>"
    );
    let first = offset_at(
        Request::new("", "/foo", Params::new()),
        OffsetOptions::new(100, 1, 20),
    );
    assert_eq!(
        first.previous_tag(&opts),
        "<a role=\"link\" aria-disabled=\"true\" aria-label=\"Previous\">&lt;</a>"
    );
    let nav = first.series_nav(&opts);
    assert!(nav.starts_with("<nav class=\"pagy series-nav\" aria-label=\"Pages\">"));
    assert!(nav.ends_with("</nav>"));
    assert!(nav.contains("aria-current=\"page\">1</a>"));

    let countless = Countless::from_count(3, 20).unwrap();
    let mut countless = Countless {
        last: Some(10),
        ..countless
    };
    countless.options.request = Some(Request::new("", "/foo", Params::new()));
    assert_eq!(
        countless.info_tag(None, None),
        "<span class=\"pagy info\">Page 3 of 10</span>"
    );
}

#[test]
fn countish_page_params_and_cache_rules() {
    let pagy = Countish::new(OffsetOptions::new(100, 1, 20)).unwrap();
    assert_eq!(pagy.compose_page_param(Some(2)), "2+100");
    assert_eq!(pagy.compose_page_param(None), "1+100");
    let epoched = Countish::new(OffsetOptions::new(100, 1, 20).with_epoch(999)).unwrap();
    assert_eq!(epoched.compose_page_param(Some(3)), "3+100+999");

    let parsed = parse_countish_param("2 100");
    assert_eq!(
        (parsed.page, parsed.count, parsed.epoch),
        (2, Some(100), None)
    );
    let bad_page = parse_countish_param("abc 50");
    assert_eq!((bad_page.page, bad_page.count), (1, Some(50)));
    let bad_count = parse_countish_param("3 -1");
    assert_eq!((bad_count.page, bad_count.count), (3, None));
    let huge_count = parse_countish_param(&format!("3 {}", "9".repeat(400)));
    assert_eq!(huge_count.count, None);

    let cached = parse_countish_param("2 100 999");
    let no_ttl = resolve_countish_count(&cached, 50, None, 1050, None);
    assert_eq!(
        no_ttl,
        CountishResolution {
            count: 100,
            epoch: None
        }
    );
    let ongoing = resolve_countish_count(&cached, 50, Some(100), 1050, None);
    assert_eq!(
        ongoing,
        CountishResolution {
            count: 100,
            epoch: Some(999)
        }
    );
    let expired = resolve_countish_count(&cached, 50, Some(100), 1200, None);
    assert_eq!(
        expired,
        CountishResolution {
            count: 50,
            epoch: Some(1200)
        }
    );
    let explicit = resolve_countish_count(&cached, 50, Some(100), 1200, Some(200));
    assert_eq!(
        explicit,
        CountishResolution {
            count: 200,
            epoch: Some(1200)
        }
    );
    let plus_separator = parse_countish_param("2+100+999");
    assert_eq!(plus_separator, cached);
}

#[test]
fn countish_paginates_with_cached_count() {
    let request = Request::from_options(RequestOptions::new(
        "",
        "/pets",
        Params::from_pairs([("page", "2 100")]),
    ));
    let items: Vec<usize> = (0..50).collect();
    let (pagy, records) =
        Countish::paginate_slice(&items, &request, OffsetOptions::new(0, 1, 20), 1_000).unwrap();
    assert_eq!((pagy.count(), pagy.page(), pagy.limit()), (100, 2, 20));
    assert_eq!(pagy.last(), 5);
    assert_eq!(records, &items[20..40]);
    assert_eq!(
        pagy.compose_page_url(Some(2), &UrlOptions::default()),
        "/pets?page=2+100"
    );

    let malformed = Request::from_options(RequestOptions::new(
        "",
        "/pets",
        Params::from_pairs([("page", "abc 50")]),
    ));
    let (pagy, _) = Countish::paginate_slice(
        &items[..50],
        &malformed,
        OffsetOptions::new(0, 1, 20),
        1_000,
    )
    .unwrap();
    assert_eq!((pagy.page(), pagy.count(), pagy.last()), (1, 50, 3));

    let (explicit_zero, _) = Countish::paginate_slice(
        &items[..50],
        &request,
        OffsetOptions::new(0, 1, 20).with_count(0),
        1_000,
    )
    .unwrap();
    assert_eq!((explicit_zero.count(), explicit_zero.last()), (0, 1));
}

#[test]
fn countless_records_infer_next_and_empty_pages() {
    let mut pagy = Countless::new(OffsetOptions::new(0, 1, 10)).unwrap();
    assert_eq!(
        (pagy.page, pagy.limit, pagy.offset, pagy.last),
        (1, 10, 0, None)
    );
    let items: Vec<usize> = (1..=11).collect();
    assert_eq!(pagy.records(&items), &items[..10]);
    assert_eq!(
        (pagy.last, pagy.next, pagy.in_count),
        (Some(2), Some(2), 10)
    );
    assert_eq!((pagy.from, pagy.to, pagy.previous), (1, 10, None));

    let mut end = Countless::new(OffsetOptions::new(0, 1, 10)).unwrap();
    let five: Vec<usize> = (1..=5).collect();
    assert_eq!(end.records(&five), &five[..]);
    assert_eq!((end.last, end.next), (Some(1), None));

    let mut blank = Countless::new(OffsetOptions::new(0, 1, 10)).unwrap();
    assert!(blank.records::<usize>(&[]).is_empty());
    assert_eq!(
        (blank.count, blank.last, blank.in_count),
        (Some(0), Some(1), 0)
    );

    let mut out_of_range = Countless::new(OffsetOptions::new(0, 2, 10)).unwrap();
    assert!(out_of_range.records::<usize>(&[]).is_empty());
    assert_eq!(
        (out_of_range.last, out_of_range.previous, out_of_range.next),
        (Some(1), Some(1), None)
    );

    let mut headless =
        Countless::new(OffsetOptions::new(0, usize::MAX, 10).with_headless(true)).unwrap();
    assert_eq!(headless.last, None);
    assert!(headless.records(&items).is_empty());
    assert_eq!(headless.offset, MAX_OFFSET);
    assert_eq!(headless.next, None);

    let mut known = Countless::new(OffsetOptions::new(0, 2, 10).with_last(5)).unwrap();
    known.finalize(11);
    assert_eq!(
        (known.last, known.next, known.in_count),
        (Some(5), Some(3), 10)
    );
    assert_eq!((known.from, known.to), (11, 20));

    assert_eq!(known.compose_page_param(Some(3)), "3+5");
    assert_eq!(known.compose_page_param(None), "1+5");
    assert_eq!(parse_countless_param("2 5"), (2, Some(5)));
    assert_eq!(parse_countless_param("2+5"), (2, Some(5)));
    assert_eq!(parse_countless_param("bad"), (1, None));
}

#[test]
fn countless_paginates_slices_with_page_and_last_hints() {
    let items: Vec<usize> = (1..=60).collect();
    let request = Request::from_options(RequestOptions::new(
        "",
        "/pets",
        Params::from_pairs([("page", "2 5")]),
    ));
    let (pagy, records) =
        Countless::paginate_slice(&items, &request, OffsetOptions::new(0, 1, 20)).unwrap();
    assert_eq!((pagy.page, pagy.last, pagy.next), (2, Some(5), Some(3)));
    assert_eq!(records.len(), 20);
    assert_eq!(records[0], 21);
    assert_eq!(
        pagy.compose_page_url(Some(2), &UrlOptions::default()),
        "/pets?page=2+5"
    );

    let no_hint = Request::from_options(RequestOptions::new(
        "",
        "/pets",
        Params::from_pairs([("page", "2")]),
    ));
    let (pagy, _) =
        Countless::paginate_slice(&items[..50], &no_hint, OffsetOptions::new(0, 1, 20)).unwrap();
    assert_eq!((pagy.page, pagy.last), (2, Some(3)));
}

#[test]
fn offset_from_request_resolves_params_and_explicit_page() {
    let request = Request::from_options(RequestOptions::new(
        "",
        "/items",
        Params::from_pairs([("page", "2"), ("limit", "5")]),
    ));
    let items: Vec<usize> = (1..=20).collect();
    let (pagy, slice) = Offset::paginate_slice(
        &items,
        &request,
        OffsetOptions::new(0, 1, 10).with_client_limit(20),
    )
    .unwrap();
    assert_eq!((pagy.page, pagy.limit, pagy.count), (2, 5, 20));
    assert_eq!(slice, &[6, 7, 8, 9, 10]);

    let explicit =
        Offset::from_request(20, &request, OffsetOptions::new(0, 1, 10).with_page(1)).unwrap();
    assert_eq!(explicit.page, 1);

    let merged = Request::new("", "/items", Params::new());
    let via_core = compose_url_core::<fn(&mut Params)>(
        &merged,
        &super::url::UrlDefaults::from_offset_options(&OffsetOptions::default()),
        super::url::PageParam::Value("2".into()),
        &UrlOptions::default(),
        None,
    );
    assert_eq!(via_core, "/items?page=2");
}

#[test]
fn legacy_pagy_converts_to_offset_family() {
    let legacy = Pagy::new(100, 2, 10).unwrap();
    assert_eq!(legacy.pages(), 10);
    assert_eq!(legacy.in_count(), 10);
    let converted = legacy.to_offset();
    assert_eq!(
        (converted.page, converted.limit, converted.from),
        (2, 10, 11)
    );
    assert_eq!(
        legacy.info_tag(None, None),
        "<span class=\"pagy info\">Displaying items 11-20 of 100 in total</span>"
    );
}
