use sweeper::config::parse_toml;

const GOOD: &str = r#"
[alerts]

[[stores]]
name = "ferro"
base_url = "https://www.ferroconcepts.com"

[[watches]]
store = "ferro"
title_regex = "(?i)slickster"
max_price_cents = 20000
"#;

#[test]
fn parses_good_config() {
    let cfg = parse_toml(GOOD).unwrap();
    assert_eq!(cfg.stores.len(), 1);
    assert_eq!(cfg.watches[0].max_price_cents, Some(20000));
    assert!(cfg.alerts.discord_webhook.is_none());
}

#[test]
fn rejects_unknown_store() {
    let bad = GOOD.replace("store = \"ferro\"", "store = \"nope\"");
    assert!(
        parse_toml(&bad)
            .unwrap_err()
            .to_string()
            .contains("unknown store")
    );
}

#[test]
fn rejects_bad_regex() {
    let bad = GOOD.replace("(?i)slickster", "(unclosed");
    assert!(
        parse_toml(&bad)
            .unwrap_err()
            .to_string()
            .contains("title_regex")
    );
}

#[test]
fn rejects_duplicate_store_and_typos() {
    let dup = format!("{GOOD}\n[[stores]]\nname = \"ferro\"\nbase_url = \"https://x.test\"\n");
    assert!(
        parse_toml(&dup)
            .unwrap_err()
            .to_string()
            .contains("duplicate store")
    );
    let typo = GOOD.replace("max_price_cents", "max_price");
    assert!(parse_toml(&typo).is_err());
}

#[test]
fn rejects_colon_name_bad_scheme_negative_cap() {
    assert!(parse_toml(&GOOD.replace("name = \"ferro\"", "name = \"a:b\"")).is_err());
    assert!(parse_toml(&GOOD.replace("https://www", "ftp://www")).is_err());
    assert!(parse_toml(&GOOD.replace("20000", "-1")).is_err());
}

mod edits {
    use sweeper::config::{Watch, add_watch, load, remove_watch};

    const FILE: &str = "# top comment\n[[stores]]\nname = \"ferro\" # inline note\nbase_url = \"https://f.test\"\n\n[[watches]]\nstore = \"ferro\"\ntitle_regex = \"(?i)slickster\"\n";

    fn w(store: &str, re: &str, cap: Option<i64>) -> Watch {
        Watch {
            store: store.into(),
            title_regex: re.into(),
            max_price_cents: cap,
        }
    }

    #[test]
    fn add_keeps_comments_and_validates() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("sweep.toml");
        std::fs::write(&p, FILE).unwrap();
        let cfg = add_watch(&p, &w("ferro", "(?i)dumpster", Some(9000))).unwrap();
        assert_eq!(cfg.watches.len(), 2);
        let text = std::fs::read_to_string(&p).unwrap();
        assert!(
            text.contains("# top comment") && text.contains("# inline note"),
            "{text}"
        );
        assert_eq!(load(&p).unwrap().watches[1].max_price_cents, Some(9000));

        let before = std::fs::read_to_string(&p).unwrap();
        assert!(
            add_watch(&p, &w("ferro", "(?i)dumpster", Some(9000)))
                .unwrap_err()
                .to_string()
                .contains("already exists")
        );
        assert!(add_watch(&p, &w("nope", "x", None)).is_err());
        assert!(add_watch(&p, &w("ferro", "(unclosed", None)).is_err());
        assert_eq!(
            std::fs::read_to_string(&p).unwrap(),
            before,
            "failed edits never touch the file"
        );
        assert!(!dir.path().join("sweep.toml.tmp").exists());
    }

    #[test]
    fn add_to_config_without_watches_then_remove() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("sweep.toml");
        std::fs::write(
            &p,
            "[[stores]]\nname = \"a\"\nbase_url = \"https://a.test\"\n",
        )
        .unwrap();
        add_watch(&p, &w("a", "one", None)).unwrap();
        add_watch(&p, &w("a", "two", None)).unwrap();
        let cfg = remove_watch(&p, 0).unwrap();
        assert_eq!(
            cfg.watches
                .iter()
                .map(|w| w.title_regex.as_str())
                .collect::<Vec<_>>(),
            vec!["two"]
        );
        assert!(remove_watch(&p, 5).is_err());
        assert!(remove_watch(&p, 0).unwrap().watches.is_empty());
    }
}
