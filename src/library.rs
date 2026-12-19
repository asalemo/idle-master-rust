//! Read-only catalog. No entry here can authorize a game launch.
use crate::{
    Result,
    badges::{Badge, Web},
    insights::Cache,
};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet, HashSet},
    io::Read,
    time::Duration,
};

pub fn rows(
    items: &BTreeMap<u32, Badge>,
    events: &BTreeMap<u32, String>,
    private: &HashSet<u32>,
    active: Option<&BTreeSet<u32>>,
    installed: Option<&BTreeSet<u32>>,
    hits: &Cache,
) -> Vec<Value> {
    let mut rows = BTreeMap::new();
    for (&id, b) in items {
        let detail = match b.remaining {
            Some(0) => "complete",
            Some(_) if active.is_some_and(|a| a.contains(&id)) => "active",
            Some(_) => "ready",
            None => b.issue.unwrap_or("missing"),
        };
        rows.insert(id,json!({"id":id,"name":b.title,"detail":detail,"count":b.remaining,"cached":hits.contains_key(&id),"source":b.issue}));
    }
    for (&id, name) in events {
        rows.insert(id, json!({"id":id,"name":name,"detail":"sales"}));
    }
    for &id in installed.into_iter().flatten() {
        rows.entry(id)
            .or_insert_with(|| json!({"id":id,"detail":"unlisted"}));
    }
    for &id in private {
        rows.insert(id, json!({"id":id,"detail":"hidden"}));
    }
    for (&id, row) in &mut rows {
        if !private.contains(&id) {
            row["installed"] = json!(installed.map(|set| set.contains(&id)))
        }
    }
    rows.into_values().collect()
}

// The authenticated account is the only permitted target. Do not follow redirects.
pub fn owned(web: &Web, private: &HashSet<u32>) -> Result<Vec<Value>> {
    let error = "Steam library unavailable";
    let token = web
        .cookie
        .to_str()
        .ok()
        .and_then(|s| s.split_once("%7C%7C"))
        .ok_or(error)?
        .1;
    let client = reqwest::blocking::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|_| error)?;
    let mut url =
        reqwest::Url::parse("https://api.steampowered.com/IPlayerService/GetOwnedGames/v1/")
            .unwrap();
    url.query_pairs_mut()
        .append_pair("access_token", token)
        .append_pair("steamid", &web.id.to_string())
        .append_pair("include_appinfo", "1")
        .append_pair("include_played_free_games", "1")
        .append_pair("skip_unvetted_apps", "0");
    let response = crate::guard::scan_request(|| client.get(url.clone()))?;
    if !response.status().is_success() {
        return Err(error);
    }
    let mut bytes = Vec::new();
    response
        .take(16_000_001)
        .read_to_end(&mut bytes)
        .map_err(|_| error)?;
    if bytes.len() > 16_000_000 {
        return Err(error);
    }
    parse_owned(&bytes, private)
}
fn parse_owned(bytes: &[u8], private: &HashSet<u32>) -> Result<Vec<Value>> {
    let error = "Incomplete Steam library";
    let data: Value = serde_json::from_slice(bytes).map_err(|_| error)?;
    let list = data["response"]["games"].as_array().ok_or(error)?;
    if data["response"]["game_count"].as_u64() != Some(list.len() as u64) {
        return Err(error);
    }
    let mut games = Vec::new();
    for row in list {
        let id = row["appid"]
            .as_u64()
            .and_then(|v| u32::try_from(v).ok())
            .filter(|v| *v > 0)
            .ok_or(error)?;
        if private.contains(&id) {
            games.push(json!({"id":id,"detail":"hidden"}));
            continue;
        }
        let name: String = row["name"]
            .as_str()
            .unwrap_or("")
            .chars()
            .take(200)
            .collect();
        games.push(json!({"id":id,"name":name,"detail":"unlisted","minutes":row["playtime_forever"].as_u64()}));
    }
    Ok(games)
}
#[test]
fn owned_is_complete_or_unavailable_and_redacts_private_titles() {
    let data=br#"{"response":{"game_count":2,"games":[{"appid":3,"name":"secret"},{"appid":5,"name":"visible"}]}}"#;
    let games = parse_owned(data, &HashSet::from([3])).unwrap();
    assert_eq!(games[0], json!({"id":3,"detail":"hidden"}));
    assert_eq!(games[1]["detail"], "unlisted");
    assert!(
        parse_owned(
            br#"{"response":{"game_count":1,"games":[]}}"#,
            &HashSet::new()
        )
        .is_err()
    );
}
#[test]
fn catalog_distinguishes_zero_unknown_private_and_running() {
    let items = [(1, Some(0)), (2, None), (3, Some(4)), (4, Some(1))]
        .into_iter()
        .map(|(id, remaining)| {
            (
                id,
                Badge {
                    title: "name".into(),
                    remaining,
                    issue: None,
                },
            )
        })
        .collect();
    let list = rows(
        &items,
        &BTreeMap::new(),
        &HashSet::from([3]),
        Some(&BTreeSet::from([4])),
        Some(&BTreeSet::from([5])),
        &Cache::new(),
    );
    assert_eq!(
        list.iter()
            .map(|r| r["detail"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["complete", "missing", "hidden", "active", "unlisted"]
    );
    assert!(list[2].get("name").is_none());
}
