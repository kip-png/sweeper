use sweeper::{
    diff::{Event, classify},
    state::VariantState,
};

fn vs(price_cents: i64, available: bool) -> VariantState {
    VariantState {
        price_cents,
        available,
    }
}

#[test]
fn unavailable_never_alerts() {
    assert_eq!(classify(None, &vs(100, false)), None);
}
#[test]
fn first_seen_is_new() {
    assert_eq!(classify(None, &vs(100, true)), Some(Event::New));
}
#[test]
fn restock() {
    assert_eq!(
        classify(Some(&vs(100, false)), &vs(100, true)),
        Some(Event::Restock)
    );
}
#[test]
fn price_drop() {
    assert_eq!(
        classify(Some(&vs(100, true)), &vs(90, true)),
        Some(Event::PriceDrop { from: 100, to: 90 })
    );
}
#[test]
fn unchanged_or_rise_is_quiet() {
    assert_eq!(classify(Some(&vs(100, true)), &vs(100, true)), None);
    assert_eq!(classify(Some(&vs(100, true)), &vs(120, true)), None);
}
