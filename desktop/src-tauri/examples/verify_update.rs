//! Offline release gate. It needs only the public key and never runs the payload.
use base64::{Engine, engine::general_purpose::STANDARD};
use minisign_verify::{PublicKey, Signature};
use std::process::ExitCode;

fn decode(data: &str) -> Option<String> {
    String::from_utf8(STANDARD.decode(data.trim()).ok()?).ok()
}

fn verify() -> Option<()> {
    let path = std::env::args_os().nth(1)?;
    let mut sig_path = path.clone();
    sig_path.push(".sig");
    if !(1..=128 * 1024 * 1024).contains(&std::fs::metadata(&path).ok()?.len())
        || std::fs::metadata(&sig_path).ok()?.len() > 16384
    {
        return None;
    }
    let key = PublicKey::decode(&decode(&std::env::var("IDLE_UPDATE_PUBKEY").ok()?)?).ok()?;
    let sig = Signature::decode(&decode(&std::fs::read_to_string(sig_path).ok()?)?).ok()?;
    key.verify(&std::fs::read(path).ok()?, &sig, false).ok()?;
    let mut versions = sig
        .trusted_comment()
        .split('\t')
        .filter_map(|s| s.strip_prefix("version:"));
    let version = versions.next()?;
    if versions.next().is_some() || version.trim_start_matches('v') != env!("CARGO_PKG_VERSION") {
        return None;
    }
    Some(())
}

fn main() -> ExitCode {
    if verify().is_some() {
        ExitCode::SUCCESS
    } else {
        eprintln!("Update payload, public key, signature or signed version did not match.");
        ExitCode::FAILURE
    }
}
