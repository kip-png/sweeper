use sweeper::state::{State, VariantState};

const A: VariantState = VariantState {
    price_cents: 16900,
    available: true,
};

#[test]
fn missing_file_is_empty_state() {
    let dir = tempfile::tempdir().unwrap();
    assert!(
        State::load(&dir.path().join("none.json"))
            .unwrap()
            .variants
            .is_empty()
    );
}

#[test]
fn save_load_roundtrip_no_tmp_left() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("s.json");
    let mut st = State::default();
    st.set("shop", 11, A);
    st.save(&path).unwrap();
    assert_eq!(State::load(&path).unwrap().get("shop", 11), Some(&A));
    assert!(!dir.path().join("s.json.tmp").exists());
}

#[test]
fn stores_do_not_collide_and_restore_works() {
    let mut st = State::default();
    st.set("a", 1, A);
    st.set(
        "b",
        1,
        VariantState {
            price_cents: 1,
            available: false,
        },
    );
    assert_eq!(st.get("a", 1).unwrap().price_cents, 16900);
    st.restore("a", 1, None);
    assert!(st.get("a", 1).is_none());
    st.restore("b", 1, Some(A));
    assert_eq!(st.get("b", 1), Some(&A));
}

#[test]
fn corrupt_or_wrong_version_errors() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("s.json");
    std::fs::write(&p, "nope").unwrap();
    assert!(State::load(&p).is_err());
    std::fs::write(&p, r#"{"version":99,"variants":{}}"#).unwrap();
    assert!(
        State::load(&p)
            .unwrap_err()
            .to_string()
            .contains("unsupported")
    );
}
