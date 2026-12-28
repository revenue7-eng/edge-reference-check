//! Level 3 adapter for check.html: one envelope v2, one reference set.
//!
//! Exports a C ABI so the page needs no generated glue. Inputs are copied into
//! buffers obtained from `erc_alloc`; the result is a numeric code (see `code`).
//! A detail string and the TPM name of the attestation key for the last call are
//! exposed through `erc_detail_ptr/len` and `erc_name_ptr/len`. No state survives
//! between calls except those two.
//!
//! Only envelope v2 (a TPM2_Quote under a restricted attestation key, DDR-004) is
//! accepted. A v1 envelope is signed by a key the device holds in software, so
//! nothing binds its PCR values to a TPM; that is not level 3, and this page does
//! not offer a path for it.

//! A quote may cover PCRs the kernel's IMA extends while the system runs. A reference
//! set gives no value for those; it names them under `pcr.log`, and they are replayed
//! from the device's measurement list (`erc_check_v2_ima`).

#[allow(dead_code)] // the copy keeps fields this adapter does not show
mod ima;

use std::collections::BTreeMap;

use attest_appraise::{
    appraise, authenticate_envelope, reference_from_rim, AkKey, Authenticated, Outcome, PcrSelection, Reason,
    ReferenceSet, TrustEntry,
};
use serde_json::Value;
use sha2::{Digest, Sha256};

static mut DETAIL: Vec<u8> = Vec::new();
static mut NAME: Vec<u8> = Vec::new();

fn set_detail(s: &str) {
    unsafe { DETAIL = s.as_bytes().to_vec(); }
}

fn set_name(b: &[u8]) {
    unsafe { NAME = b.to_vec(); }
}

#[no_mangle]
pub extern "C" fn erc_alloc(len: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(len.max(1));
    let p = v.as_mut_ptr();
    core::mem::forget(v);
    p
}

#[no_mangle]
pub unsafe extern "C" fn erc_free(ptr: *mut u8, len: usize) {
    drop(Vec::from_raw_parts(ptr, 0, len.max(1)));
}

#[no_mangle]
pub extern "C" fn erc_detail_ptr() -> *const u8 {
    unsafe { core::ptr::addr_of!(DETAIL).as_ref().unwrap().as_ptr() }
}

#[no_mangle]
pub extern "C" fn erc_detail_len() -> usize {
    unsafe { core::ptr::addr_of!(DETAIL).as_ref().unwrap().len() }
}

/// TPM name of the attestation key (34 bytes: sha256 alg id, SHA-256 of
/// TPMT_PUBLIC), empty when the key was not accepted as an AK.
#[no_mangle]
pub extern "C" fn erc_name_ptr() -> *const u8 {
    unsafe { core::ptr::addr_of!(NAME).as_ref().unwrap().as_ptr() }
}

#[no_mangle]
pub extern "C" fn erc_name_len() -> usize {
    unsafe { core::ptr::addr_of!(NAME).as_ref().unwrap().len() }
}

unsafe fn slice<'a>(p: *const u8, n: usize) -> &'a [u8] {
    if n == 0 { &[] } else { core::slice::from_raw_parts(p, n) }
}

fn code(r: Reason) -> u32 {
    match r {
        Reason::Accepted => 0,
        Reason::SignatureFail => 1,
        Reason::UnknownDevice => 2,
        Reason::Malformed => 3,
        Reason::EvidenceBindingFail => 4,
        Reason::UnrecognizedState => 5,
        Reason::EvidenceUnparseable => 6,
        Reason::EvidenceMissing(_) => 7,
        Reason::EvidenceUnrecognized(_) => 8,
        Reason::QuoteBindingFail => 9,
        // Never produced by this crate's check; kept distinct so a change upstream is visible.
        Reason::Stale => 90,
        Reason::PersistFail => 91,
    }
}

type Values = BTreeMap<u32, [u8; 32]>;

