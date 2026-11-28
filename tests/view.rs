use sweeper::{
    alertlog::AlertRecord,
    config::parse_toml,
    diff::Event,
    state::{ItemInfo, State, VariantState},
    view::{Runtime, build, watch_id, watch_label},
};

fn info(handle: &str, title: &str, variant: &str) -> ItemInfo {
    ItemInfo {
        handle: handle.into(),
        product_title: title.into(),
        variant_title: variant.into(),
        url: format!("https://s.test/products/{handle}"),
        image: Some(format!("https://cdn.test/{handle}.jpg")),
        first_seen: 1,
        last_seen: 2,
        listed: true,
        prev_price_cents: None,
        price_changed_at: None,
        stock_changed_at: None,
    }
}

fn put(st: &mut State, store: &str, id: u64, i: ItemInfo, price: i64, available: bool) {
    st.set(
        store,
        id,
        VariantState {
            price_cents: price,
            available,
        },
    );
    st.items.insert(State::key(store, id), i);
}

fn rt(now: u64) -> Runtime {
    Runtime {
        now,
        sweeping: false,
        every_minutes: Some(30),
        next_sweep_at: None,
        discord: false,
    }
}

const CFG: &str = r#"
[alerts]
discord_webhook = "https://discord.test/SECRET"
[[stores]]
name = "a"
base_url = "https://a.test"
[[stores]]
name = "b"
base_url = "https://b.test"
[[watches]]
store = "a"
title_regex = "(?i)jacket"
max_price_cents = 30000
[[watches]]
store = "a"
title_regex = "(?i)tin cloth"
"#;

#[test]
fn groups_variants_into_products_with_counts() {
    let cfg = parse_toml(CFG).unwrap();
    let mut st = State::default();
    put(
        &mut st,
        "a",
        2,
        info("tcj", "Tin Cloth Jacket", "L"),
        32500,
        true,
    );
    put(
        &mut st,
        "a",
        1,
        info("tcj", "Tin Cloth Jacket", "M"),
        29900,
        true,
    );
    put(
        &mut st,
        "a",
        3,
        info("cheap", "Field Jacket", "S"),
        9900,
        false,
    );
    put(&mut st, "a", 4, info("hat", "Wool Hat", "OS"), 4500, true); // unwatched: hidden
    put(
        &mut st,
        "b",
        5,
        info("tcj", "Tin Cloth Jacket", "L"),
        100,
        true,
    ); // store b has no watches
    let alerts = vec![AlertRecord {
        at: 990,
        event: Event::PriceDrop { from: 2, to: 1 },
        store: "a".into(),
        variant_id: 1,
        product_title: "x".into(),
        variant_title: "y".into(),
        url: "u".into(),
        image: None,
        price_cents: 1,
    }];
    let snap = build(&cfg, &st, alerts, rt(1000));

    assert_eq!(snap.products.len(), 2);
    let tcj = snap.products.iter().find(|p| p.handle == "tcj").unwrap();
    assert_eq!(
        tcj.variants.iter().map(|v| v.id).collect::<Vec<_>>(),
        vec![1, 2],
        "ordered by variant id"
    );
    assert_eq!(tcj.cap_cents, None, "an uncapped watch matches, so no cap");
    assert_eq!(
        (tcj.in_stock, tcj.deals, tcj.min_price_cents),
        (2, 2, 29900)
    );
    assert_eq!(tcj.watch_ids.len(), 2);
    let cheap = snap.products.iter().find(|p| p.handle == "cheap").unwrap();
    assert_eq!((cheap.cap_cents, cheap.deals), (Some(30000), 0));
    assert_eq!(snap.products[0].handle, "tcj", "deals sort first");

    assert_eq!(
        (
            snap.totals.tracked,
            snap.totals.in_stock,
            snap.totals.deals,
            snap.totals.drops_7d
        ),
        (3, 2, 2, 1)
    );
    let jw = snap.watches.iter().find(|w| w.label == "jacket").unwrap();
    assert_eq!(
        (jw.matched, jw.in_stock, jw.deals, jw.products),
        (3, 2, 1, 2)
    );
    assert_eq!(
        (jw.stock_products, jw.deal_products),
        (1, 1),
        "product-level, own cap"
    );
    assert_eq!(
        (
            snap.totals.products,
            snap.totals.stock_products,
            snap.totals.deal_products
        ),
        (2, 1, 1)
    );
    assert_eq!(
        snap.stores.iter().map(|s| s.watches).collect::<Vec<_>>(),
        vec![2, 0]
    );
    assert!(snap.seeded && snap.alerts.len() == 1);

    let json = serde_json::to_string(&snap).unwrap();
    assert!(
        !json.contains("SECRET"),
        "snapshot must never carry the webhook"
    );
}

#[test]
fn labels_and_ids() {
    assert_eq!(
        watch_label("(?i)tin cloth"),
        ("tin cloth".to_string(), false)
    );
    assert_eq!(
        watch_label(r"(?i)a\.b \(x\)"),
        ("a.b (x)".to_string(), false)
    );
    assert_eq!(watch_label("^Slick.*r$"), ("^Slick.*r$".to_string(), true));
    let cfg = parse_toml(CFG).unwrap();
    let a = watch_id(&cfg.watches[0]);
    assert_eq!(a.len(), 16);
    assert_eq!(a, watch_id(&cfg.watches[0].clone()));
    assert_ne!(a, watch_id(&cfg.watches[1]));
}
