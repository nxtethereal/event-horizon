//! A selection as one line of text, short enough to paste in a chat: "EH1-" + deflate + base64url.
//! The same format 1.5 and 1.6 write, so codes travel between versions.
use std::io::{Read, Write};

pub const PREFIX: &str = "EH1-";
const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

fn b64_encode(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len() * 4 / 3 + 3);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        out.push(B64[(n >> 18) as usize & 63] as char);
        out.push(B64[(n >> 12) as usize & 63] as char);
        if c.len() > 1 { out.push(B64[(n >> 6) as usize & 63] as char); }
        if c.len() > 2 { out.push(B64[n as usize & 63] as char); }
    }
    out
}

fn b64_decode(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0u32);
    for ch in text.bytes() {
        let v = B64.iter().position(|&b| b == ch)? as u32;
        acc = acc << 6 | v; bits += 6;
        if bits >= 8 { bits -= 8; out.push((acc >> bits) as u8); acc &= (1 << bits) - 1; }
    }
    Some(out)
}

pub fn encode(switches: &[&str]) -> String {
    let mut z = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::best());
    let _ = z.write_all(switches.join(",").as_bytes());
    format!("{PREFIX}{}", b64_encode(&z.finish().unwrap_or_default()))
}

/// None = not a share code. Only names made of letters, digits and underscores come back; anything else is dropped.
pub fn decode(text: &str) -> Option<Vec<String>> {
    let at = text.find(PREFIX)?;
    let body: String = text[at + PREFIX.len()..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-').take(6000).collect();
    if body.len() < 8 { return None; }
    let raw = b64_decode(&body)?;
    let mut plain = Vec::new();
    flate2::read::DeflateDecoder::new(&raw[..]).take(65537).read_to_end(&mut plain).ok()?;
    if plain.len() > 65536 { return None; }
    let s = String::from_utf8(plain).ok()?;
    let mut out: Vec<String> = Vec::new();
    for x in s.split(',').map(|x| x.trim()) {
        if (2..=60).contains(&x.len()) && x.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') && !out.iter().any(|o| o == x) { out.push(x.to_owned()); }
    }
    Some(out)
}

pub fn self_test() -> String {
    let all: Vec<&str> = crate::catalog::FEATURES.iter().map(|f| f.sw).collect();
    let code = encode(&all);
    let back = decode(&format!("try my setup: {code} gl"));
    // a code written by 1.6 (.NET's deflate) must read too
    let old = decode("EH1-c0_MzcxLDylPTcwu1vHMKygtgbKDUtPjc3OTi4t1_PI9wpw9dfzySxyDUhNzgsszS5IzAA");
    let ok = back.as_deref() == Some(&all.iter().map(|s| s.to_string()).collect::<Vec<_>>()[..]) && decode("hello").is_none() && decode("EH1-!!!!").is_none();
    format!("share code: {}, {} options = {} characters{}", if ok { "round trip ok" } else { "FAILED" }, all.len(), code.len(), match old { Some(l) if l == ["GamingTweaks", "InputTweaks", "Reg_mmcss", "NoHVCI", "NotARealSwitch"] => "; a code written by 1.6 reads the same", _ => "; a code written by 1.6 did NOT read: FAILED" })
}