/// The value sets of `pcr.values`, one per boot slot and combination of listed values,
/// each with the slot's name. `reference_from_rim` has accepted the document before
/// this is called, so an unexpected shape here gives an empty result, never a panic.
fn static_sets(pcr: &Value) -> Vec<(String, Values)> {
    fn hex32(v: &Value) -> Option<[u8; 32]> {
        let s = v.as_str().filter(|s| s.len() == 64 && s.is_ascii())?;
        let mut out = [0u8; 32];
        for (i, o) in out.iter_mut().enumerate() {
            *o = u8::from_str_radix(&s[2 * i..2 * i + 2], 16).ok()?;
        }
        Some(out)
    }
    let Some(values) = pcr.get("values").and_then(Value::as_object) else { return Vec::new() };
    let slots: Vec<String> = values
        .values()
        .find_map(Value::as_object)
        .map(|m| m.keys().cloned().collect())
        .unwrap_or_else(|| vec![String::new()]);
    let mut out = Vec::new();
    for slot in slots {
        let mut sets = vec![Values::new()];
        for (k, v) in values {
            let Ok(i) = k.parse::<u32>() else { return Vec::new() };
            let col: Vec<[u8; 32]> = match v {
                Value::Array(a) => a.iter().filter_map(hex32).collect(),
                Value::Object(m) => m.get(&slot).and_then(hex32).into_iter().collect(),
                _ => Vec::new(),
            };
            sets = sets
                .iter()
                .flat_map(|s| {
                    col.iter().map(move |d| {
                        let mut s = s.clone();
                        s.insert(i, *d);
                        s
                    })
                })
                .collect();
        }
        out.extend(sets.into_iter().map(|s| (slot.clone(), s)));
    }
    out
}

fn list(v: &[u32]) -> String {
    v.iter().map(u32::to_string).collect::<Vec<_>>().join(", ")
}

/// The state check for a quote that covers PCRs beyond the reference set's values.
/// Returns None when it does not, and the plain check applies.
fn check_logged(auth: &Authenticated, rim: &str, ima: &[u8]) -> Option<u32> {
    let doc: Value = serde_json::from_str(rim).ok()?;
    let pcr = doc.get("pcr")?;
    let sets = static_sets(pcr);
    let known: Vec<u32> = sets.first()?.1.keys().copied().collect();
    let sel = auth.pcr_selection();
    let mask = &sel[2..];
    let quoted: Vec<u32> = (0..24).filter(|i| mask[(i / 8) as usize] >> (i % 8) & 1 == 1).collect();
    let extra: Vec<u32> = quoted.iter().copied().filter(|i| !known.contains(i)).collect();
    let logged: Vec<u32> = pcr
        .get("log")
        .and_then(|l| l.get("pcrs"))
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_u64).map(|i| i as u32).collect())
        .unwrap_or_default();
    // A quote that leaves them out would match while showing nothing of what
    // was measured after boot.
    let left_out: Vec<u32> = logged.iter().copied().filter(|i| !quoted.contains(i)).collect();
    if !left_out.is_empty() {
        set_detail(&format!("the quote leaves out PCR {}, which the reference set names as extended after boot", list(&left_out)));
        return Some(5);
    }
    if extra.is_empty() || known.iter().any(|i| !quoted.contains(i)) {
        if !ima.is_empty() {
            set_detail("the quote covers no PCR that a measurement list could explain");
            return Some(5);
        }
        return None;
    }
    if extra.iter().any(|i| !logged.contains(i)) {
        set_detail(&format!("the quote covers PCR {}, which the reference set neither gives a value for nor names as logged", list(&extra)));
        return Some(5);
    }
    if ima.is_empty() {
        set_detail(&format!("PCR {}", list(&extra)));
        return Some(10);
    }
    let entries = match ima::parse(ima) {
        Ok((e, _)) => e,
        Err(e) => { set_detail(&e); return Some(104); }
    };
    if let Some(e) = entries.iter().find(|e| known.contains(&e.pcr)) {
        set_detail(&format!("the list extends PCR {}, for which the reference set gives a fixed value", e.pcr));
        return Some(104);
    }
    for (k, vals) in ima::replay(&entries, &extra).iter().enumerate() {
        for (slot, set) in &sets {
            let mut all = set.clone();
            all.extend(extra.iter().copied().zip(vals.iter().copied()));
            let mut h = Sha256::new();
            all.values().for_each(|v| h.update(v));
            let composite: [u8; 32] = h.finalize().into();
            if &composite == auth.pcr_hash() {
                // The verdict stays the publisher's crate's, over the set this replay gives.
                let v = appraise(auth, &ReferenceSet::new(PcrSelection::from_canonical(sel), vec![composite]));
                let slot = if slot.is_empty() { String::new() } else { format!("slot {slot}; ") };
                set_detail(&format!(
                    "{slot}PCR {} are the measurement list replayed through entry {k} of {}{}",
                    list(&extra),
                    entries.len(),
                    if k < entries.len() { "; later entries were measured after the quote" } else { "" }
                ));
                return Some(code(v.reason));
            }
        }
    }
    set_detail(&format!(
        "no part of the measurement list, together with a reference value set, gives the quoted composite: PCR {} are not the reference's, or the list is of another boot or changed",
        list(&known)
    ));
    Some(5)
}

