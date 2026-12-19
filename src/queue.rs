use crate::insights;
use crate::{
    Result,
    auth::Source,
    badges::{self, Web},
};
use reqwest::{blocking::Client, redirect::Policy};
use std::{
    collections::{BTreeMap, HashSet},
    io::Read,
    time::Duration,
};

const PRIVACY: &str = "Steam privacy unavailable. Queue stopped without assuming games are public.";

fn private_ids(body: &[u8]) -> Result<HashSet<u32>> {
    let json: serde_json::Value = serde_json::from_slice(body).map_err(|_| PRIVACY)?;
    let list = json
        .pointer("/response/private_apps")
        .and_then(|v| v.as_object())
        .ok_or(PRIVACY)?;
    if list.is_empty() {
        return Ok(HashSet::new());
    }
    list.get("appids")
        .and_then(|v| v.as_array())
        .ok_or(PRIVACY)?
        .iter()
        .map(|v| {
            v.as_u64()
                .and_then(|n| u32::try_from(n).ok())
                .filter(|n| *n > 0)
                .ok_or(PRIVACY)
        })
        .collect()
}

fn privacy(web: &Web) -> Result<HashSet<u32>> {
    read_privacy(web, true)
}
fn read_privacy(web: &Web, scanning: bool) -> Result<HashSet<u32>> {
    let token = web
        .cookie
        .to_str()
        .ok()
        .and_then(|s| s.split_once("%7C%7C"))
        .ok_or(PRIVACY)?
        .1;
    let client = Client::builder()
        .redirect(Policy::none())
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|_| PRIVACY)?;
    let mut url = reqwest::Url::parse(
        "https://api.steampowered.com/IAccountPrivateAppsService/GetPrivateAppList/v1/",
    )
    .unwrap();
    url.query_pairs_mut().append_pair("access_token", token);
    let make = || client.get(url.clone());
    let response = if scanning {
        crate::guard::scan_request(make)
    } else {
        crate::guard::request(make)
    }?;
    match response.status().as_u16() {
        200 => (),
        401 | 403 => return Err("Steam denied privacy access. Renew the Steam Community session."),
        429 => return Err("Steam privacy rate limit reached. Try later."),
        _ => return Err(PRIVACY),
    }
    let mut bytes = Vec::new();
    response
        .take(2_000_001)
        .read_to_end(&mut bytes)
        .map_err(|_| PRIVACY)?;
    if bytes.len() > 2_000_000 {
        return Err(PRIVACY);
    }
    private_ids(&bytes)
}

#[derive(Default)]
struct Plan {
    games: Vec<(u32, u32)>,
    hidden: usize,
    unknown: usize,
}
fn plan(items: impl Iterator<Item = (u32, Option<u32>)>, private: &HashSet<u32>) -> Plan {
    let mut plan = Plan::default();
    for (app, count) in items {
        match count {
            None => plan.unknown += 1,
            Some(0) => (),
            Some(_) if private.contains(&app) => plan.hidden += 1,
            Some(n) => plan.games.push((app, n)),
        }
    }
    plan.games.sort_unstable_by_key(|&(app, n)| (n, app));
    plan
}

use crate::recovery::{Mode, Store, eligible};
use serde_json::json;

fn preview_order(mode: Mode, store: Store, live: bool) -> Result<Vec<u32>> {
    if !live && mode == Mode::Save {
        store.pending()
    } else {
        Ok(Vec::new())
    }
}

fn recovery_plan(
    mode: Mode,
    store: Store,
    queue: &Plan,
    live: bool,
    preview: Result<Vec<u32>>,
) -> Result<Option<Store>> {
    if mode == Mode::Off {
        return Ok(None);
    }
    if !live {
        match preview.map(|saved| eligible(&saved, &queue.games)) {
            Ok(ids) if !ids.is_empty() => event(json!({"type":"recovery","ids":ids})),
            Err(_) => event(json!({"type":"recovery_unavailable"})),
            _ => (),
        }
        return Ok(None);
    }
    if mode == Mode::Resume {
        // Read the vault again at launch. A preview never authorizes a later run.
        let ids = eligible(&store.pending()?, &queue.games);
        if ids.is_empty() || !ids.iter().copied().eq(queue.games.iter().map(|p| p.0)) {
            return Err("Queue recovery changed. Refresh badges.");
        }
    }
    Ok(Some(store))
}
use std::sync::atomic::AtomicBool;
static UI: AtomicBool = AtomicBool::new(false);
static INVENTORY: AtomicBool = AtomicBool::new(false);
pub fn enable_inventory() {
    INVENTORY.store(true, Ordering::Relaxed);
}
static SKIP: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static ORDER: std::sync::OnceLock<(Vec<u32>, bool)> = std::sync::OnceLock::new();
static FINISH: AtomicBool = AtomicBool::new(false);
static CONTINUE: AtomicBool = AtomicBool::new(false);
fn pause_enabled() -> bool {
    ORDER.get().is_some_and(|(_, pause)| *pause) && !CONTINUE.load(Ordering::Relaxed)
}
pub fn configure() -> Result<()> {
    use std::io::BufRead;
    let mut line = String::new();
    let err = "Invalid selection";
    std::io::stdin()
        .lock()
        .take(500001)
        .read_line(&mut line)
        .map_err(|_| err)?;
    let (ids, pause): (Vec<u32>, bool) = serde_json::from_str(&line).map_err(|_| err)?;
    if ids.is_empty() || ids.len() > 40000 || ids.contains(&0) {
        return Err(err);
    }
    ORDER.set((ids, pause)).map_err(|_| err)
}
fn queue_ranks(order: &[u32]) -> std::collections::HashMap<u32, usize> {
    // Reverse iteration keeps the first position of a duplicate AppID.
    order
        .iter()
        .copied()
        .enumerate()
        .rev()
        .map(|(i, id)| (id, i))
        .collect()
}
fn selected(queue: &mut Plan, order: &[u32]) {
    let ranks = queue_ranks(order);
    queue.games.retain(|p| ranks.contains_key(&p.0));
    queue.games.sort_unstable_by_key(|p| ranks[&p.0]);
}
#[test]
fn selection_cannot_inject_or_duplicate() {
    let mut p = plan(
        [
            (12, Some(3)),
            (11, Some(1)),
            (13, None),
            (10, Some(1)),
            (14, Some(2)),
        ]
        .into_iter(),
        &HashSet::from([10]),
    );
    selected(&mut p, &[12, 11, 12, 10, 13, 99]);
    assert_eq!(p.games, [(12, 3), (11, 1)]);
}
pub fn connect() {
    UI.store(true, Ordering::Relaxed);
    std::thread::spawn(|| {
        for line in std::io::stdin().lines().map_while(|r| r.ok()) {
            if line == "finish_scan" {
                FINISH.store(true, Ordering::Relaxed);
            } else if line == "continue" {
                CONTINUE.store(true, Ordering::Relaxed);
            } else if let Some(id) = line.strip_prefix("skip ").and_then(|v| v.parse().ok()) {
                SKIP.store(id, Ordering::Relaxed)
            } else {
                break;
            }
        }
        STOP.store(true, Ordering::Relaxed);
    });
}
pub(crate) fn event(data: serde_json::Value) {
    if UI.load(Ordering::Relaxed) {
        println!("{data}")
    }
}
pub fn scan_progress(index: u32, pages: u32) {
    event(json!({"type":"scan","index":index,"pages":pages}));
}

