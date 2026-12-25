//! A point typed with a third number, `X,Y,Z`, where a drawing tool asks for a place: the new object's vertices have no
//! Z of their own (a building's elements take theirs from the storey), so the point is not given and the reason is
//! said (docs/adr/9407 decisions 46, 48). A point's Z is Nokta's Kot, a drawn object's is given to it afterwards.

use kentos_geometry_core::tools::point_text::split_rise;

/// Why the third number of `text` is not taken: with `flat`, the points are an edited object's that has no Zs (Sürdür,
/// Biçim değiştir). None for text without a third number, which is read as any typed point.
pub(crate) fn refused(text: &str, flat: bool) -> Option<&'static str> {
    let (pair, _) = split_rise(text)?;
    Some(if pair.starts_with('@') {
        "Göreli girişte Z yazılmaz: noktayı @dX,dY olarak yazın."
    } else if flat {
        "Düzenlenen nesne Z'siz: yazılan Z alınmaz. Noktayı X,Y olarak yazın."
    } else {
        "Burada yeni nesnelerin Z'si yazılmaz (Z'yi katın kotu verir): noktayı X,Y olarak yazın."
    })
}