/// Codes 100 and above: the inputs could not be turned into a check at all.
///   101  RIM is not UTF-8
///   102  RIM could not be read as a reference set (detail has the reason)
///   103  the key is not a TPM2B_PUBLIC of an attestation key (detail has the reason)
///   104  the measurement list could not be used (detail has the reason)
/// Code 10: the quote covers PCRs the reference set names as logged, and no
/// measurement list was given (detail names the PCRs).
#[no_mangle]
pub unsafe extern "C" fn erc_check_v2_ima(
    msg_p: *const u8, msg_n: usize,
    att_p: *const u8, att_n: usize,
    sig_p: *const u8, sig_n: usize,
    ev_p: *const u8, ev_n: usize,
    ak_p: *const u8, ak_n: usize,
    rim_p: *const u8, rim_n: usize,
    ima_p: *const u8, ima_n: usize,
) -> u32 {
    set_detail("");
    set_name(&[]);
    // Same order as the steps on the page: reference set, then key, then envelope.
    let rim = match core::str::from_utf8(slice(rim_p, rim_n)) {
        Ok(s) => s,
        Err(e) => { set_detail(&format!("RIM: {e}")); return 101; }
    };
    let refs = match reference_from_rim(rim) {
        Ok(r) => r,
        Err(e) => { set_detail(&e); return 102; }
    };
    let ak = match AkKey::from_tpm2b_public(slice(ak_p, ak_n)) {
        Ok(k) => k,
        Err(e) => { set_detail(&e); return 103; }
    };
    set_name(ak.name());
    let entry = TrustEntry::Ak(ak);
    let v = match authenticate_envelope(slice(msg_p, msg_n), Some(slice(att_p, att_n)), slice(sig_p, sig_n),
                                        slice(ev_p, ev_n), |_| Some(entry)) {
        Ok(auth) => match check_logged(&auth, rim, slice(ima_p, ima_n)) {
            Some(c) => return c,
            None => appraise(&auth, &refs),
        },
        Err(e) => { set_detail(&e.detail); return code(e.reason.into()); }
    };
    set_detail(&format!("{:?}", v.reason));
    debug_assert_eq!(v.outcome == Outcome::Accept, v.reason == Reason::Accepted);
    code(v.reason)
}

/// `erc_check_v2_ima` without a measurement list.
#[no_mangle]
pub unsafe extern "C" fn erc_check_v2(
    msg_p: *const u8, msg_n: usize,
    att_p: *const u8, att_n: usize,
    sig_p: *const u8, sig_n: usize,
    ev_p: *const u8, ev_n: usize,
    ak_p: *const u8, ak_n: usize,
    rim_p: *const u8, rim_n: usize,
) -> u32 {
    erc_check_v2_ima(msg_p, msg_n, att_p, att_n, sig_p, sig_n, ev_p, ev_n, ak_p, ak_n, rim_p, rim_n, core::ptr::null(), 0)
}