// Bound automatic requests if Steam changes its markup across a whole library.
const AUTO_CHECK_LIMIT: usize = 24;
#[derive(Default)]
struct Checks {
    missing: usize,
    format: usize,
    checked: usize,
    resolved: usize,
    deferred: usize,
}

#[derive(Clone, Copy, PartialEq)]
enum CheckMode {
    Limited,
    Progressive,
    Diagnose,
}

fn verify_counts(
    items: &mut BTreeMap<u32, badges::Badge>,
    private: &HashSet<u32>,
    selection: Option<&HashSet<u32>>,
    mode: CheckMode,
    priority: &[u32],
    mut inspect: impl FnMut(u32) -> Result<(Option<u32>, &'static str)>,
) -> Result<Checks> {
    let mut result = Checks::default();
    let mut candidates = Vec::new();
    for (&id, badge) in items.iter_mut() {
        if badge.remaining.is_some() || selection.is_some_and(|ids| !ids.contains(&id)) {
            continue;
        }
        let reason = badge.issue.unwrap_or("missing");
        if reason == "format" {
            result.format += 1;
        } else {
            result.missing += 1;
        }
        if private.contains(&id) {
            continue;
        }
        candidates.push((id, reason, badge));
    }
    if mode != CheckMode::Diagnose && selection.is_none() {
        // Prioritize saved games, even if the user ends a scan early.
        // Stable ordering keeps other unknown badges in their original order.
        if !priority.is_empty() && !candidates.is_empty() {
            let ranks = queue_ranks(priority);
            candidates.sort_by_key(|(id, _, _)| ranks.get(id).copied().unwrap_or(usize::MAX));
        }
        if mode == CheckMode::Limited {
            result.deferred = candidates.len().saturating_sub(AUTO_CHECK_LIMIT);
            candidates.truncate(AUTO_CHECK_LIMIT);
        }
    }
    let total = candidates.len();
    for (id, reason, badge) in candidates {
        if selection.is_none() && FINISH.load(Ordering::Relaxed) {
            result.deferred += total - result.checked;
            break;
        }
        event(json!({"type":"verifying","index":result.checked,"total":total}));
        let (count, detail) = inspect(id)?;
        badge.remaining = count;
        badge.issue = Some(detail);
        result.checked += 1;
        result.resolved += usize::from(count.is_some());
        if mode == CheckMode::Diagnose {
            println!("AppID {id}: list {reason}, individual {detail} {count:?}");
        }
        if mode == CheckMode::Diagnose || count.is_none() {
            event(
                json!({"type":"diagnosis","id":id,"name":badge.title,"reason":reason,"detail":detail,"count":count}),
            );
        }
    }
    if total > 0 && result.checked == total {
        event(json!({"type":"verifying","index":total,"total":total}));
    }
    Ok(result)
}

fn inspect_paced(web: &Web, id: u32) -> Result<(Option<u32>, &'static str)> {
    for _ in 0..17 {
        if STOP.load(Ordering::Relaxed) {
            return Err("Stopped");
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    if STOP.load(Ordering::Relaxed) {
        return Err("Stopped");
    }
    web.inspect(id)
}

pub fn verify_summary(web: &Web, items: &mut BTreeMap<u32, badges::Badge>) -> Result<()> {
    if items.values().any(|b| b.remaining.is_none()) {
        verify_counts(items, &privacy(web)?, None, CheckMode::Limited, &[], |id| {
            inspect_paced(web, id)
        })?;
    }
    Ok(())
}

// Only an individually confirmed positive count belongs in the preview.
fn reconcile(queue: &mut Plan, id: u32, current: Option<u32>) {
    let Some(pos) = queue.games.iter().position(|g| g.0 == id) else {
        return;
    };
    match current {
        Some(0) => {
            queue.games.remove(pos);
        }
        Some(n) => {
            queue.games[pos].1 = n;
            queue
                .games
                .sort_unstable_by_key(|&(app, count)| (count, app));
        }
        None => {
            queue.unknown += 1;
            queue.games.remove(pos);
        }
    }
}

#[test]
fn first_badge_mismatch_does_not_invalidate_the_library() {
    let mut p = plan(
        [(7, Some(3)), (11, Some(4)), (12, Some(5))].into_iter(),
        &HashSet::new(),
    );
    reconcile(&mut p, 7, Some(6));
    assert_eq!(p.games, [(11, 4), (12, 5), (7, 6)]);
    reconcile(&mut p, 11, None);
    reconcile(&mut p, 12, Some(0));
    assert_eq!(p.games, [(7, 6)]);
    assert_eq!(p.unknown, 1);
}

pub fn retrying(seconds: u64) {
    event(json!({"type":"retry","seconds":seconds}));
}
fn error_code(error: &str) -> &'static str {
    if error == "Steam sessionid is not a sign-in" {
        "sessionIdOnly"
    } else if error == "Invalid Steam Community session format" {
        "badManual"
    } else if error == "Saved Rust session unavailable."
        || error.starts_with("Idle Master desktop session unavailable")
    {
        "noSession"
    } else if error.contains("recovery") {
        "recoveryFailed"
    } else if error.contains("engine") {
        "lock"
    } else if error.contains("rate limit") {
        "slow"
    } else if error.contains("denied privacy access")
        || error.contains("did not confirm the signed-in account")
    {
        "expired"
    } else if error.contains("privacy") {
        "privacy"
    } else if error.contains("keyring") || error.contains("storage") {
        "vault"
    } else if error.contains("worker") || error.contains("previous game") {
        "worker"
    } else if error.contains("session") {
        "expired"
    } else {
        "failed"
    }
}

#[test]
fn session_error_does_not_hide_the_cause() {
    assert_eq!(
        error_code("Steam sessionid is not a sign-in"),
        "sessionIdOnly"
    );
    assert_eq!(
        error_code("Invalid Steam Community session format"),
        "badManual"
    );
    assert_eq!(
        error_code("Idle Master desktop session unavailable. Use --prompt."),
        "noSession"
    );
    assert_eq!(error_code("Saved Rust session unavailable."), "noSession");
    assert_eq!(error_code("Windows session storage failed."), "vault");
    assert_eq!(
        error_code("Steam Community did not confirm the signed-in account"),
        "expired"
    );
    assert_eq!(
        error_code("Steam denied privacy access. Renew the Steam Community session."),
        "expired"
    );
    assert_eq!(
        error_code("Steam privacy rate limit reached. Try later."),
        "slow"
    );
    assert_eq!(error_code(PRIVACY), "privacy");
    assert_eq!(error_code("Transient network failure"), "failed");
}

pub fn report_error(error: &str) {
    let code = error_code(error);
    let message = if error.contains("engine") {
        "Moteur déjà actif ou verrou indisponible."
    } else if code == "noSession" {
        "Aucune session mémorisée. Choisissez QR code Steam ou Saisie manuelle."
    } else if code == "expired" {
        "Session refusée par Steam. Reconnectez-vous par QR code ou saisie manuelle."
    } else if code == "slow" {
        "Steam limite les requêtes. Réessayez plus tard."
    } else if error.contains("keyring") || error.contains("storage") {
        "Coffre système indisponible. Déverrouillez-le ou utilisez une session temporaire."
    } else if error.contains("privacy") {
        "Confidentialité indisponible. Vérifiez la connexion à Steam avant de relancer."
    } else if error.contains("previous game") {
        "Steam suit encore le jeu précédent. La file a été arrêtée."
    } else if error.contains("worker") {
        "Processus Steam interrompu. Vérifiez le compte actif dans Steam."
    } else if error == "Stopped" {
        return;
    } else {
        "Vérifiez votre connexion et la session Steam sélectionnée."
    };
    event(json!({"type":"error","message":message,"code":code}));
}
pub fn start(source: Source, live: bool, minutes: u64, diagnose: bool) -> Result<()> {
    start_with(
        crate::auth::obtain(source)?,
        false,
        live,
        minutes,
        diagnose,
        Mode::Off,
    )
}
fn cards_for_ui(
    queue: &Plan,
    items: &BTreeMap<u32, badges::Badge>,
    installed: Option<&std::collections::BTreeSet<u32>>,
) -> Vec<serde_json::Value> {
    queue.games.iter()
        .map(|(id, count)| json!({"id":id,"installed":installed.map(|set|set.contains(id)),"name":items[id].title,"count":count}))
        .collect()
}

pub fn start_with(
    value: zeroize::Zeroizing<String>,
    remember: bool,
    live: bool,
    minutes: u64,
    diagnose: bool,
    mode: Mode,
) -> Result<()> {
    // Do not replace a saved session until the requested preview succeeds.
    let _lock = (live || remember)
        .then(crate::guard::exclusive)
        .transpose()?;
    let pending = remember.then(|| value.clone());
    let policy = insights::options();
    let lookup = diagnose
        && !live
        && !remember
        && (policy["lookup"].is_number() || policy["owned"] == true || policy["boosters"] == true);
    let (web, mut items, _) = badges::scan_with(lookup, value)?;
    let scope = insights::scope(web.id);
    if lookup {
        if policy["scope"] != scope {
            return Err("Steam session changed. Refresh badges.");
        }
        let private = privacy(&web)?;
        if policy["boosters"] == true {
            let ids = web.eligibility().map(|mut ids| {
                ids.retain(|id| !private.contains(id));
                ids
            });
            event(json!({"type":"eligibility","ids":ids,"scope":scope}));
        } else if policy["owned"] == true {
            let games = crate::library::owned(&web, &private);
            event(
                json!({"type":"owned","games":games.ok(),"scope":scope,"installed":crate::activity::installed().map(|mut ids|{ids.retain(|id|!private.contains(id));ids})}),
            );
        } else {
            let id = policy["lookup"]
                .as_u64()
                .and_then(|v| u32::try_from(v).ok())
                .filter(|v| *v > 0)
                .ok_or("Invalid AppID")?;
            let (count, detail) = if private.contains(&id) {
                (None, "hidden")
            } else if badges::sale_badge(id) {
                (None, "sales")
            } else {
                inspect_paced(&web, id)?
            };
            event(json!({"type":"lookup","scope":scope,"id":id,"count":count,"detail":detail}));
        }
        return Ok(());
    }
    let events = items
        .iter()
        .filter(|(id, _)| badges::sale_badge(**id))
        .map(|(&id, b)| (id, b.title.clone()))
        .collect::<BTreeMap<_, _>>();
    let sales = badges::separate_sales(&mut items);
    let private = privacy(&web)?;
    if live
        && policy["scope"]
            .as_str()
            .is_some_and(|s| !s.is_empty() && s != scope)
    {
        return Err("Steam session changed. Refresh badges.");
    }
    let store = Store::Saved(web.id);
    let preview = preview_order(mode, store, live);
    let hits = if !live && !diagnose {
        insights::reuse(&mut items, &private, policy, &scope, insights::now())
    } else {
        insights::Cache::new()
    };
    let mut counters = hits.clone();
    let installed = UI
        .load(Ordering::Relaxed)
        .then(crate::activity::installed)
        .flatten();
    if !live && UI.load(Ordering::Relaxed) {
        let active = crate::activity::active(&crate::activity::Monitor::default());
        let rows = crate::library::rows(
            &items,
            &events,
            &private,
            active.as_ref(),
            installed.as_ref(),
            &hits,
        );
        event(json!({"type":"library","scope":scope,"rows":rows,"hits":hits}));
    }
    // Let the user browse the known games while the worker checks missing counts.
    // Only the final plan may be selected, restored, or started.
    if UI.load(Ordering::Relaxed)
        && !live
        && !diagnose
        && !STOP.load(Ordering::Relaxed)
        && items
            .iter()
            .any(|(id, b)| b.remaining.is_none() && !private.contains(id))
    {
        let mut partial = plan(items.iter().map(|(&id, b)| (id, b.remaining)), &private);
        let active = crate::activity::active(&crate::activity::Monitor::default());
        partial
            .games
            .retain(|(id, _)| !active.as_ref().is_some_and(|ids| ids.contains(id)));
        event(
            json!({"type":"catalog","games":cards_for_ui(&partial, &items, installed.as_ref()),
            "unknown":partial.unknown, "private":partial.hidden, "running":active.as_ref().map(|a| a.len())}),
        );
    }
    // At Start, recheck only the user's selection, including games recovered by Diagnostics.
    let selection = ORDER
        .get()
        .map(|(ids, _)| ids.iter().copied().collect::<HashSet<_>>());
    let Checks {
        missing,
        format,
        checked,
        resolved,
        deferred,
    } = verify_counts(
        &mut items,
        &private,
        selection.as_ref(),
        if diagnose {
            CheckMode::Diagnose
        } else if !live && UI.load(Ordering::Relaxed) {
            CheckMode::Progressive
        } else {
            CheckMode::Limited
        },
        preview.as_deref().unwrap_or_default(),
        |id| {
            let result = inspect_paced(&web, id)?;
            if policy["cache"] == true
                && !live
                && let Some(n) = result.0
            {
                counters.insert(id, (n, insights::now()));
            }
            if !live {
                event(
                    json!({"type":"inspected","scope":scope,"id":id,"count":result.0,"detail":result.1,"stamp":counters.get(&id)}),
                );
            }
            Ok(result)
        },
    )?;
    if STOP.load(Ordering::Relaxed) {
        return Err("Stopped");
    }
    println!(
        "Counters: {missing} missing or empty, {format} unexpected text. Individual checks {checked}, resolved {resolved}, deferred {deferred}."
    );
    let active = crate::activity::active(&crate::activity::Monitor::default());
    let mut queue = plan(items.iter().map(|(&id, b)| (id, b.remaining)), &private);
    if let Some(ids) = &selection {
        queue.unknown = ids
            .iter()
            .filter(|id| items.get(id).is_some_and(|b| b.remaining.is_none()))
            .count();
    }
    let initial = queue.games.len();
    queue
        .games
        .retain(|(id, _)| !active.as_ref().is_some_and(|a| a.contains(id)));
    let excluded = initial - queue.games.len();
    if !live
        && !diagnose
        && let Some(&(id, n)) = queue.games.first()
        && items[&id].issue.is_none()
    {
        let current = web.count(id)?;
        println!(
            "Preview only. First AppID {id}: list {n}, individual badge {current:?}. No game started."
        );
        if current != Some(n) {
            reconcile(&mut queue, id, current);
            if let Some(b) = items.get_mut(&id) {
                b.remaining = current;
            }
            event(json!({"type":"verified","id":id,"expected":n,"count":current}));
        }
    }
    let running = active.as_ref().map(|a| a.len());
    println!("Other active games: {running:?}. Already running candidates skipped: {excluded}.");
    if STOP.load(Ordering::Relaxed) {
        return Err("Stopped");
    }
    if let Some(value) = pending {
        crate::auth::save(&value)?;
    }
    if UI.load(Ordering::Relaxed) {
        if let Some((ids, _)) = ORDER.get() {
            selected(&mut queue, ids);
        }
        if !live {
            let rows = crate::library::rows(
                &items,
                &events,
                &private,
                active.as_ref(),
                installed.as_ref(),
                &hits,
            );
            event(json!({"type":"library","scope":scope,"rows":rows,"hits":counters}));
        }
        let games = cards_for_ui(&queue, &items, installed.as_ref());
        event(
            json!({"type":"plan","games":games,"scope":scope,"cached":hits.len(),"counters":counters,
            "publicIds":items.iter().filter(|(id,b)|!private.contains(id) && b.remaining!=Some(0)).map(|(&id,_)|id).collect::<Vec<_>>(),
            "boosters":insights::boosters(&items,&private,&hits),"private":queue.hidden,"unknown":queue.unknown,"running":running,"excluded":excluded,"missing":missing,"format":format,"checked":checked,"resolved":resolved,"deferred":deferred,"sales":sales}),
        );
    }
    let checkpoint = recovery_plan(mode, store, &queue, live, preview)?;
    let total: u64 = queue.games.iter().map(|(_, n)| u64::from(*n)).sum();
    println!(
        "Queue: {} games, {total} drops. Private with drops skipped: {}. Unknown counters skipped: {}. Timeout: {minutes} min.",
        queue.games.len(),
        queue.hidden,
        queue.unknown
    );
    if !live {
        return Ok(());
    }
    run(&web, queue, Duration::from_secs(minutes * 60), checkpoint)
}

use crate::worker::{STOP, Worker};
use std::{sync::atomic::Ordering, time::Instant};

trait Engine {
    type Handle;
    fn check_inventory(&self) -> bool {
        false
    }
    fn inventory(&self) -> Option<crate::inventory::Snapshot> {
        None
    }
    fn prepare(&self) {}
    fn tracked(&self, _id: u32) -> Option<bool> {
        None
    }
    fn watch_activity(&self) -> bool {
        false
    }
    fn resume(&self) -> Result<bool> {
        Ok(true)
    }
    fn conflict(&self, _id: u32) -> bool {
        false
    }
    fn public(&self, id: u32) -> Result<bool>;
    fn count(&self, id: u32) -> Result<Option<u32>>;
    fn sample(&self, id: u32) -> Result<(Option<u32>, Option<insights::Playtime>)> {
        Ok((self.count(id)?, None))
    }
    fn launch(&self, id: u32) -> Result<Option<Self::Handle>>;
    fn wait(&self, handle: &mut Self::Handle, delay: Duration) -> Result<bool>;
    fn now(&self) -> Duration;
    fn transition(&self) -> bool {
        true
    }
    fn occupied(&self, _id: u32) -> bool {
        false
    }
    fn cancelled(&self) -> bool {
        false
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Activity {
    id: u32,
    tracked: Option<bool>,
    others: Option<usize>,
}

impl Activity {
    fn new(id: u32, mut apps: Option<std::collections::BTreeSet<u32>>) -> Self {
        let tracked = apps.as_mut().map(|ids| ids.remove(&id));
        Self {
            id,
            tracked,
            others: apps.map(|ids| ids.len()),
        }
    }

    fn blocks(self, pause: bool) -> bool {
        pause && self.others.is_some_and(|n| n > 0)
    }
}

#[test]
fn background_activity_does_not_count_our_game_or_invent_a_confirmation() {
    let active = Activity::new(1, Some([1, 2].into()));
    assert_eq!(active.tracked, Some(true));
    assert_eq!(active.others, Some(1));
    assert!(!active.blocks(false));
    assert!(active.blocks(true));
    assert!(!Activity::new(1, Some([1].into())).blocks(true));
    assert_eq!(Activity::new(1, Some([2].into())).tracked, Some(false));
    assert_eq!(Activity::new(1, None).tracked, None);
    assert_eq!(Activity::new(1, None).others, None);
}

struct Steam<'a>(
    &'a Web,
    Instant,
    crate::activity::Monitor,
    std::cell::Cell<Option<Activity>>,
);
impl Engine for Steam<'_> {
    type Handle = Worker;
    fn check_inventory(&self) -> bool {
        INVENTORY.load(Ordering::Relaxed)
    }
    fn inventory(&self) -> Option<crate::inventory::Snapshot> {
        crate::inventory::read(self.0)
    }
    fn tracked(&self, id: u32) -> Option<bool> {
        crate::activity::active(&self.2).map(|ids| ids.contains(&id))
    }
    fn watch_activity(&self) -> bool {
        true
    }
    fn conflict(&self, id: u32) -> bool {
        let active = Activity::new(id, crate::activity::active(&self.2));
        if self.3.replace(Some(active)) != Some(active) {
            event(
                json!({"type":"activity","id":id,"tracked":active.tracked,"running":active.others}),
            );
            if !UI.load(Ordering::Relaxed) {
                println!(
                    "Local Steam tracking: {:?}. Other games: {:?}",
                    active.tracked, active.others
                );
            }
        }
        active.blocks(pause_enabled())
    }
    fn resume(&self) -> Result<bool> {
        if self.conflict(0) {
            event(json!({"type":"paused"}));
            while self.conflict(0) {
                for _ in 0..20 {
                    if !pause_enabled() {
                        break;
                    }
                    if self.cancelled() {
                        return Ok(false);
                    }
                    std::thread::sleep(Duration::from_millis(250))
                }
            }
            event(json!({"type":"resumed"}));
        }
        Ok(!self.cancelled())
    }
    fn public(&self, id: u32) -> Result<bool> {
        Ok(!read_privacy(self.0, false)?.contains(&id))
    }
    fn count(&self, id: u32) -> Result<Option<u32>> {
        self.0.count(id)
    }
    fn sample(&self, id: u32) -> Result<(Option<u32>, Option<insights::Playtime>)> {
        self.0.sample(id)
    }
    fn transition(&self) -> bool {
        for _ in 0..12 {
            if self.cancelled() {
                return false;
            }
            std::thread::sleep(Duration::from_millis(250));
        }
        true
    }
    fn occupied(&self, id: u32) -> bool {
        crate::activity::active(&self.2).is_some_and(|ids| ids.contains(&id))
    }
    fn launch(&self, id: u32) -> Result<Option<Worker>> {
        Worker::open(id, self.0.id)
    }
    fn now(&self) -> Duration {
        self.1.elapsed()
    }
    fn cancelled(&self) -> bool {
        STOP.load(Ordering::Relaxed)
    }
    fn wait(&self, handle: &mut Worker, delay: Duration) -> Result<bool> {
        let start = Instant::now();
        while start.elapsed() < delay {
            if SKIP.load(Ordering::Relaxed) != 0 {
                break;
            }
            if !handle.active()? {
                return Ok(false);
            }
            std::thread::sleep(Duration::from_millis(250));
        }
        handle.active()
    }
}

fn run(web: &Web, queue: Plan, timeout: Duration, checkpoint: Option<Store>) -> Result<()> {
    if !UI.load(Ordering::Relaxed) {
        ctrlc::set_handler(|| STOP.store(true, Ordering::Relaxed))
            .map_err(|_| "Cannot install interrupt handler")?;
    }
    drive_with(
        &Steam(
            web,
            Instant::now(),
            crate::activity::Monitor::default(),
            Default::default(),
        ),
        queue,
        timeout,
        checkpoint,
    )
}

fn rate(count: u64, elapsed: Duration) -> f64 {
    if elapsed.is_zero() {
        0.0
    } else {
        count as f64 * 3600.0 / elapsed.as_secs_f64()
    }
}
// One pass only. Stalled games cannot cycle back into the queue until a new scan.
#[cfg(test)]
fn drive(engine: &impl Engine, queue: Plan, timeout: Duration) -> Result<()> {
    drive_with(engine, queue, timeout, None)
}
fn drive_with(
    engine: &impl Engine,
    queue: Plan,
    default_timeout: Duration,
    checkpoint: Option<Store>,
) -> Result<()> {
    let mode = insights::profile();
    let mut stalled = 0;
    let mut finished = 0;
    let mut previous = None;
    let mut active = Duration::ZERO;
    let mut drops = 0u64;
    let mut verified = 0u64;
    let mut last_inventory = Duration::ZERO;
    let mut streak = 0u32;
    let mut inventory = None;
    let mut need_baseline = engine.check_inventory();
    let mut pending = std::collections::VecDeque::from(queue.games);
    let mut paused_stats = None;
    loop {
        // Persist only at game boundaries. Keep the current game on unexpected exit.
        if let Some(store) = checkpoint {
            store.save(pending.iter().map(|p| p.0).collect())?;
        }
        let Some((app, expected)) = pending.pop_front() else {
            break;
        };
        SKIP.store(0, Ordering::Relaxed);
        if engine.cancelled() {
            return Ok(());
        }
        if let Some(last) = previous.take() {
            event(json!({"type":"transition"}));
            if !engine.transition() {
                return Ok(());
            }
            if engine.occupied(last) {
                return Err("Steam still tracks the previous game. Queue stopped.");
            }
        }
        if !engine.resume()? {
            return Ok(());
        }
        let resume_stats = paused_stats.take();
        if engine.occupied(app) {
            event(json!({"type":"skip","id":app,"reason":"active"}));
            continue;
        }
        engine.prepare();
        if need_baseline {
            need_baseline = false;
            inventory = engine.inventory();
            last_inventory = engine.now();
            if !UI.load(Ordering::Relaxed) {
                println!("Inventory baseline available: {}", inventory.is_some());
            }
            event(
                json!({"type":"inventory","available":inventory.is_some(),"confirmed":0,"added":0}),
            );
            if engine.cancelled() {
                return Ok(());
            }
            if engine.occupied(app) || engine.conflict(0) {
                pending.push_front((app, expected));
                continue;
            }
        }
        let (initial, playtime) = engine.sample(app)?;
        let mut clock = insights::Watch::default();
        clock.observe(playtime, Duration::ZERO, false);
        let Some(mut cards) = initial else {
            event(json!({"type":"skip","id":app,"reason":"unknown"}));
            println!("AppID {app}: counter unavailable, skipped");
            continue;
        };
        if cards != expected {
            event(json!({"type":"mismatch","id":app,"expected":expected,"count":cards}));
        }
        if !engine.public(app)? {
            event(json!({"type":"skip","id":app,"reason":"private"}));
            println!("Skipped newly private game");
            continue;
        }
        if cards == 0 {
            event(json!({"type":"skip","id":app,"reason":"complete"}));
            continue;
        }
        if engine.cancelled() {
            return Ok(());
        }
        // The user may have started a game during the network checks.
        if engine.occupied(app) {
            event(json!({"type":"skip","id":app,"reason":"active"}));
            continue;
        }
        if engine.watch_activity() && engine.conflict(0) {
            pending.push_front((app, expected));
            paused_stats = resume_stats;
            continue;
        }
        let Some(mut handle) = engine.launch(app)? else {
            event(json!({"type":"skip","id":app,"reason":"license"}));
            println!("AppID {app}: license unavailable, skipped");
            continue;
        };
        println!("AppID {app}: started with {cards} remaining");
        let start = engine.now();
        let (mut low, mut earned, prior, carried) =
            resume_stats.unwrap_or((cards, 0u64, Duration::ZERO, Duration::ZERO));
        // Only carry active time across an automatic pause if the badge still agrees.
        let mut changed = if cards == expected {
            start.saturating_sub(carried)
        } else {
            start
        };
        low = low.min(cards);
        let stats = &insights::options()["pace"][app.to_string()];
        let past_seconds = stats[0].as_u64().unwrap_or_default().min(31_536_000);
        let past_drops = stats[1].as_u64().unwrap_or_default().min(10000);
        let limit = |elapsed: Duration, n: u64| {
            insights::timeout(
                mode,
                default_timeout,
                past_seconds + elapsed.as_secs(),
                past_drops + n,
            )
        };
        let mut timeout = limit(prior, earned);
        event(
            json!({"type":"started","id":app,"count":cards,"timeout":timeout.as_secs(),"playMinutes":playtime.map(|p|p.0),"idle":(start-changed).as_secs()}),
        );
        let mut unconfirmed = 0;
        let mut unmatched = 0u64;
        let mut missing_tracking = 0u32;

        let mut retry_inventory = false;
        loop {
            let elapsed = engine.now().saturating_sub(changed);
            let interval = (timeout / 3).clamp(
                Duration::from_secs(30),
                Duration::from_secs(if mode == "quiet" { 600 } else { 300 }),
            );
            let mut remaining = interval.min(timeout.saturating_sub(elapsed));
            loop {
                let slice = if engine.watch_activity() {
                    remaining.min(Duration::from_secs(15))
                } else {
                    remaining
                };
                if !engine.wait(&mut handle, slice)? {
                    return Ok(());
                }
                remaining = remaining.saturating_sub(slice);
                if remaining.is_zero() || SKIP.load(Ordering::Relaxed) != 0 || engine.conflict(app)
                {
                    break;
                }
            }
            if SKIP.swap(0, Ordering::Relaxed) == app {
                event(
                    json!({"type":"skip","id":app,"reason":"manual","gameSeconds":(prior+engine.now().saturating_sub(start)).as_secs(),"count":cards}),
                );
                break;
            }
            if engine.conflict(app) {
                let now = engine.now();
                paused_stats = Some((
                    low,
                    earned,
                    prior + now.saturating_sub(start),
                    now.saturating_sub(changed),
                ));
                pending.push_front((app, cards));
                event(json!({"type":"skip","id":app,"reason":"paused"}));
                break;
            }
            if !engine.public(app)? {
                event(json!({"type":"skip","id":app,"reason":"private"}));
                println!("Game became private. Rotating.");
                break;
            }
            let (reading, playtime) = engine.sample(app)?;
            if !engine.wait(&mut handle, Duration::ZERO)? {
                return Ok(());
            }
            let Some(current) = reading else {
                event(json!({"type":"skip","id":app,"reason":"unknown"}));
                println!("AppID {app}: counter unavailable, rotating without marking stalled");
                break;
            };
            let now = engine.now();
            let progress = current < low;
            if current != cards {
                println!(
                    "AppID {app}: {cards} -> {current} after {} s",
                    now.saturating_sub(changed).as_secs()
                );
                let delta = u64::from(low.saturating_sub(current));
                low = low.min(current);
                drops += delta;
                earned += delta;
                unconfirmed += delta;
                retry_inventory |= delta > 0;
                cards = current;
                changed = now;
            }
            let elapsed = now.saturating_sub(start);
            let session = active + elapsed;
            if progress {
                timeout = limit(prior + elapsed, earned);
            }
            let state = clock.observe(playtime, elapsed, progress);
            let tracked = engine.tracked(app);
            missing_tracking = if tracked == Some(false) && !progress {
                missing_tracking.saturating_add(1)
            } else {
                0
            };
            let early = insights::early_rotation(mode, state, missing_tracking, elapsed);
            if progress {
                streak = 0
            }

            println!(
                "Observed drops: {earned} this game ({:.2}/h), {drops} this pass ({:.2}/h)",
                rate(earned, prior + elapsed),
                rate(drops, session)
            );
            event(
                json!({"type":"reading","id":app,"count":cards,"timeout":timeout.as_secs(),
                "gameSeconds":(prior+elapsed).as_secs(),"tracked":tracked,"clock":state,"playMinutes":playtime.map(|v|v.0),"idle":now.saturating_sub(changed).as_secs(),"earned":earned,"drops":drops,"seconds":session.as_secs(),"rate":rate(drops,session),"gameRate":rate(earned,prior+elapsed)}),
            );
            // A final card can reach the inventory just after its badge changes.
            // In that case make one bounded retry before leaving the game.
            // Poll independently even when the badge never changes. A new asset alone
            // may be a trade or market purchase, so only matching decreases are confirmed.
            let periodic = now.saturating_sub(last_inventory) >= Duration::from_secs(600)
                || ((early || now.saturating_sub(changed) >= timeout)
                    && now.saturating_sub(last_inventory) >= Duration::from_secs(180));
            // A failed baseline must not disable verification for the entire queue.
            // Never infer arrivals across a gap in inventory coverage.
            if inventory.is_none() && engine.check_inventory() && periodic && !engine.cancelled() {
                inventory = engine.inventory();
                last_inventory = engine.now();
                unmatched = 0;
                unconfirmed = 0;
                event(
                    json!({"type":"inventory","id":app,"available":inventory.is_some(),"confirmed":verified,"added":0,"unmatched":0}),
                );
            } else {
                let attempts = if cards == 0 && retry_inventory { 2 } else { 1 };
                for attempt in 0..attempts {
                    if (unconfirmed == 0 && !periodic) || inventory.is_none() {
                        break;
                    }
                    if attempt != 0 && !engine.wait(&mut handle, Duration::from_secs(3))? {
                        return Ok(());
                    }
                    if engine.cancelled() || SKIP.load(Ordering::Relaxed) == app {
                        break;
                    }
                    let Some(before) = inventory.as_mut() else {
                        break;
                    };
                    last_inventory = engine.now();
                    let mut added = 0;
                    if let Some(after) = engine.inventory() {
                        let arrivals = crate::inventory::received(before, &after, app, u64::MAX);
                        unmatched = unmatched.saturating_add(arrivals);
                        added = unconfirmed.min(unmatched);
                        unmatched -= added;
                        // Remember already seen assets even if traded away and returned.
                        before.extend(after);
                        verified += added;
                        unconfirmed -= added;
                    } else {
                        inventory = None;
                    }
                    if engine.cancelled() {
                        return Ok(());
                    }
                    event(
                        json!({"type":"inventory","id":app,"available":inventory.is_some(),"confirmed":verified,"added":added,"unmatched":unmatched}),
                    );
                    if !UI.load(Ordering::Relaxed) {
                        println!(
                            "New cards seen in inventory: {verified} this pass. Inventory available: {}",
                            inventory.is_some()
                        );
                    }
                    retry_inventory = false;
                }
            }
            if cards == 0 {
                finished += 1;
                break;
            }
            let idle = now.saturating_sub(changed);
            println!(
                "AppID {app}: {cards} remaining, unchanged for {} / {} s",
                idle.as_secs(),
                timeout.as_secs()
            );
            if idle >= timeout || early {
                stalled += 1;
                if earned == 0 {
                    streak += 1
                } else {
                    streak = 0
                }
                event(
                    json!({"type":"stalled","id":app,"reason":if early{"untracked"}else{"timeout"},"idle":idle.as_secs(),"streak":streak}),
                );
                if streak >= 3 {
                    event(
                        json!({"type":"health","streak":streak,"tracked":tracked,"clock":state,"inventory":inventory.is_some()}),
                    );
                }
                println!("AppID {app}: stalled, rotating.");
                break;
            }
        }
        active += engine.now().saturating_sub(start);
        drop(handle);
        previous = Some(app);
    }
    println!("Queue finished. Completed: {finished}. Stalled: {stalled}.");
    Ok(())
}
// Synthetic engine. No client, saved credentials, worker or network access.
struct Demo {
    clock: std::cell::Cell<Duration>,
    start: std::cell::Cell<Duration>,
    paced: bool,
}
impl Engine for Demo {
    type Handle = ();
    fn prepare(&self) {
        self.start.set(self.clock.get());
    }
    fn public(&self, id: u32) -> Result<bool> {
        Ok(id != 104)
    }
    fn count(&self, id: u32) -> Result<Option<u32>> {
        let step = (self.clock.get() - self.start.get()).as_secs() / 30;
        Ok(match id {
            101 => Some(4),
            102 => Some(5u32.saturating_sub(step as u32)),
            103 => Some(6),
            107..=111 => Some((id - 101).saturating_sub((step / 3) as u32)),
            _ => None,
        })
    }
    fn launch(&self, _: u32) -> Result<Option<()>> {
        self.start.set(self.clock.get());
        Ok(Some(()))
    }
    fn now(&self) -> Duration {
        self.clock.get()
    }
    fn cancelled(&self) -> bool {
        STOP.load(Ordering::Relaxed)
    }
    fn wait(&self, _: &mut (), delay: Duration) -> Result<bool> {
        if self.paced && !delay.is_zero() {
            for _ in 0..8 {
                if self.cancelled() {
                    return Ok(false);
                }
                std::thread::sleep(Duration::from_millis(100));
            }
        }
        self.clock.set(self.now() + delay);
        Ok(!self.cancelled())
    }
}
pub fn simulate(live: bool, minutes: u64, desktop: bool, mode: Mode) -> Result<()> {
    let demo = Demo {
        clock: Default::default(),
        start: Default::default(),
        paced: desktop,
    };
    let mut queue = plan(
        [
            (101, Some(4)),
            (102, Some(5)),
            (103, Some(6)),
            (104, Some(2)),
            (105, None),
            (106, Some(0)),
            (107, Some(6)),
            (108, Some(7)),
            (109, Some(8)),
            (110, Some(9)),
            (111, Some(10)),
        ]
        .into_iter(),
        &HashSet::from([104]),
    );
    if let Some((ids, _)) = ORDER.get() {
        selected(&mut queue, ids);
    }
    let games: Vec<_> = queue
        .games
        .iter()
        .map(|&(id, count)| {
            let name = match id {
                101 => "Solar Drift",
                102 => "Skyline Valley",
                103 => "Paper Trails",
                107 => "Midnight Express",
                108 => "Blue Hour",
                109 => "Northwind",
                110 => "The Silent Islands",
                _ => "Last Light",
            };
            json!({"id":id,"count":count,"name":name,"installed":matches!(id,101|107|109|111)})
        })
        .collect();
    event(
        json!({"type":"plan","games":games,"private":queue.hidden,"unknown":queue.unknown,"running":0,"excluded":0}),
    );
    let preview = preview_order(mode, Store::Demo, live);
    let checkpoint = recovery_plan(mode, Store::Demo, &queue, live, preview)?;
    if live {
        drive_with(&demo, queue, Duration::from_secs(minutes * 60), checkpoint)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        cell::{Cell, RefCell},
        rc::Rc,
    };
    #[test]
    fn preview_recovers_only_public_counts_and_never_guesses_zero() {
        let mut items = test_badges(5);
        items.get_mut(&1).unwrap().remaining = Some(2);
        items.get_mut(&1).unwrap().issue = None;
        items.get_mut(&4).unwrap().issue = Some("format");
        items.get_mut(&5).unwrap().issue = Some("empty");
        let private = HashSet::from([2]);
        let mut seen = Vec::new();
        let result = verify_counts(&mut items, &private, None, CheckMode::Limited, &[], |id| {
            seen.push(id);
            Ok(match id {
                3 => (Some(0), "confirmed"),
                4 => (Some(1), "confirmed"),
                _ => (None, "missing"),
            })
        })
        .unwrap();
        assert_eq!(seen, [3, 4, 5]);
        assert_eq!(
            (result.checked, result.resolved, result.deferred),
            (3, 2, 0)
        );
        assert_eq!(items[&2].remaining, None);
        assert_eq!(items[&3].remaining, Some(0));
        assert_eq!(items[&5].remaining, None);
        let p = plan(items.iter().map(|(&id, b)| (id, b.remaining)), &private);
        assert_eq!(p.games, [(4, 1), (1, 2)]);
    }

    fn test_badges(n: u32) -> std::collections::BTreeMap<u32, badges::Badge> {
        (1..=n)
            .map(|id| {
                (
                    id,
                    badges::Badge {
                        title: String::new(),
                        remaining: None,
                        issue: Some("missing"),
                    },
                )
            })
            .collect()
    }

    #[test]
    fn saved_games_get_first_use_of_the_automatic_check_budget() {
        let mut items = test_badges(40);
        items.get_mut(&37).unwrap().remaining = Some(2);
        let private = HashSet::from([39]);
        let mut seen = Vec::new();
        let saved = [39, 40, 37, 38, 40, 99];
        let checks = verify_counts(
            &mut items,
            &private,
            None,
            CheckMode::Limited,
            &saved,
            |id| {
                seen.push(id);
                Ok(((id == 40).then_some(4), "confirmed"))
            },
        )
        .unwrap();
        assert_eq!(&seen[..4], &[40, 38, 1, 2]);
        assert_eq!(seen.len(), AUTO_CHECK_LIMIT);
        assert_eq!(seen.iter().filter(|&&id| id == 40).count(), 1);
        assert!(!seen.contains(&39));
        assert_eq!(checks.deferred, 14);
        assert_eq!(items[&40].remaining, Some(4));
        assert_eq!(items[&38].remaining, None);
    }

    #[test]
    fn progressive_preview_continues_after_twenty_four_and_skips_private() {
        let mut items = test_badges(40);
        let mut seen = Vec::new();
        let checks = verify_counts(
            &mut items,
            &HashSet::from([39]),
            None,
            CheckMode::Progressive,
            &[40],
            |id| {
                seen.push(id);
                Ok((Some(0), "confirmed"))
            },
        )
        .unwrap();
        assert_eq!(seen.first(), Some(&40));
        assert_eq!(
            (checks.checked, checks.resolved, checks.deferred),
            (39, 39, 0)
        );
        assert!(!seen.contains(&39));
    }

    #[test]
    fn automatic_limit_does_not_hide_selected_or_manually_checked_games() {
        let mut items = test_badges(30);
        let private = HashSet::new();
        let auto = verify_counts(&mut items, &private, None, CheckMode::Limited, &[], |_| {
            Ok((None, "empty"))
        })
        .unwrap();
        assert_eq!((auto.checked, auto.deferred), (24, 6));
        let selected = HashSet::from([30]);
        let run = verify_counts(
            &mut items,
            &private,
            Some(&selected),
            CheckMode::Limited,
            &[],
            |id| {
                assert_eq!(id, 30);
                Ok((Some(3), "confirmed"))
            },
        )
        .unwrap();
        assert_eq!(run.checked, 1);
        assert_eq!(items[&30].remaining, Some(3));
        let all = verify_counts(&mut items, &private, None, CheckMode::Diagnose, &[], |_| {
            Ok((Some(0), "confirmed"))
        })
        .unwrap();
        assert_eq!(all.resolved, 29);
        assert_eq!(items[&30].remaining, Some(3));
    }

    #[test]
    fn stop_and_auth_errors_end_verification_immediately() {
        for error in ["Stopped", "Steam rate limit reached", "Invalid session"] {
            let mut items = test_badges(3);
            let mut calls = 0;
            let result = verify_counts(
                &mut items,
                &HashSet::new(),
                None,
                CheckMode::Limited,
                &[],
                |_| {
                    calls += 1;
                    Err(error)
                },
            );
            assert_eq!(result.err(), Some(error));
            assert_eq!(calls, 1);
            assert!(items.values().all(|b| b.remaining.is_none()));
        }
    }

    #[test]
    fn privacy_requires_a_known_response() {
        assert_eq!(
            private_ids(br#"{"response":{"private_apps":{"appids":[42,42]}}}"#),
            Ok(HashSet::from([42]))
        );
        assert!(
            private_ids(br#"{"response":{"private_apps":{}}}"#)
                .unwrap()
                .is_empty()
        );
        for body in [
            r#"{}"#,
            r#"{"response":{}}"#,
            r#"{"response":{"private_apps":{"appids":[0]}}}"#,
            r#"{"response":{"private_apps":{"appids":["1"]}}}"#,
        ] {
            assert!(private_ids(body.as_bytes()).is_err())
        }
    }
    #[test]
    fn skip_hidden_unknown_and_completed() {
        let queue = plan(
            [
                (1, Some(4)),
                (2, Some(1)),
                (3, Some(0)),
                (4, None),
                (5, Some(3)),
            ]
            .into_iter(),
            &HashSet::from([1]),
        );
        assert_eq!((queue.hidden, queue.unknown), (1, 1));
        assert_eq!(queue.games, [(2, 1), (5, 3)]);
    }

    #[test]
    fn large_library_and_virtual_day() {
        let queue = plan(
            (1..=10000).map(|id| (id, Some(id % 7))),
            &HashSet::from([1, 2]),
        );
        assert_eq!(queue.games.len(), 10000 - 1428 - 2);
        assert!(
            queue
                .games
                .windows(2)
                .all(|p| (p[0].1, p[0].0) < (p[1].1, p[1].0))
        );
        let demo = Demo {
            clock: Default::default(),
            start: Default::default(),
            paced: false,
        };
        drive(&demo, games(&[101, 102]), Duration::from_secs(86400)).unwrap();
        assert_eq!(demo.now().as_secs(), 86400 + 300);
    }
    struct Handle(Rc<Cell<bool>>);
    impl Drop for Handle {
        fn drop(&mut self) {
            self.0.set(false)
        }
    }
    #[derive(Default)]
    struct Fake {
        verify_inventory: bool,
        missing_baseline: bool,
        inventory_reads: Cell<u32>,
        seconds: Cell<u64>,
        running: Rc<Cell<bool>>,
        starts: RefCell<Vec<(u32, u64)>>,
        fail_privacy: bool,
        gap: u64,
        lingering: bool,
        other_game: bool,
    }
    impl Engine for Fake {
        type Handle = Handle;
        fn check_inventory(&self) -> bool {
            self.verify_inventory
        }
        fn inventory(&self) -> Option<crate::inventory::Snapshot> {
            let n = self.inventory_reads.get();
            self.inventory_reads.set(n + 1);
            if n == 0 && self.missing_baseline {
                return None;
            }
            Some(if n == 3 {
                [(99, 2)].into_iter().collect()
            } else {
                Default::default()
            })
        }
        fn conflict(&self, _: u32) -> bool {
            self.other_game && self.seconds.get() == 60
        }
        fn resume(&self) -> Result<bool> {
            if self.conflict(0) {
                assert!(!self.running.get());
                self.seconds.set(660);
            }
            Ok(true)
        }
        fn transition(&self) -> bool {
            assert!(!self.running.get());
            self.seconds.set(self.seconds.get() + self.gap);
            true
        }
        fn occupied(&self, id: u32) -> bool {
            id == 10 || (self.lingering && !self.starts.borrow().is_empty())
        }
        fn public(&self, id: u32) -> Result<bool> {
            if self.fail_privacy && self.running.get() {
                return Err(PRIVACY);
            }
            Ok(id != 9 && !(id == 8 && self.running.get()))
        }
        fn count(&self, id: u32) -> Result<Option<u32>> {
            Ok(match id {
                1 if self.seconds.get() >= 60 => Some(3),
                2 if self.running.get() => Some(0),
                3 if self.running.get() => None,
                _ => Some(4),
            })
        }
        fn launch(&self, id: u32) -> Result<Option<Handle>> {
            assert!(!self.running.replace(true));
            self.starts.borrow_mut().push((id, self.seconds.get()));
            Ok(Some(Handle(self.running.clone())))
        }
        fn now(&self) -> Duration {
            Duration::from_secs(self.seconds.get())
        }
        fn wait(&self, _: &mut Handle, d: Duration) -> Result<bool> {
            self.seconds.set(self.seconds.get() + d.as_secs());
            assert!(self.seconds.get() < 20000);
            Ok(true)
        }
    }
    fn games(ids: &[u32]) -> Plan {
        Plan {
            games: ids.iter().map(|&id| (id, 4)).collect(),
            ..Plan::default()
        }
    }
    #[test]
    fn inventory_checks_include_an_independent_end_of_game_read() {
        let off = Fake::default();
        drive(&off, games(&[2]), Duration::from_secs(180)).unwrap();
        assert_eq!(off.inventory_reads.get(), 0);
        let on = Fake {
            verify_inventory: true,
            ..Fake::default()
        };
        drive(&on, games(&[4, 2]), Duration::from_secs(180)).unwrap();
        assert_eq!(on.inventory_reads.get(), 4);
        assert_eq!(on.seconds.get(), 243);
        assert!(!on.running.get());
    }
    #[test]
    fn missing_inventory_baseline_is_retried_without_restarting() {
        let fake = Fake {
            verify_inventory: true,
            missing_baseline: true,
            ..Fake::default()
        };
        drive(&fake, games(&[4, 2]), Duration::from_secs(180)).unwrap();
        assert_eq!(fake.inventory_reads.get(), 4);
        assert!(!fake.running.get());
    }
    #[test]
    fn handover_and_active_game_exclusion() {
        let fake = Fake {
            gap: 3,
            ..Fake::default()
        };
        drive(&fake, games(&[10, 4, 2]), Duration::from_secs(180)).unwrap();
        assert_eq!(*fake.starts.borrow(), [(4, 0), (2, 183)]);
        let busy = Fake {
            gap: 3,
            lingering: true,
            ..Fake::default()
        };
        assert!(drive(&busy, games(&[4, 2]), Duration::from_secs(180)).is_err());
        assert_eq!(busy.starts.borrow().len(), 1);
    }
    #[test]
    fn pause_preserves_active_time_only_while_count_is_unchanged() {
        // After 60 seconds of play and a 10 minute pause, only 120 active seconds remain.
        for (id, next) in [(4, 780), (1, 840)] {
            let engine = Fake {
                other_game: true,
                ..Fake::default()
            };
            drive(&engine, games(&[id, 2]), Duration::from_secs(180)).unwrap();
            assert_eq!(*engine.starts.borrow(), [(id, 0), (id, 660), (2, next)]);
        }
    }
    #[test]
    fn rates_use_active_seconds() {
        assert_eq!(rate(0, Duration::ZERO), 0.);
        assert_eq!(rate(2, Duration::from_secs(1800)), 4.);
    }
    #[test]
    fn default_two_hour_rotation() {
        let e = Fake::default();
        drive(&e, games(&[4, 2]), Duration::from_secs(7200)).unwrap();
        assert_eq!(*e.starts.borrow(), [(4, 0), (2, 7200)]);
        assert!(!e.running.get());
    }
    #[test]
    fn three_minutes_reset_on_drop_and_rotate_once() {
        let e = Fake::default();
        drive(&e, games(&[4, 1, 2]), Duration::from_secs(180)).unwrap();
        assert_eq!(*e.starts.borrow(), [(4, 0), (1, 180), (2, 360)]);
        assert_eq!(e.seconds.get(), 420);
        let reset = Fake::default();
        drive(&reset, games(&[1, 2]), Duration::from_secs(180)).unwrap();
        assert_eq!(*reset.starts.borrow(), [(1, 0), (2, 240)]);
    }
    #[test]
    fn changing_privacy_and_missing_counters() {
        let e = Fake::default();
        drive(&e, games(&[9, 8, 3, 2]), Duration::from_secs(180)).unwrap();
        assert_eq!(*e.starts.borrow(), [(8, 0), (3, 60), (2, 120)]);
    }
    #[test]
    fn privacy_failure_releases_worker_and_stops() {
        let e = Fake {
            fail_privacy: true,
            ..Fake::default()
        };
        assert_eq!(
            drive(&e, games(&[4, 2]), Duration::from_secs(180)),
            Err(PRIVACY)
        );
        assert!(!e.running.get());
        assert_eq!(e.starts.borrow().len(), 1);
    }
}
