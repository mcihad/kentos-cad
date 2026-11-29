//! The gallery's sample schemas, records and materials (gallery.rs re-exports it).

use super::*;

/// Örnek yapı envanterinin alanları: kentos-ui'nin bütün alan türleri.
pub(super) fn building_schema() -> Vec<Field> {
    vec![
        Field::text("Ad")
            .required()
            .description("Yapının tabelada ve ruhsatta geçen adı."),
        Field::choice("Kullanım", ["Konut", "Ticaret", "Karma", "Kamu", "Sanayi"])
            .description("İmar planındaki kullanım kararı."),
        Field::integer("Kat")
            .between(1, 120)
            .description("Zemin üstü kat sayısı."),
        Field::real("Yükseklik", 1)
            .unit("m")
            .description("Zeminden en üst noktaya yükseklik."),
        Field::boolean("Asansör"),
        Field::range("Doluluk", 0.0, 100.0, 5.0)
            .unit("%")
            .description("Kullanılan bağımsız bölümlerin oranı."),
        Field::date("Ruhsat").description("Yapı ruhsatının verildiği tarih."),
        Field::time("Açılış").description("Ziyaretçilere açıldığı saat."),
        Field::datetime("Son denetim").description("Son yapı denetiminin tarihi ve saati."),
        Field::object("Şehir", sample::CITIES).description("Yapının bulunduğu il."),
        Field::text("Ada/parsel")
            .read_only()
            .description("Tapu kaydındaki ada ve parsel; kadastrodan gelir."),
        Field::text("Not").multiline(),
    ]
}

/// Örnek yapı kayıtları. Şehir başvuruları Şehirler katmanının
/// numaralarıdır (1 İstanbul, 2 Ankara, 3 İzmir, 4 Bursa, 5 Antalya).
pub(super) fn building_records() -> Vec<Vec<Value>> {
    let date = |day, month, year| Date::new(year, month, day).map_or(Value::Null, Value::Date);
    let time = |hour, minute| Time::new(hour, minute, 0).map_or(Value::Null, Value::Time);
    let moment = |day, month, year, hour, minute| match (
        Date::new(year, month, day),
        Time::new(hour, minute, 0),
    ) {
        (Some(date), Some(time)) => Value::DateTime(DateTime::new(date, time)),
        _ => Value::Null,
    };
    let city = |id| Value::Object(ObjectId(id));

    vec![
        vec![
            "Kuleli İş Merkezi".into(),
            "Karma".into(),
            Value::Integer(24),
            Value::Real(96.5),
            true.into(),
            Value::Real(85.0),
            date(12, 3, 2019),
            time(8, 30),
            moment(18, 9, 2026, 14, 30),
            city(1),
            "1204/7".into(),
            "Zemin katta ticari birimler var.\nÇatıda güneş panelleri kurulu.".into(),
        ],
        vec![
            "Çınar Konutları".into(),
            "Konut".into(),
            Value::Integer(12),
            Value::Real(38.4),
            true.into(),
            Value::Real(95.0),
            date(4, 11, 2021),
            Value::Null,
            moment(2, 9, 2026, 10, 0),
            city(2),
            "845/3".into(),
        ],
        vec![
            "Liman Deposu".into(),
            "Sanayi".into(),
            Value::Integer(2),
            Value::Real(11.0),
            false.into(),
            Value::Real(60.0),
            date(21, 6, 2012),
            time(7, 0),
            Value::Null,
            city(3),
            "77/12".into(),
        ],
        vec![
            "Kent Kütüphanesi".into(),
            "Kamu".into(),
            Value::Integer(4),
            Value::Real(18.2),
            true.into(),
            Value::Real(70.0),
            date(15, 1, 2016),
            time(9, 0),
            moment(20, 8, 2026, 16, 45),
            city(4),
            "310/1".into(),
        ],
        vec![
            "Sahil Çarşısı".into(),
            "Ticaret".into(),
            Value::Integer(3),
            Value::Real(12.5),
            false.into(),
            Value::Null,
            date(30, 5, 2018),
            time(10, 0),
            Value::Null,
            city(5),
            "56/9".into(),
        ],
        vec![
            "Kule Rezidans".into(),
            "Konut".into(),
            Value::Integer(38),
            Value::Real(131.0),
            true.into(),
            Value::Real(80.0),
            date(8, 8, 2023),
            Value::Null,
            moment(11, 9, 2026, 11, 20),
            city(1),
            "1204/8".into(),
        ],
    ]
}

