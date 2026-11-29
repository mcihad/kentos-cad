//! Bytes and text as files write them (plan/bakim.md BK-52): XML's escaping ([`xml`]) and base64 ([`base64`]), one
//! rule each for every writer. No dependency: every crate that writes a file may stand on it.
#![forbid(unsafe_code)]

pub mod base64;
pub mod xml;
