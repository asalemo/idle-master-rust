//! Optional desktop hints. Authority for all launches remains with Steam.
use crate::{Result, badges::Badge};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashSet},
    io::{BufRead, Read},
    sync::OnceLock,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

static OPTIONS: OnceLock<Value> = OnceLock::new();
const LIMIT: u64 = 2_000_000;
pub fn configure() -> Result<()> {
    let mut line = String::new();
    std::io::stdin()
        .lock()
        .take(LIMIT + 1)
        .read_line(&mut line)
        .map_err(|_| "Invalid policy")?;
    if line.len() as u64 > LIMIT || !line.ends_with('\n') {
        return Err("Invalid policy");
    }
    let value: Value = serde_json::from_str(&line).map_err(|_| "Invalid policy")?;
    if !value.is_object() {
        return Err("Invalid policy");
    }
    OPTIONS.set(value).map_err(|_| "Invalid policy")
}
pub fn options() -> &'static Value {
    OPTIONS.get().unwrap_or(&Value::Null)
}
pub fn scope(id: u64) -> String {
    format!(
        "{:x}",
        Sha256::digest(format!("idle-master:library:v1:{id}"))
    )
}
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
pub type Cache = BTreeMap<u32, (u32, u64)>;

pub fn reuse(
    items: &mut BTreeMap<u32, Badge>,
    private: &HashSet<u32>,
    opts: &Value,
    account: &str,
    at: u64,
) -> Cache {
    let mut hits = Cache::new();
    if opts["cache"] != true || opts["scope"] != account {
        return hits;
    }
    for (&id, badge) in items {
        if private.contains(&id) || badge.remaining.is_some() {
            continue;
        }
        let pair = &opts["counters"][id.to_string()];
        if let (Some(n), Some(ts)) = (pair[0].as_u64(), pair[1].as_u64())
            && n <= 10000
            && at.checked_sub(ts).is_some_and(|age| age < 600)
        {
            badge.remaining = Some(n as u32);
            hits.insert(id, (n as u32, ts));
        }
    }
    hits
}
pub fn boosters(items: &BTreeMap<u32, Badge>, private: &HashSet<u32>, hits: &Cache) -> Vec<Value> {
    items
        .iter()
        .filter(|(id, b)| b.remaining == Some(0) && !private.contains(id) && !hits.contains_key(id))
        .map(|(&id, b)| json!({"id":id,"name":b.title}))
        .collect()
}
pub fn profile() -> &'static str {
    options()["profile"].as_str().unwrap_or("manual")
}
pub fn timeout(mode: &str, fixed: Duration, seconds: u64, drops: u64) -> Duration {
    let (base, min, max) = match mode {
        "quiet" => return Duration::from_secs(7200),
        "balanced" => (60, 30, 120),
        "large" => (30, 15, 45),
        _ => return fixed,
    };
    let minutes = if drops >= 2 && seconds > 0 {
        seconds
            .saturating_mul(2)
            .div_ceil(drops)
            .div_ceil(60)
            .clamp(min, max)
    } else {
        base
    };
    Duration::from_secs(60 * minutes)
}

pub type Playtime = (u32, u32);
#[derive(Default)]
pub struct Watch {
    last: Option<Playtime>,
    since: Duration,
    checks: u32,
}
impl Watch {
    pub fn observe(
        &mut self,
        reading: Option<Playtime>,
        at: Duration,
        progress: bool,
    ) -> &'static str {
        let previous = self.last;
        self.last = reading;
        if progress || previous != reading || reading.is_none() {
            self.since = at;
            self.checks = 0;
        }
        let Some((minutes, precision)) = reading else {
            return "clockUnknown";
        };
        if previous.is_some_and(|p| minutes > p.0) {
            return "clockMoved";
        }
        if !progress && previous == reading {
            self.checks += 1;
        }
        if self.checks >= 2
            && at.saturating_sub(self.since).as_secs() >= 60 * u64::from((precision + 5).max(15))
        {
            "clockStale"
        } else {
            "clockPending"
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn adapt_only_after_enough_observations() {
        let fixed = Duration::from_secs(180);
        for (profile, seconds, drops, minutes) in [
            ("manual", 120, 2, 3),
            ("balanced", 7200, 1, 60),
            ("quiet", 1, 3, 120),
            ("balanced", 3000, 2, 50),
            ("balanced", 60, 2, 30),
            ("balanced", 99999, 2, 120),
            ("large", 0, 0, 30),
            ("large", 600, 2, 15),
            ("large", 7200, 2, 45),
        ] {
            assert_eq!(
                timeout(profile, fixed, seconds, drops).as_secs(),
                minutes * 60
            );
        }
    }
    #[test]
    fn rounded_clocks_and_missing_samples_are_not_stalls() {
        let mut w = Watch::default();
        for (t, n, progress, status) in [
            (0, Some((60, 60)), false, "clockPending"),
            (900, Some((60, 60)), false, "clockPending"),
            (3600, Some((60, 60)), false, "clockPending"),
            (3900, Some((60, 60)), false, "clockStale"),
            (4200, Some((60, 60)), true, "clockPending"),
            (4500, Some((120, 60)), false, "clockMoved"),
            (4800, None, false, "clockUnknown"),
            (5400, Some((120, 6)), false, "clockPending"),
            (5700, Some((120, 6)), false, "clockPending"),
            (6300, Some((120, 6)), false, "clockStale"),
        ] {
            assert_eq!(w.observe(n, Duration::from_secs(t), progress), status);
        }
    }
    #[test]
    fn cache_is_scoped_short_lived_and_never_qualifies_for_boosters() {
        let mut items: BTreeMap<_, _> = (1..=7)
            .map(|id| {
                (
                    id,
                    Badge {
                        title: id.to_string(),
                        issue: None,
                        remaining: (id == 6 || id == 7).then_some(0),
                    },
                )
            })
            .collect();
        let private = HashSet::from([5, 7]);
        let opts = json!({"cache":true,"scope":"a","counters":{"1":[4,401],"2":[0,999],"3":[3,400],"4":[9,1001],"5":[2,999],"6":[4,999]}});
        assert!(reuse(&mut items, &private, &opts, "b", 1000).is_empty());
        let hits = reuse(&mut items, &private, &opts, "a", 1000);
        assert_eq!(hits, BTreeMap::from([(1, (4, 401)), (2, (0, 999))]));
        assert_eq!(
            boosters(&items, &private, &hits),
            vec![json!({"id":6,"name":"6"})]
        );
    }
}

pub fn early_rotation(mode: &str, clock: &str, misses: u32, elapsed: Duration) -> bool {
    matches!(mode, "balanced" | "large")
        && clock == "clockStale"
        && misses >= 3
        && elapsed.as_secs() >= 900
}

#[test]
fn early_rotation_requires_both_signals_and_respects_manual_timeouts() {
    let elapsed = Duration::from_secs(900);
    assert!(early_rotation("balanced", "clockStale", 3, elapsed));
    assert!(!early_rotation("manual", "clockStale", 3, elapsed));
    assert!(!early_rotation("large", "clockUnknown", 4, elapsed));
    assert!(!early_rotation("balanced", "clockStale", 2, elapsed));
}
