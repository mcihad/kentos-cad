//! Öznitelik veri modeli: türlü değerler ve alanlar.
//!
//! - [`Value`]: tek bir öznitelik değeri (metin, sayı, evet/hayır, tarih,
//!   saat, nesne başvurusu ya da boş).
//! - [`Field`]: bir öznitelik sütunu; türü ([`FieldKind`]), birimi ve
//!   kısıtlarıyla (kodlu değer, aralık).
//! - [`Date`], [`Time`], [`DateTime`]: harici bağımlılık olmadan takvim hesabı.
//!
//! Metinler Türkçe kurallarıyla karşılaştırılır ([`text`]): arama büyük/küçük
//! harf ve Türkçe harf duyarsızdır, sıralama Türk alfabesine göredir. Sayılar
//! Türkçe yazılır ([`number`]): 15.840.900 ve 1.234,5.
//!
//! Bu modül arayüzden bağımsızdır.

pub mod field;
pub mod number;
pub mod text;
pub mod time;
pub mod value;

pub use field::{Field, FieldKind};
pub use time::{Date, DateTime, Time};
pub use value::{ObjectId, Value};
