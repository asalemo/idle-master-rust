use crate::Result;
use reqwest::{
    Url,
    blocking::Client,
    header::{COOKIE, HeaderValue},
    redirect::Policy,
};
use scraper::{Html, Selector};
use std::{collections::BTreeMap, io::Read, time::Duration};

#[derive(Debug, PartialEq)]
pub struct Badge {
    pub title: String,
    pub issue: Option<&'static str>,
    pub remaining: Option<u32>,
}

// Public Steam event badge IDs, not playable games. Do not infer this from an
// empty counter or a translated title: an ordinary game may have either.
pub(crate) fn sale_badge(id: u32) -> bool {
    matches!(id, 2_861_690 | 2_861_720) // Summer and Winter Sale 2024
}

pub fn separate_sales(items: &mut BTreeMap<u32, Badge>) -> usize {
    let before = items.len();
    items.retain(|&id, _| !sale_badge(id));
    before - items.len()
}

#[derive(Default)]
struct Page {
    broken: usize,
    games: BTreeMap<u32, Badge>,
    last: u32,
}

fn remaining(text: &str) -> Option<u32> {
    let lower = text.trim().trim_end_matches('.').to_ascii_lowercase();
    match lower.split_whitespace().collect::<Vec<_>>().as_slice() {
        ["no", "more", "card", "drops", "remaining"] | ["no", "card", "drops", "remaining"] => {
            Some(0)
        }
        [n, "card", "drop" | "drops", "remaining"] => n.parse().ok(),
        _ => None,
    }
}

fn parse(html: &str) -> Result<Page> {
    let doc = Html::parse_document(html);
    let select = |s: &str| Selector::parse(s).unwrap();
    if doc
        .select(&select(".badges_sheet, .badge_row"))
        .next()
        .is_none()
    {
        return Err("Missing badge list. Check Steam Community sign-in or page format.");
    }
    let base = Url::parse("https://steamcommunity.com/").unwrap();
    let mut page = Page {
        last: 1,
        ..Page::default()
    };
    for url in doc
        .select(&select("a.pagelink"))
        .filter_map(|el| base.join(el.attr("href")?).ok())
    {
        for (_, v) in url.query_pairs().filter(|(k, _)| k == "p") {
            if let Ok(n) = v.parse() {
                page.last = page.last.max(n);
            }
        }
    }
    let overlay = select("a.badge_row_overlay");
    let fallback = select("a[href*='/gamecards/']");
    let title = select(".badge_title");
    let count = select(".progress_info_bold");
    for row in doc.select(&select(".badge_row")) {
        let Some(url) = row
            .select(&overlay)
            .chain(row.select(&fallback))
            .filter_map(|el| base.join(el.attr("href")?).ok())
            .find(|url| {
                url.host_str() == Some("steamcommunity.com") && url.path().contains("/gamecards/")
            })
        else {
            if row.value().classes().any(|c| c == "game")
                || row.select(&count).next().is_some()
                || row.select(&fallback).next().is_some()
            {
                page.broken += 1;
            }
            continue;
        };
        if url.query_pairs().any(|(k, v)| k == "border" && v == "1") {
            continue;
        }
        let Some((_, tail)) = url.path().rsplit_once("/gamecards/") else {
            continue;
        };
        let Ok(id) = tail.trim_end_matches('/').parse::<u32>() else {
            page.broken += 1;
            continue;
        };
        if id == 0 {
            page.broken += 1;
            continue;
        }
        let title = row
            .select(&title)
            .next()
            .and_then(|el| el.text().find(|t| !t.trim().is_empty()))
            .unwrap_or("")
            .trim()
            .chars()
            .filter(|c| !c.is_control())
            .collect();
        let text = row
            .select(&count)
            .next()
            .map(|el| el.text().collect::<String>());
        let remaining = text.as_deref().and_then(remaining);
        let issue = match text.as_deref() {
            None => Some("missing"),
            Some(t) if t.trim().is_empty() => Some("empty"),
            Some(_) if remaining.is_none() => Some("format"),
            _ => None,
        };
        page.games.insert(
            id,
            Badge {
                title,
                remaining,
                issue,
            },
        );
    }
    Ok(page)
}

