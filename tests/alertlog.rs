use sweeper::{
    alertlog::{AlertRecord, append, read_all},
    diff::Event,
};

fn rec(at: u64, event: Event) -> AlertRecord {
    AlertRecord {
        at,
        event,
        store: "s".into(),
        variant_id: at,
        product_title: "P".into(),
        variant_title: "V".into(),
        url: "https://s.test/products/p".into(),
        image: None,
        price_cents: 100,
    }
}

#[test]
fn append_then_read_newest_first_skipping_junk() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("a.jsonl");
    assert!(read_all(&p).unwrap().is_empty(), "missing file is empty");
    append(&p, &[rec(1, Event::New), rec(2, Event::Restock)]).unwrap();
    std::fs::write(&p, std::fs::read_to_string(&p).unwrap() + "not json\n").unwrap();
    append(&p, &[rec(3, Event::PriceDrop { from: 200, to: 100 })]).unwrap();
    append(&p, &[]).unwrap();
    let all = read_all(&p).unwrap();
    assert_eq!(all.iter().map(|r| r.at).collect::<Vec<_>>(), vec![3, 2, 1]);
    assert_eq!(all[0].event, Event::PriceDrop { from: 200, to: 100 });
    let line = std::fs::read_to_string(&p).unwrap();
    assert!(
        line.contains(r#""event":{"kind":"price_drop","from":200,"to":100}"#),
        "{line}"
    );
}
