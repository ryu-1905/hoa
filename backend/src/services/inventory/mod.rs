use std::{cmp::Reverse, collections::HashMap};

use chrono::{Duration, NaiveDate};
use uuid::Uuid;

use crate::models::inventory::{InventorySummary, Item, ItemRow, Location};

pub mod household;
pub mod items;
pub mod locations;
pub mod logs;
pub mod shopping;

pub(crate) const EXPIRING_SOON_DAYS: i64 = 7;

pub(crate) fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

pub(crate) fn is_urgent(item: &Item) -> bool {
    item.quantity <= 0.0 || (item.min_quantity > 0.0 && item.quantity <= item.min_quantity)
}

pub(crate) fn is_expiring_or_expired(item: &Item, today: NaiveDate) -> bool {
    matches!(item.expires_at, Some(date) if date <= today + Duration::days(EXPIRING_SOON_DAYS))
}

fn stock_priority(item: &Item) -> u8 {
    if item.quantity <= 0.0 {
        0
    } else if item.min_quantity > 0.0 && item.quantity <= item.min_quantity {
        1
    } else {
        2
    }
}

pub(crate) fn attach_locations_and_sort(rows: Vec<ItemRow>, locations: &[Location]) -> Vec<Item> {
    let location_names: HashMap<Uuid, &str> =
        locations.iter().map(|l| (l.id, l.name.as_str())).collect();

    let mut items: Vec<Item> = rows
        .into_iter()
        .map(|row| {
            let location_name = row
                .location_id
                .and_then(|id| location_names.get(&id).copied())
                .map(str::to_string);
            Item::from_row(row, location_name)
        })
        .collect();

    items.sort_by_key(|item| {
        (
            stock_priority(item),
            item.expires_at.is_none(),
            item.expires_at,
            Reverse(item.updated_at),
        )
    });

    items
}