#[test]
fn distinguishes_session_id_and_validates_one_manual_value() {
    for value in [
        "0123456789abcdef12345678",
        "sessionid=0123456789abcdef12345678",
    ] {
        assert_eq!(
            session(value).unwrap_err(),
            "Steam sessionid is not a sign-in"
        );
    }
    for value in [
        "steamLoginSecure=76561198000000000%7c%7Cexample",
        " 76561198000000000||example ",
    ] {
        let (id, header) = session(value).unwrap();
        assert_eq!(id, 76561198000000000);
        assert!(header.is_sensitive());
    }
    for value in [
        "76561198000000000",
        "Cookie: steamLoginSecure=x",
        "76561198000000000||x; sessionid=y",
        "76561198000000000||x\nother",
    ] {
        assert!(session(value).is_err());
    }
}

fn session(value: &str) -> Result<(u64, HeaderValue)> {
    let error = "Invalid Steam Community session format";
    let value = value.trim();
    if value.starts_with("sessionid=")
        || (value.len() == 24 && value.bytes().all(|b| b.is_ascii_hexdigit()))
    {
        return Err("Steam sessionid is not a sign-in");
    }
    let value = value.strip_prefix("steamLoginSecure=").unwrap_or(value);
    let (id, token) = value
        .get(17..23)
        .filter(|s| s.eq_ignore_ascii_case("%7C%7C"))
        .map(|_| (&value[..17], &value[23..]))
        .or_else(|| value.split_once("||"))
        .ok_or(error)?;
    if id.len() != 17
        || !id.bytes().all(|b| b.is_ascii_digit())
        || token.is_empty()
        || !token
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.%~".contains(&b))
    {
        return Err(error);
    }
    let mut header =
        HeaderValue::from_str(&format!("steamLoginSecure={id}%7C%7C{token}")).map_err(|_| error)?;
    header.set_sensitive(true);
    Ok((id.parse().map_err(|_| error)?, header))
}

fn badge_redirect(url: &Url) -> bool {
    if url.scheme() != "https"
        || url.host_str() != Some("steamcommunity.com")
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return false;
    }
    matches!(url.path().trim_matches('/').split('/').collect::<Vec<_>>().as_slice(),
        ["id" | "profiles", name, "badges" | "ajaxgetboostereligibility"] if !name.is_empty())
        || matches!(url.path().trim_matches('/').split('/').collect::<Vec<_>>().as_slice(),["id"|"profiles",name,"gamecards",app] if !name.is_empty() && app.parse::<u32>().is_ok())
}

fn read(client: &Client, id: u64, cookie: &HeaderValue, index: u32) -> Result<Page> {
    parse(&html(
        client,
        id,
        cookie,
        format!("badges/?l=english&p={index}"),
        true,
    )?)
}
fn html(
    client: &Client,
    id: u64,
    cookie: &HeaderValue,
    path: String,
    scanning: bool,
) -> Result<String> {
    let url = format!("https://steamcommunity.com/profiles/{id}/{path}");
    let make = || client.get(&url).header(COOKIE, cookie.clone());
    let response = if scanning {
        crate::guard::scan_request(make)
    } else {
        crate::guard::request(make)
    }?;
    match response.status().as_u16() {
        200 => (),
        301..=399 | 401 | 403 => {
            return Err("Steam refused or redirected the request. Check the session.");
        }
        429 => return Err("Steam rate limit reached. Try later."),
        _ => return Err("Unexpected Steam HTTP response"),
    }
    let mut body = String::new();
    const LIMIT: u64 = 8 * 1024 * 1024;
    response
        .take(LIMIT + 1)
        .read_to_string(&mut body)
        .map_err(|_| "Cannot read Steam response")?;
    if body.len() > LIMIT as usize {
        return Err("Badge page exceeds size limit");
    }
    let signed_in = body
        .split("g_steamID")
        .skip(1)
        .filter_map(|s| s.trim_start().strip_prefix('='))
        .filter_map(|s| s.split(';').next())
        .any(|s| s.trim().trim_matches(['\'', '"']) == id.to_string());
    if !signed_in {
        return Err("Steam Community did not confirm the signed-in account");
    }
    Ok(body)
}

