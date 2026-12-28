//! Copied from the publisher's tools/envelope-verify/src/ima.rs at the commit pinned in
//! Cargo.toml, without its unit tests: there it is part of a program, not of a library.
//! Nothing below this line is changed.
//!
//! The kernel's IMA measurement list, binary form, replayed into the PCRs it
//! extends in the SHA-256 bank: PCR 10 by default, and whatever a `pcr=` rule
//! of the policy names (TactiQ OS puts data reads in 11 and 12).
//!
//! The file is `/sys/kernel/security/ima/binary_runtime_measurements` (template
//! digest SHA-1, 20 bytes) or, on kernels with per-bank lists,
//! `binary_runtime_measurements_sha256` (32 bytes). Each entry, in host byte
//! order (little-endian on every board we ship):
//!
//!     pcr u32 | template digest | name_len u32 | name | data_len u32 | data
//!
//! For the SHA-256 bank the kernel extends the entry's PCR with SHA-256 of `data`,
//! whatever the digest length in the file, and with 32 bytes of 0xFF for a
//! violation, whose digest in the file is all zero. The digest in the file is
//! checked against `data` so a list edited without fixing the digests is
//! refused, but the value extended is computed here, not read.
//!
//! The list keeps growing after a quote. A list copied later is the quoted list
//! plus entries measured since, so the check looks for the prefix whose replay
//! gives the PCR 10 the quote signed; entries after it were measured after the
//! quote and say nothing about the quoted state.

use sha1::Sha1;
use sha2::{Digest, Sha256};

/// The highest PCR index; an entry naming a higher one is not from a TPM 2.0
/// list.
const MAX_PCR: u32 = 23;

/// A list larger than this is not a measurement list of one boot of a device.
pub const MAX_LIST: usize = 64 << 20;
const MAX_FIELD: usize = 1 << 20;

#[derive(Debug)]
pub struct Entry {
    /// The PCR this entry extended.
    pub pcr: u32,
    /// What the kernel extended the PCR with for this entry (SHA-256 bank).
    pub extend: [u8; 32],
    pub name: String,
    pub violation: bool,
    /// The measured file's path, when the template carries one (ima-ng, ima-sig).
    pub path: Option<String>,
}

fn u32le(b: &[u8], at: &mut usize, what: &str) -> Result<u32, String> {
    let s = b.get(*at..*at + 4).ok_or_else(|| format!("entry ends inside {what}"))?;
    *at += 4;
    Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

fn take<'a>(b: &'a [u8], at: &mut usize, n: usize, what: &str) -> Result<&'a [u8], String> {
    let s = b.get(*at..*at + n).ok_or_else(|| format!("entry ends inside {what}"))?;
    *at += n;
    Ok(s)
}

/// The path field of an ima-ng or ima-sig template: the second length-prefixed
/// field, NUL-terminated.
fn template_path(data: &[u8]) -> Option<String> {
    let mut at = 0;
    let l1 = u32le(data, &mut at, "").ok()? as usize;
    take(data, &mut at, l1, "").ok()?;
    let l2 = u32le(data, &mut at, "").ok()? as usize;
    let p = take(data, &mut at, l2, "").ok()?;
    let p = p.strip_suffix(&[0]).unwrap_or(p);
    String::from_utf8(p.to_vec()).ok()
}

fn parse_with(b: &[u8], dlen: usize) -> Result<Vec<Entry>, String> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < b.len() {
        let n = out.len() + 1;
        let ctx = |e: String| format!("IMA list entry {n}: {e}");
        let pcr = u32le(b, &mut at, "pcr").map_err(ctx)?;
        if pcr > MAX_PCR {
            return Err(ctx(format!("PCR {pcr}, out of range")));
        }
        let digest = take(b, &mut at, dlen, "template digest").map_err(ctx)?;
        let nl = u32le(b, &mut at, "name length").map_err(ctx)? as usize;
        if nl == 0 || nl > 255 {
            return Err(ctx(format!("template name of {nl} bytes")));
        }
        let name = take(b, &mut at, nl, "template name").map_err(ctx)?;
        let name = std::str::from_utf8(name)
            .ok()
            .filter(|s| s.bytes().all(|c| c.is_ascii_graphic()))
            .ok_or_else(|| ctx("template name is not printable ASCII".into()))?
            .to_string();
        let dl = u32le(b, &mut at, "data length").map_err(ctx)? as usize;
        if dl > MAX_FIELD {
            return Err(ctx(format!("template data of {dl} bytes")));
        }
        let data = take(b, &mut at, dl, "template data").map_err(ctx)?;
        let violation = digest.iter().all(|&x| x == 0);
        if !violation {
            let ok = match dlen {
                20 => Sha1::digest(data)[..] == *digest,
                _ => Sha256::digest(data)[..] == *digest,
            };
            if !ok {
                return Err(ctx(format!("template digest is not SHA-{} of the template data", if dlen == 20 { 1 } else { 256 })));
            }
        }
        let extend: [u8; 32] = if violation { [0xFF; 32] } else { Sha256::digest(data).into() };
        out.push(Entry { pcr, extend, name, violation, path: template_path(data) });
    }
    Ok(out)
}

/// Parse a binary list. The digest length is not written in the file: the
/// SHA-1 form is tried first, then the SHA-256 form; each checks every
/// digest against its data, so the wrong guess fails rather than misreads.
pub fn parse(b: &[u8]) -> Result<(Vec<Entry>, usize), String> {
    if b.len() > MAX_LIST {
        return Err(format!("IMA list of {} bytes, limit {MAX_LIST}", b.len()));
    }
    if b.is_empty() {
        return Err("IMA list is empty".into());
    }
    match parse_with(b, 20) {
        Ok(v) => Ok((v, 20)),
        Err(e1) => parse_with(b, 32).map(|v| (v, 32)).map_err(|e2| {
            format!("not a binary IMA list with SHA-1 digests ({e1}) nor with SHA-256 digests ({e2})")
        }),
    }
}

/// The values of `pcrs` after each prefix of the list: element k holds them
/// after the first k entries, in the order of `pcrs`, so element 0 is the reset
/// value of each. The kernel appends and extends in one step, so at any moment
/// the PCRs equal the replay of the list as it then stood; entries for PCRs not
/// in `pcrs` move none of them.
pub fn replay(entries: &[Entry], pcrs: &[u32]) -> Vec<Vec<[u8; 32]>> {
    let mut v = Vec::with_capacity(entries.len() + 1);
    let mut cur = vec![[0u8; 32]; pcrs.len()];
    v.push(cur.clone());
    for e in entries {
        if let Some(j) = pcrs.iter().position(|&p| p == e.pcr) {
            let mut h = Sha256::new();
            h.update(cur[j]);
            h.update(e.extend);
            cur[j] = h.finalize().into();
        }
        v.push(cur.clone());
    }
    v
}
