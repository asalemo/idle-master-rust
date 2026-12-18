use crate::{Result, worker::STOP};
use std::{
    fs::{File, OpenOptions},
    sync::atomic::Ordering,
    time::Duration,
};

fn lock(path: &std::path::Path) -> Result<File> {
    let f = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)
        .map_err(|_| "Cannot create engine lock")?;
    f.try_lock()
        .map_err(|_| "Another engine is active or locking is unavailable")?;
    Ok(f)
}
pub fn exclusive() -> Result<File> {
    lock(
        &std::env::home_dir()
            .ok_or("Missing home directory")?
            .join(".idle-master-engine.lock"),
    )
}

fn throttle_delay(value: Option<&reqwest::header::HeaderValue>, attempt: u64) -> Option<u64> {
    let delay = match value {
        Some(header) => header.to_str().ok()?.parse::<u64>().ok()?,
        None => 30 * attempt,
    };
    (delay <= 120).then_some(delay.max(5))
}

#[test]
fn throttle_respects_server_delay_and_bounds() {
    assert_eq!(throttle_delay(None, 2), Some(60));
    assert_eq!(throttle_delay(Some(&"47".parse().unwrap()), 1), Some(47));
    assert_eq!(throttle_delay(Some(&"180".parse().unwrap()), 1), None);
    assert_eq!(throttle_delay(Some(&"invalid".parse().unwrap()), 1), None);
}

fn pause(secs: u64) -> Result<()> {
    crate::queue::retrying(secs);
    for _ in 0..secs * 10 {
        if STOP.load(Ordering::Relaxed) {
            return Err("Stopped");
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Ok(())
}

// Retry only the interrupted read, never a login or a game command.
pub fn scan_request(
    make: impl Fn() -> reqwest::blocking::RequestBuilder,
) -> Result<reqwest::blocking::Response> {
    resume(
        || request(&make),
        |response, attempt| {
            if response.status().as_u16() == 429 {
                throttle_delay(
                    response.headers().get(reqwest::header::RETRY_AFTER),
                    attempt,
                )
            } else {
                None
            }
        },
        pause,
    )
}

fn resume<T>(
    mut read: impl FnMut() -> Result<T>,
    delay: impl Fn(&T, u64) -> Option<u64>,
    mut wait: impl FnMut(u64) -> Result<()>,
) -> Result<T> {
    for attempt in 1..=2 {
        match read() {
            Ok(value) => {
                let Some(seconds) = delay(&value, attempt) else {
                    return Ok(value);
                };
                drop(value);
                wait(seconds)?;
            }
            Err("Transient network failure") => wait(15 * attempt)?,
            Err(error) => return Err(error),
        }
    }
    read()
}

#[test]
fn interrupted_read_resumes_in_place_and_stops_on_cancel() {
    let mut replies = [Err("Transient network failure"), Ok(429), Ok(200)].into_iter();
    let mut waits = Vec::new();
    assert_eq!(
        resume(
            || replies.next().unwrap(),
            |status, _| (*status == 429).then_some(47),
            |secs| {
                waits.push(secs);
                Ok(())
            }
        ),
        Ok(200)
    );
    assert_eq!(waits, [15, 47]);
    assert_eq!(
        resume(|| Ok(429), |_, _| Some(30), |_| Err("Stopped")),
        Err("Stopped")
    );
    assert_eq!(
        resume::<u32>(|| Err("401"), |_, _| None, |_| panic!()),
        Err("401")
    );
}

pub fn request(
    make: impl Fn() -> reqwest::blocking::RequestBuilder,
) -> Result<reqwest::blocking::Response> {
    retry(
        || {
            let response = make().send().map_err(|e| {
                if e.is_timeout() || e.is_connect() {
                    "Transient network failure"
                } else {
                    "Steam request failed"
                }
            })?;
            match response.status().as_u16() {
                502..=504 => Err("Transient network failure"),
                _ => Ok(response),
            }
        },
        pause,
    )
}
fn retry<T>(
    mut call: impl FnMut() -> Result<T>,
    mut wait: impl FnMut(u64) -> Result<()>,
) -> Result<T> {
    for delay in [2, 6] {
        match call() {
            Err("Transient network failure") => wait(delay)?,
            other => return other,
        }
    }
    call()
}
#[test]
fn retry_policy() {
    let mut n = 0;
    let mut delays = vec![];
    assert_eq!(
        retry(
            || {
                n += 1;
                if n < 3 {
                    Err("Transient network failure")
                } else {
                    Ok(42)
                }
            },
            |t| {
                delays.push(t);
                Ok(())
            }
        ),
        Ok(42)
    );
    assert_eq!(delays, [2, 6]);
    for error in ["401", "429", "Account changed"] {
        assert_eq!(retry::<()>(|| Err(error), |_| panic!()), Err(error))
    }
    assert_eq!(
        retry::<()>(|| Err("Transient network failure"), |_| Err("Stopped")),
        Err("Stopped")
    );
}
#[test]
fn one_engine() {
    let path = std::env::temp_dir().join(format!("idle-test-{}.lock", std::process::id()));
    let first = lock(&path).unwrap();
    assert!(lock(&path).is_err());
    drop(first);
    drop(lock(&path).unwrap());
    std::fs::remove_file(path).unwrap()
}