pub struct Web {
    pub id: u64,
    pub cookie: HeaderValue,
    client: Client,
}
impl Web {
    pub fn eligibility(&self) -> Option<std::collections::BTreeSet<u32>> {
        let url = format!(
            "https://steamcommunity.com/profiles/{}/ajaxgetboostereligibility/?l=english",
            self.id
        );
        let response = self
            .client
            .get(url)
            .header(COOKIE, self.cookie.clone())
            .send()
            .ok()?;
        if response.status() != 200
            || !response
                .url()
                .path()
                .trim_end_matches('/')
                .ends_with("/ajaxgetboostereligibility")
        {
            return None;
        }
        let mut html = String::new();
        response.take(4_000_001).read_to_string(&mut html).ok()?;
        if html.len() > 4_000_000 {
            return None;
        }
        eligible_ids(&html)
    }
    pub fn count(&self, app: u32) -> Result<Option<u32>> {
        Ok(self.inspect(app)?.0)
    }
    pub fn inspect(&self, app: u32) -> Result<(Option<u32>, &'static str)> {
        individual(&self.game_page(app, true)?)
    }
    pub fn sample(&self, app: u32) -> Result<(Option<u32>, Option<crate::insights::Playtime>)> {
        let doc = Html::parse_document(&self.game_page(app, false)?);
        Ok((counter(&doc)?.0, playtime(&doc)))
    }
    fn game_page(&self, app: u32, scanning: bool) -> Result<String> {
        html(
            &self.client,
            self.id,
            &self.cookie,
            format!("gamecards/{app}/?l=english"),
            scanning,
        )
    }
}
pub fn benchmark() -> Result<()> {
    let mut total = 0u64;
    let fixture = "<div class='badge_title_stats'><span class='progress_info_bold'>4 card drops remaining</span></div>";
    individual(fixture)?;
    println!("READY");
    let mut line = String::new();
    std::io::stdin().read_line(&mut line).map_err(|_| "stdin")?;
    for _ in 0..100000 {
        total += u64::from(
            individual(std::hint::black_box(fixture))?
                .0
                .ok_or("missing")?,
        );
    }
    println!("{total}");
    Ok(())
}
// The game badge request already forces English. Never guess from unrelated numbers.
fn playtime(doc: &Html) -> Option<crate::insights::Playtime> {
    let sel = Selector::parse(".badge_title_stats_playtime").ok()?;
    let text = doc.select(&sel).next()?.text().collect::<String>();
    let lower = text.trim().to_ascii_lowercase();
    let words = lower.split_whitespace().collect::<Vec<_>>();
    let [number, "hr" | "hrs" | "hour" | "hours", "on", "record"] = words.as_slice() else {
        return None;
    };
    let (whole, tenths) = number
        .split_once('.')
        .map_or((*number, None), |(a, b)| (a, Some(b)));
    let mut groups = whole.split(',');
    let first = groups.next()?;
    if first.is_empty() || (whole.contains(',') && first.len() > 3) || groups.any(|s| s.len() != 3)
    {
        return None;
    }
    let minutes = whole
        .replace(',', "")
        .parse::<u32>()
        .ok()?
        .checked_mul(60)?;
    match tenths {
        Some(d) if d.len() == 1 => Some((minutes.checked_add(d.parse::<u32>().ok()? * 6)?, 6)),
        None => Some((minutes, 60)),
        _ => None,
    }
}
#[test]
fn playtime_precision_is_preserved() {
    for (text, value) in [
        ("1,234.5 hrs on record", Some((74070, 6))),
        ("1 hr on record", Some((60, 60))),
        ("13,2 hrs on record", None),
        ("2 cards remaining", None),
    ] {
        assert_eq!(
            playtime(&Html::parse_document(&format!(
                "<div class='badge_title_stats_playtime'>{text}</div>"
            ))),
            value
        );
    }
    assert_eq!(playtime(&Html::parse_document("<main/>")), None);
}
fn individual(body: &str) -> Result<(Option<u32>, &'static str)> {
    counter(&Html::parse_document(body))
}
fn counter(doc: &Html) -> Result<(Option<u32>, &'static str)> {
    static SELECTOR: std::sync::LazyLock<Selector> = std::sync::LazyLock::new(|| {
        Selector::parse(".badge_title_stats_content .progress_info_bold, .badge_title_stats .progress_info_bold").unwrap()
    });
    let sel = &*SELECTOR;
    let mut reason = "noCounter";
    for el in doc.select(sel) {
        let text = el.text().collect::<String>();
        if let Some(count) = remaining(&text) {
            return Ok((Some(count), "confirmed"));
        }
        reason = if text.trim().is_empty() {
            "empty"
        } else {
            "format"
        };
    }
    if reason == "noCounter" {
        let stats = Selector::parse(".badge_title_stats_content, .badge_title_stats").unwrap();
        if doc.select(&stats).next().is_none() {
            reason = "noBadge";
        }
    }
    Ok((None, reason))
}
pub fn scan_with(
    check_only: bool,
    value: zeroize::Zeroizing<String>,
) -> Result<(Web, BTreeMap<u32, Badge>, u32)> {
    let (id, cookie) = session(&value)?;
    let client = Client::builder()
        .redirect(Policy::custom(|attempt| {
            if attempt.previous().len() <= 2 && badge_redirect(attempt.url()) {
                attempt.follow()
            } else {
                attempt.stop()
            }
        }))
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|_| "Cannot initialize HTTPS")?;
    let mut page = read(&client, id, &cookie, 1)?;
    drop(value);
    println!("Steam Community authenticated. First badge page readable.");

    let mut index = 1;
    crate::queue::scan_progress(index, page.last);
    while !check_only && index < page.last {
        if crate::worker::STOP.load(std::sync::atomic::Ordering::Relaxed) {
            return Err("Stopped");
        }
        if index >= 500 {
            return Err("Pagination limit reached. Results incomplete.");
        }
        index += 1;
        std::thread::sleep(Duration::from_millis(750));
        let next = read(&client, id, &cookie, index)?;
        page.last = page.last.max(next.last);
        page.broken += next.broken;
        page.games.extend(next.games);
        crate::queue::scan_progress(index, page.last);
    }
    if !check_only {
        println!(
            "Badge pages: {index}. Unique games: {}. Unrecognized rows: {}.",
            page.games.len(),
            page.broken
        );
        crate::queue::event(
            serde_json::json!({"type":"parsed","broken":page.broken,"pages":index}),
        );
    }
    Ok((Web { id, cookie, client }, page.games, index))
}
pub fn fetch(
    check_only: bool,
    source: crate::auth::Source,
    remember: bool,
    summary: bool,
) -> Result<()> {
    let value = crate::auth::obtain(source)?;
    let pending = remember.then(|| value.clone());
    let (web, mut items, index) = scan_with(check_only, value)?;
    let sales = separate_sales(&mut items);
    if !check_only {
        crate::queue::verify_summary(&web, &mut items)?;
    }
    if let Some(value) = pending {
        let _lock = crate::guard::exclusive()?;
        crate::auth::save(&value)?;
        println!("Session saved for this system user.");
    }
    if check_only {
        return Ok(());
    }
    let mut total = 0u64;
    let mut unknown = 0;
    let mut eligible = 0;
    let games = items.len();
    for (app, game) in items {
        match game.remaining {
            Some(0) => continue,
            Some(n) => {
                total += u64::from(n);
                eligible += 1;
                if !summary {
                    println!("{app}\t{n}\t{}", game.title)
                }
            }
            None => {
                unknown += 1;
                if !summary {
                    println!("{app}\t?\t{}", game.title)
                }
            }
        }
    }
    println!(
        "Pages: {index}. Games: {games}. With drops: {eligible}. Confirmed remaining drops: {total}. Unknown counters: {unknown}. Sale badges excluded: {sales}."
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_missing_game_counter_is_not_evidence_of_a_sale_badge() {
        let mut items = [2_861_690, 2_861_720, 42]
            .into_iter()
            .map(|id| {
                (
                    id,
                    Badge {
                        title: "Summer Sale 2024".into(),
                        remaining: None,
                        issue: Some("missing"),
                    },
                )
            })
            .collect();
        assert_eq!(separate_sales(&mut items), 2);
        assert_eq!(items[&42].remaining, None);
    }

    #[test]
    fn unreadable_badges_have_a_structural_reason() {
        assert_eq!(individual("<main/>"), Ok((None, "noBadge")));
        assert_eq!(
            individual("<div class='badge_title_stats'></div>"),
            Ok((None, "noCounter"))
        );
        assert_eq!(
            individual(
                "<div class='badge_title_stats'><span class='progress_info_bold'> </span></div>"
            ),
            Ok((None, "empty"))
        );
        assert_eq!(
            individual(
                "<div class='badge_title_stats'><span class='progress_info_bold'>4 hours played</span></div>"
            ),
            Ok((None, "format"))
        );
    }
    #[test]
    fn counts_are_strict() {
        assert_eq!(remaining("1 card drop remaining."), Some(1));
        assert_eq!(remaining("No more card drops remaining"), Some(0));
        assert_eq!(remaining("4 hours"), None);
        assert!(parse("<form>Login</form>").is_err());
    }
    #[test]
    fn paginated_normal_badges_only() {
        let html = r#"<a class="pagelink" href="?l=english&amp;p=3"></a>
        <div class="game badge_row"><a class="badge_row_overlay" href="/gamecards/42/"></a>
        <div class="badge_title">A &amp; B<span>stats</span></div>
        <span class="progress_info_bold">4&nbsp;card drops remaining</span></div>
        <div class="badge_row"><a class="badge_row_overlay" href="/gamecards/42/?border=1"></a></div>
        <div class="badge_row"><a class="badge_row_overlay" href="/gamecards/43/"></a></div>"#;
        let page = parse(html).unwrap();
        assert_eq!(page.last, 3);
        assert_eq!(
            page.games[&42],
            Badge {
                title: "A & B".into(),
                issue: None,
                remaining: Some(4)
            }
        );
        assert_eq!(page.games[&43].remaining, None);
    }
    #[test]
    fn session_header_is_sensitive_and_single() {
        assert!(
            session("76561198000000000||example")
                .unwrap()
                .1
                .is_sensitive()
        );
        assert!(session("76561198000000000||x;other=bad").is_err());
    }
}

#[test]
fn restrict_redirects_to_steam_badges() {
    assert!(badge_redirect(
        &Url::parse("https://steamcommunity.com/id/name/badges/?p=2").unwrap()
    ));
    for url in [
        "http://steamcommunity.com/id/name/badges/",
        "https://example.com/profiles/1/badges/",
        "https://steamcommunity.com/login/",
    ] {
        assert!(!badge_redirect(&Url::parse(url).unwrap()));
    }
}

#[test]
fn audit_detects_broken_game_rows_and_recovers_alternate_links() {
    let page = parse(
        r#"<div class="badge_row"><a href="/id/x/gamecards/19"></a></div>
 <div class="badge_row"><a class="badge_row_overlay" href="/gamecards/x"></a></div>
 <div class="badge_row"><div class="progress_info_bold"></div></div>
 <div class="badge_row"><a href="/gamecards/10?border=1"></a></div>
 <div class="badge_row"><a href="/badges/10"></a></div>"#,
    )
    .unwrap();
    assert!(page.games.contains_key(&19));
    assert_eq!(page.games.len(), 1);
    assert_eq!(page.broken, 2);
}

fn eligible_ids(body: &str) -> Option<std::collections::BTreeSet<u32>> {
    let doc = Html::parse_fragment(body);
    let list = Selector::parse(".booster_eligibility_results .booster_eligibility_games").ok()?;
    let games = Selector::parse("li.booster_eligibility_game").ok()?;
    let link = Selector::parse("a[href*='/gamecards/']").ok()?;
    let mut ids = std::collections::BTreeSet::new();
    let base = Url::parse("https://steamcommunity.com/").ok()?;
    for row in doc.select(&list).next()?.select(&games) {
        let href = row.select(&link).next()?.attr("href")?;
        let url = base.join(href).ok()?;
        if url.host_str() != Some("steamcommunity.com") {
            return None;
        }
        let id = url
            .path()
            .rsplit_once("/gamecards/")?
            .1
            .trim_end_matches('/')
            .parse::<u32>()
            .ok()?;
        if id == 0 {
            return None;
        }
        ids.insert(id);
    }
    (!ids.is_empty()).then_some(ids)
}
#[test]
fn booster_eligibility_requires_steam_list_and_valid_game_links() {
    let html = r#"<div class="booster_eligibility_results"><ul class="booster_eligibility_games"><li class="booster_eligibility_game"><a href="/id/test/gamecards/42/">game</a></li></ul></div>"#;
    assert!(eligible_ids(html).unwrap().contains(&42));
    assert!(eligible_ids(&html.replace("/42/", "/bad/")).is_none());
    assert!(eligible_ids("login").is_none());
}
