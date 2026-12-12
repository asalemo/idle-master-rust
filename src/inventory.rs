//! Only asset IDs and their game survive a complete read. Never persist inventory data.
use crate::{badges::Web, worker::STOP};
use reqwest::{blocking::Client, header::COOKIE, redirect::Policy};
use serde_json::Value;
use std::{
    collections::{HashMap, HashSet},
    io::Read,
    sync::atomic::Ordering,
    time::{Duration, Instant},
};

pub type Snapshot = HashMap<u64, u32>;

fn number(v: &Value) -> Option<u64> {
    v.as_u64().or_else(|| v.as_str()?.parse().ok())
}

fn tag<'a>(tags: &'a [Value], kind: &str) -> Option<&'a str> {
    tags.iter().find(|t| t["category"] == kind)?["internal_name"].as_str()
}

fn key(v: &Value) -> Option<(u64, u64)> {
    Some((number(&v["classid"])?, number(&v["instanceid"])?))
}

// A partial baseline could make old cards look new. Reject gaps and overlapping pages.
fn snapshot(mut read: impl FnMut(Option<u64>) -> Option<Value>) -> Option<Snapshot> {
    let mut cards = Snapshot::new();
    let mut seen = HashSet::new();
    let mut cursor = None;
    let mut total = None;
    for _ in 0..6 {
        let page = read(cursor)?;
        if number(&page["success"]) != Some(1) {
            return None;
        }
        let count = usize::try_from(number(&page["total_inventory_count"])?).ok()?;
        if total.replace(count).is_some_and(|n| n != count) || count > 12_000 {
            return None;
        }
        let more = match page.get("more_items") {
            None | Some(Value::Bool(false)) => false,
            Some(Value::Bool(true)) => true,
            Some(v) => match number(v)? {
                0 => false,
                1 => true,
                _ => return None,
            },
        };
        if count == 0 {
            let empty = page
                .get("assets")
                .is_none_or(|a| a.as_array().is_some_and(Vec::is_empty));
            return (empty && !more).then_some(cards);
        }
        let mut classes = HashMap::new();
        for desc in page["descriptions"].as_array()? {
            let code = key(desc)?;
            let tags = desc["tags"].as_array()?;
            let class = tag(tags, "item_class")?;
            let game = if class == "item_class_2" {
                let game = tag(tags, "Game")
                    .and_then(|s| s.strip_prefix("app_")?.parse::<u32>().ok())
                    .or_else(|| u32::try_from(number(&desc["market_fee_app"])?).ok())?;
                if game == 0 {
                    return None;
                }
                Some(game)
            } else {
                None
            };
            if classes.insert(code, game).is_some() {
                return None;
            }
        }
        for item in page["assets"].as_array()? {
            let asset = number(&item["assetid"])?;
            if asset == 0
                || !seen.insert(asset)
                || number(&item["appid"]) != Some(753)
                || number(&item["contextid"]) != Some(6)
            {
                return None;
            }
            if let Some(game) = classes.get(&key(item)?)? {
                if number(&item["amount"]) != Some(1) {
                    return None;
                }
                cards.insert(asset, *game);
            }
        }
        if !more {
            return (seen.len() == count).then_some(cards);
        }
        let next = number(&page["last_assetid"])?;
        if !seen.contains(&next) || Some(next) == cursor || seen.len() >= count {
            return None;
        }
        cursor = Some(next);
    }
    None
}

pub fn read(web: &Web) -> Option<Snapshot> {
    let client = Client::builder().redirect(Policy::none()).build().ok()?;
    let begin = Instant::now();
    snapshot(|cursor| {
        if cursor.is_some() {
            std::thread::sleep(Duration::from_millis(850));
        }
        if STOP.load(Ordering::Relaxed) {
            return None;
        }
        let mut url = format!(
            "https://steamcommunity.com/inventory/{}/753/6?l=english&count=2000",
            web.id
        );
        if let Some(id) = cursor {
            url.push_str(&format!("&start_assetid={id}"))
        }
        let timeout = Duration::from_secs(14).checked_sub(begin.elapsed())?;
        let response = client
            .get(url)
            .header(COOKIE, web.cookie.clone())
            .timeout(timeout.min(Duration::from_secs(8)))
            .send()
            .ok()?;
        if response.status() != reqwest::StatusCode::OK {
            return None;
        }
        let mut data = Vec::new();
        const LIMIT: u64 = 20 * 1024 * 1024;
        response.take(LIMIT + 1).read_to_end(&mut data).ok()?;
        if data.len() as u64 > LIMIT {
            return None;
        }
        serde_json::from_slice(&data).ok()
    })
}

pub fn received(before: &Snapshot, now: &Snapshot, game: u32, decreases: u64) -> u64 {
    decreases.min(
        now.iter()
            .filter(|(id, app)| **app == game && !before.contains_key(*id))
            .count() as u64,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn page(id: &str, class: &str) -> Value {
        json!({"success":1,"total_inventory_count":1,
          "assets":[{"assetid":id,"appid":753,"contextid":"6","classid":"987","instanceid":"1","amount":"1"}],
          "descriptions":[{"classid":"987","instanceid":"1","tags":[
            {"category":"Game","internal_name":"app_42"},
            {"category":"item_class","internal_name":class}]}]})
    }

    #[test]
    fn only_a_matching_card_and_a_badge_change_can_confirm_receipt() {
        let before = snapshot(|_| Some(page("111", "item_class_2"))).unwrap();
        let after = snapshot(|_| Some(page("112", "item_class_2"))).unwrap();
        let background = snapshot(|_| Some(page("113", "item_class_3"))).unwrap();
        assert_eq!(received(&before, &after, 42, 0), 0);
        assert_eq!(received(&before, &before, 42, 1), 0);
        assert_eq!(received(&before, &after, 43, 1), 0);
        assert_eq!(received(&before, &background, 42, 1), 0);
        assert_eq!(received(&before, &after, 42, 3), 1);
    }

    #[test]
    fn incomplete_or_ambiguous_inventory_cannot_be_a_baseline() {
        let mut partial = page("111", "item_class_2");
        partial["total_inventory_count"] = json!(2);
        assert!(snapshot(|_| Some(partial.clone())).is_none());
        partial["more_items"] = json!(1);
        partial["last_assetid"] = json!("111");
        assert!(snapshot(|_| Some(partial.clone())).is_none());
        assert!(snapshot(|_| None).is_none());
        assert!(snapshot(|_| Some(json!({"success":0}))).is_none());
        assert!(
            snapshot(|_| Some(json!({"success":1,"total_inventory_count":0,"more_items":true})))
                .is_none()
        );
        assert!(
            snapshot(|_| Some(json!({"success":1,"total_inventory_count":0})))
                .unwrap()
                .is_empty()
        );
        let mut malformed = page("111", "item_class_2");
        malformed["descriptions"] = json!([]);
        assert!(snapshot(|_| Some(malformed.clone())).is_none());
        let complete = snapshot(|cursor| {
            if cursor.is_none() {
                return Some(partial.clone());
            }
            assert_eq!(cursor, Some(111));
            let mut last = page("112", "item_class_2");
            last["total_inventory_count"] = json!(2);
            Some(last)
        })
        .unwrap();
        assert_eq!(received(&Snapshot::new(), &complete, 42, 2), 2);
    }
}