pub(crate) fn compute_summary(items: &[Item], today: NaiveDate) -> InventorySummary {
    let soon_cutoff = today + Duration::days(EXPIRING_SOON_DAYS);
    let mut out_of_stock_count = 0usize;
    let mut low_stock_count = 0usize;
    let mut expiring_soon_count = 0usize;
    let mut expired_count = 0usize;

    for item in items {
        if item.quantity <= 0.0 {
            out_of_stock_count += 1;
        } else if item.min_quantity > 0.0 && item.quantity <= item.min_quantity {
            low_stock_count += 1;
        }

        if let Some(date) = item.expires_at {
            if date < today {
                expired_count += 1;
            } else if date <= soon_cutoff {
                expiring_soon_count += 1;
            }
        }
    }

    InventorySummary {
        total_items: items.len(),
        out_of_stock_count,
        low_stock_count,
        expiring_soon_count,
        expired_count,
    }
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, Utc};

    use super::*;

    fn make_item(
        name: &str,
        location_id: Option<Uuid>,
        quantity: f64,
        min_quantity: f64,
        expires_at: Option<NaiveDate>,
        updated_at: DateTime<Utc>,
    ) -> ItemRow {
        ItemRow {
            id: Uuid::from_u128(1),
            household_id: Uuid::from_u128(2),
            location_id,
            name: name.to_string(),
            category: "Thực phẩm".to_string(),
            quantity,
            unit: "cái".to_string(),
            min_quantity,
            expires_at,
            note: String::new(),
            created_at: updated_at,
            updated_at,
        }
    }

    fn make_location(id: Uuid, name: &str) -> Location {
        Location {
            id,
            household_id: Uuid::from_u128(2),
            name: name.to_string(),
            sort_order: 1,
            floor: 1,
            map_x: Some(0),
            map_y: Some(0),
            map_w: 2,
            map_h: 2,
            map_color: "indigo".to_string(),
            created_at: Utc::now(),
        }
    }

    #[test]
    fn round2_rounds_to_two_decimals() {
        assert_eq!(round2(1.234), 1.23);
        assert_eq!(round2(1.235), 1.24);
        assert_eq!(round2(2.0), 2.0);
    }

    #[test]
    fn is_urgent_respects_zero_min_quantity() {
        let now = Utc::now();
        let disabled_low = Item::from_row(make_item("Muối", None, 1.0, 0.0, None, now), None);
        let zero_qty_disabled_low =
            Item::from_row(make_item("Tiêu", None, 0.0, 0.0, None, now), None);
        let low = Item::from_row(make_item("Sữa", None, 2.0, 2.0, None, now), None);
        let ok = Item::from_row(make_item("Gạo", None, 3.0, 2.0, None, now), None);

        assert!(!is_urgent(&disabled_low));
        assert!(is_urgent(&zero_qty_disabled_low));
        assert!(is_urgent(&low));
        assert!(!is_urgent(&ok));
    }

    #[test]
    fn is_expiring_or_expired_checks_seven_day_window() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 26).unwrap();
        let now = Utc::now();

        let expired = Item::from_row(make_item("A", None, 1.0, 0.0, today.pred_opt(), now), None);
        let day7 = Item::from_row(
            make_item("B", None, 1.0, 0.0, Some(today + Duration::days(7)), now),
            None,
        );
        let day8 = Item::from_row(
            make_item("C", None, 1.0, 0.0, Some(today + Duration::days(8)), now),
            None,
        );
        let none = Item::from_row(make_item("D", None, 1.0, 0.0, None, now), None);

        assert!(is_expiring_or_expired(&expired, today));
        assert!(is_expiring_or_expired(&day7, today));
        assert!(!is_expiring_or_expired(&day8, today));
        assert!(!is_expiring_or_expired(&none, today));
    }

    #[test]
    fn attach_locations_and_sort_orders_by_priority_expiry_and_updated() {
        let loc_id = Uuid::from_u128(10);
        let locations = vec![make_location(loc_id, "Tủ lạnh")];
        let t1 = DateTime::from_timestamp(1_700_000_000, 0).unwrap();
        let t2 = DateTime::from_timestamp(1_700_000_100, 0).unwrap();
        let d1 = NaiveDate::from_ymd_opt(2026, 12, 27);
        let d2 = NaiveDate::from_ymd_opt(2026, 12, 30);

        let rows = vec![
            make_item("ok-none-old", None, 5.0, 1.0, None, t1),
            make_item("ok-none-new", None, 5.0, 1.0, None, t2),
            make_item("ok-d2", Some(loc_id), 5.0, 1.0, d2, t1),
            make_item("ok-d1", Some(loc_id), 5.0, 1.0, d1, t1),
            make_item("low", None, 1.0, 2.0, None, t1),
            make_item("out", Some(loc_id), 0.0, 1.0, None, t1),
        ];

        let sorted = attach_locations_and_sort(rows, &locations);
        let names: Vec<&str> = sorted.iter().map(|i| i.name.as_str()).collect();
        assert_eq!(
            names,
            vec!["out", "low", "ok-d1", "ok-d2", "ok-none-new", "ok-none-old"]
        );
        assert_eq!(sorted[0].location_name.as_deref(), Some("Tủ lạnh"));
        assert_eq!(sorted[1].location_name, None);
    }

    #[test]
    fn compute_summary_counts_all_buckets() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 26).unwrap();
        let now = Utc::now();
        let items = vec![
            Item::from_row(
                make_item("out", None, 0.0, 1.0, today.pred_opt(), now),
                None,
            ),
            Item::from_row(
                make_item("low", None, 1.0, 2.0, Some(today + Duration::days(3)), now),
                None,
            ),
            Item::from_row(
                make_item("ok", None, 5.0, 1.0, Some(today + Duration::days(30)), now),
                None,
            ),
        ];

        let summary = compute_summary(&items, today);
        assert_eq!(summary.total_items, 3);
        assert_eq!(summary.out_of_stock_count, 1);
        assert_eq!(summary.low_stock_count, 1);
        assert_eq!(summary.expired_count, 1);
        assert_eq!(summary.expiring_soon_count, 1);
    }
}