/// Çoklu seçim örneğinin alanları: 3B şehir modelinde bir yapı.
pub(super) fn model_schema() -> Vec<Field> {
    vec![
        Field::text("Ad").required(),
        Field::choice("Kullanım", ["Konut", "Ticari", "Karma", "Kamu"]),
        Field::integer("Kat sayısı")
            .between(1, 80)
            .description("Zemin üstündeki kat sayısı; bodrumlar sayılmaz."),
        Field::real("Kat yüksekliği", 2)
            .unit("m")
            .description("Döşemeden döşemeye ortalama yükseklik."),
        Field::choice("Çatı", ["Düz", "Beşik", "Kırma", "Tonoz"]),
        Field::real("Taban kotu", 2)
            .unit("m")
            .description("Yapının oturduğu zeminin deniz seviyesinden yüksekliği."),
        Field::range("Hasar olasılığı", 0.0, 100.0, 5.0)
            .unit("%")
            .description("Senaryo depreminde ağır hasar görme olasılığı (simülasyon sonucu)."),
        Field::boolean("Tahliye noktası")
            .description("Afet anında toplanma alanı olarak kullanılabilir mi."),
        Field::date("Son denetim"),
    ]
}

/// Çoklu seçim örneğinin değerleri: ilk yapınınkiler; farklı olanlar
/// inceleyicide “Çeşitli” yazar.
pub(super) fn model_values() -> Vec<Value> {
    vec![
        Value::from("Kule A"),
        Value::from("Konut"),
        Value::Integer(12),
        Value::Real(3.2),
        Value::from("Düz"),
        Value::Real(42.35),
        Value::Real(35.0),
        Value::Bool(true),
        Date::new(2026, 6, 14).map_or(Value::Null, Value::Date),
    ]
}

