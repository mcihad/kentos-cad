//! Bytes and text as files write them (plan/bakim.md BK-52): XML's escaping ([`xml`]) and base64 ([`base64`]), one
//! rule each for every writer; and a reader's refusal by its kind ([`fault`], BK-54). No dependency: every crate that
//! writes or reads a file may stand on it.
#![forbid(unsafe_code)]

pub mod base64;
pub mod fault;
pub mod xml;
