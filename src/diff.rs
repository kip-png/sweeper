use crate::state::VariantState;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Event {
    New,
    Restock,
    PriceDrop { from: i64, to: i64 },
}

pub fn classify(prev: Option<&VariantState>, now: &VariantState) -> Option<Event> {
    if !now.available {
        return None;
    }
    match prev {
        None => Some(Event::New),
        Some(p) if !p.available => Some(Event::Restock),
        Some(p) if now.price_cents < p.price_cents => Some(Event::PriceDrop {
            from: p.price_cents,
            to: now.price_cents,
        }),
        Some(_) => None,
    }
}