/// Malzeme tarayıcısı örneğinin kitaplığı: kentin yapı ve peyzaj
/// malzemeleri; boyut desenin bir tekrarının gerçek ölçüsüdür.
pub(super) fn sample_materials() -> Vec<Material> {
    let rgb = iced::Color::from_rgb8;
    let item =
        |id: &str, name: &str, category: &str, look: Look| Material::new(id, name, category, look);

    vec![
        item(
            "tugla-kirmizi",
            "Kırmızı tuğla",
            "Tuğla",
            Look::new(rgb(0xa4, 0x55, 0x3f))
                .roughness(0.85)
                .pattern(Pattern::Brick)
                .accent(rgb(0xcf, 0xc6, 0xb6)),
        )
        .size(0.25, 0.075)
        .source(Source::Library)
        .tags(["cephe", "dış duvar", "örgü"]),
        item(
            "tugla-sari",
            "Sarı tuğla",
            "Tuğla",
            Look::new(rgb(0xc9, 0xa4, 0x6a))
                .roughness(0.8)
                .pattern(Pattern::Brick)
                .accent(rgb(0xe6, 0xdf, 0xd0)),
        )
        .size(0.25, 0.075)
        .source(Source::Cloud)
        .tags(["cephe", "restorasyon"]),
        item(
            "klinker",
            "Klinker",
            "Tuğla",
            Look::new(rgb(0x6e, 0x3b, 0x2e))
                .roughness(0.55)
                .pattern(Pattern::Brick)
                .accent(rgb(0x3a, 0x34, 0x30)),
        )
        .size(0.24, 0.071)
        .source(Source::Cloud)
        .tags(["cephe", "kaplama"]),
        item(
            "brut-beton",
            "Brüt beton",
            "Beton",
            Look::new(rgb(0x9a, 0x9a, 0x94))
                .roughness(0.9)
                .pattern(Pattern::Speckle),
        )
        .size(1.0, 1.0)
        .source(Source::Library)
        .tags(["taşıyıcı", "perde"]),
        item(
            "cilali-beton",
            "Cilalı beton",
            "Beton",
            Look::new(rgb(0xb9, 0xb8, 0xb2))
                .roughness(0.3)
                .pattern(Pattern::Speckle),
        )
        .size(1.0, 1.0)
        .source(Source::Project)
        .tags(["zemin", "iç mekân"]),
        item(
            "prekast",
            "Prekast panel",
            "Beton",
            Look::new(rgb(0xc8, 0xc5, 0xbd))
                .roughness(0.75)
                .pattern(Pattern::Tile)
                .accent(rgb(0x8e, 0x8b, 0x84)),
        )
        .size(2.4, 1.2)
        .source(Source::Cloud)
        .tags(["cephe", "endüstriyel"]),
        item(
            "ankara-tasi",
            "Ankara taşı",
            "Taş",
            Look::new(rgb(0xc2, 0x8f, 0x6a))
                .roughness(0.9)
                .pattern(Pattern::Stone)
                .accent(rgb(0x8a, 0x6a, 0x52)),
        )
        .size(0.6, 0.6)
        .source(Source::Library)
        .tags(["andezit", "cephe", "tarihî"]),
        item(
            "bazalt",
            "Bazalt",
            "Taş",
            Look::new(rgb(0x4a, 0x4b, 0x4d))
                .roughness(0.7)
                .pattern(Pattern::Stone)
                .accent(rgb(0x2b, 0x2c, 0x2e)),
        )
        .size(0.5, 0.5)
        .source(Source::Library)
        .tags(["kaldırım", "bordür"]),
        item(
            "mermer",
            "Beyaz mermer",
            "Taş",
            Look::new(rgb(0xe8, 0xe4, 0xdc)).roughness(0.15),
        )
        .size(0.6, 0.6)
        .source(Source::Cloud)
        .tags(["zemin", "Marmara"]),
        item(
            "granit",
            "Gri granit",
            "Taş",
            Look::new(rgb(0x8f, 0x8f, 0x8f))
                .roughness(0.35)
                .pattern(Pattern::Speckle)
                .accent(rgb(0x2f, 0x2f, 0x30)),
        )
        .size(0.6, 0.3)
        .source(Source::Library)
        .tags(["basamak", "kaplama"]),
        item(
            "mese-parke",
            "Meşe parke",
            "Ahşap",
            Look::new(rgb(0xa8, 0x7a, 0x4f))
                .roughness(0.55)
                .pattern(Pattern::Planks)
                .accent(rgb(0x7a, 0x52, 0x31)),
        )
        .size(0.12, 1.2)
        .source(Source::Library)
        .tags(["zemin", "iç mekân"]),
        item(
            "ceviz",
            "Ceviz kaplama",
            "Ahşap",
            Look::new(rgb(0x6b, 0x4a, 0x32))
                .roughness(0.45)
                .pattern(Pattern::Planks)
                .accent(rgb(0x45, 0x2e, 0x1e)),
        )
        .size(0.2, 2.4)
        .source(Source::Cloud)
        .tags(["mobilya", "kapı"]),
        item(
            "cam-lambri",
            "Çam lambri",
            "Ahşap",
            Look::new(rgb(0xd2, 0xa7, 0x6e))
                .roughness(0.7)
                .pattern(Pattern::Planks)
                .accent(rgb(0xa9, 0x7b, 0x48)),
        )
        .size(0.09, 2.0)
        .source(Source::Project)
        .tags(["tavan", "duvar"]),
        item(
            "paslanmaz",
            "Paslanmaz çelik",
            "Metal",
            Look::new(rgb(0xb8, 0xbc, 0xc0))
                .roughness(0.3)
                .metallic(1.0)
                .pattern(Pattern::Brushed),
        )
        .size(1.0, 1.0)
        .source(Source::Library)
        .tags(["korkuluk", "kaplama"]),
        item(
            "aluminyum",
            "Eloksal alüminyum",
            "Metal",
            Look::new(rgb(0xcf, 0xd3, 0xd6))
                .roughness(0.22)
                .metallic(0.9),
        )
        .size(1.0, 1.0)
        .source(Source::Cloud)
        .tags(["doğrama", "giydirme cephe"]),
        item(
            "bakir",
            "Bakır",
            "Metal",
            Look::new(rgb(0xb8, 0x73, 0x33))
                .roughness(0.28)
                .metallic(1.0),
        )
        .size(1.0, 1.0)
        .source(Source::Cloud)
        .tags(["çatı", "kubbe"]),
        item(
            "kortenel",
            "Kortenel çelik",
            "Metal",
            Look::new(rgb(0x8a, 0x4b, 0x2a))
                .roughness(0.85)
                .metallic(0.55)
                .pattern(Pattern::Speckle)
                .accent(rgb(0x5a, 0x2c, 0x18)),
        )
        .size(1.0, 1.0)
        .source(Source::Project)
        .tags(["peyzaj", "heykel"]),
        item(
            "seffaf-cam",
            "Şeffaf cam",
            "Cam",
            Look::new(rgb(0xcf, 0xe6, 0xee))
                .roughness(0.04)
                .pattern(Pattern::Glass),
        )
        .size(1.2, 2.4)
        .source(Source::Library)
        .tags(["pencere", "cephe"]),
        item(
            "fume-cam",
            "Füme cam",
            "Cam",
            Look::new(rgb(0x5f, 0x6b, 0x70))
                .roughness(0.05)
                .pattern(Pattern::Glass),
        )
        .size(1.2, 2.4)
        .source(Source::Cloud)
        .tags(["giydirme cephe", "güneş kontrol"]),
        item(
            "kiremit",
            "Marsilya kiremidi",
            "Çatı",
            Look::new(rgb(0xb5, 0x53, 0x2f))
                .roughness(0.75)
                .pattern(Pattern::Shingle)
                .accent(rgb(0x7d, 0x35, 0x1c)),
        )
        .size(0.34, 0.24)
        .source(Source::Library)
        .tags(["kırma çatı", "beşik çatı"]),
        item(
            "arduaz",
            "Arduaz",
            "Çatı",
            Look::new(rgb(0x4b, 0x55, 0x60))
                .roughness(0.6)
                .pattern(Pattern::Shingle)
                .accent(rgb(0x2d, 0x33, 0x3a)),
        )
        .size(0.3, 0.2)
        .source(Source::Cloud)
        .tags(["kayrak", "çatı"]),
        item(
            "asfalt",
            "Asfalt",
            "Zemin",
            Look::new(rgb(0x3b, 0x3d, 0x40))
                .roughness(0.95)
                .pattern(Pattern::Speckle)
                .accent(rgb(0x6c, 0x6d, 0x70)),
        )
        .size(2.0, 2.0)
        .source(Source::Library)
        .tags(["yol", "otopark"]),
        item(
            "parke-tasi",
            "Kilitli parke taşı",
            "Zemin",
            Look::new(rgb(0x8d, 0x8a, 0x85))
                .roughness(0.85)
                .pattern(Pattern::Brick)
                .accent(rgb(0x5d, 0x5a, 0x55)),
        )
        .size(0.2, 0.1)
        .source(Source::Library)
        .tags(["kaldırım", "meydan"]),
        item(
            "cim",
            "Çim",
            "Peyzaj",
            Look::new(rgb(0x5d, 0x8f, 0x3a))
                .roughness(0.9)
                .pattern(Pattern::Grass)
                .accent(rgb(0x8f, 0xb9, 0x4f)),
        )
        .size(1.0, 1.0)
        .source(Source::Library)
        .tags(["park", "bahçe"]),
        item(
            "cakil",
            "Çakıl",
            "Peyzaj",
            Look::new(rgb(0xa5, 0x9f, 0x92))
                .roughness(0.85)
                .pattern(Pattern::Gravel)
                .accent(rgb(0x6f, 0x69, 0x5d)),
        )
        .size(1.0, 1.0)
        .source(Source::Project)
        .tags(["yürüyüş yolu"]),
        item(
            "su",
            "Su yüzeyi",
            "Peyzaj",
            Look::new(rgb(0x2f, 0x6f, 0x8f))
                .roughness(0.06)
                .pattern(Pattern::Water),
        )
        .size(2.0, 2.0)
        .source(Source::Library)
        .tags(["havuz", "dere", "taşkın"]),
    ]
}
