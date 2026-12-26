//! Girdiler sayfası: birimli sayı, vektör ve açı girişleri, renk seçici
//! ve temel kontroller.

use iced::widget::{Column, column, container, row, space, text};
use iced::{Center, Element, Fill};

use kentos_ui::attribute::number::real;
use kentos_ui::icon::{Icon, Tone, icon};
use kentos_ui::label;
use kentos_ui::style;
use kentos_ui::theme::typography;
use kentos_ui::widget::color::{self, ColorPicker};
use kentos_ui::widget::number::{self, Dial, units};
use kentos_ui::widget::property_grid::value;
use kentos_ui::widget::range::histogram;
use kentos_ui::widget::{
    Cell, ChipInput, Choice, Form, InputField, NumberInput, PropertySheet, RadioGroup, RangeSlider,
    Segmented, Select, Switch,
};

use super::{entry, pressed};
use crate::app::Showcase;
use crate::gallery::{Demo, ROOM_AREAS};
use crate::message::Message;

/// Alan aralığı örneğinin sınırları (m²) ve histogramın aralık sayısı.
const AREAS: std::ops::RangeInclusive<f64> = 0.0..=48.0;
const AREA_BINS: usize = 24;

/// Form satırlarındaki etiket sütunu (12 piksellik gövde metnine göre).
const LABEL: f32 = 96.0;

impl Showcase {
    pub(super) fn inputs_page(&self) -> Vec<Element<'_, Message>> {
        let gallery = &self.gallery;
        let theme = self.theme();

        let numbers = column![
            field(
                "Genişlik",
                NumberInput::new(gallery.length, |value| Message::Gallery(Demo::Length(
                    value
                )))
                .label("G")
                .units(units::LENGTH)
                .range(0.0..=10_000.0)
                .step(0.1),
                format!("{} m", real(gallery.length, 3)),
            ),
            field(
                "Kalınlık",
                NumberInput::new(gallery.thickness, |value| {
                    Message::Gallery(Demo::Thickness(value))
                })
                .label("T")
                .units(units::MILLIMETRE)
                .range(0.0..=1.0)
                .step(0.5),
                format!("{} m", real(gallery.thickness, 4)),
            ),
            field(
                "Ölçek",
                NumberInput::new(gallery.scale, |value| Message::Gallery(Demo::Scale(value)))
                    .units(units::PERCENT)
                    .range(1.0..=400.0)
                    .step(1.0),
                format!("{} kat", real(gallery.scale / 100.0, 2)),
            ),
            label::caption(
                "Deneyin: 1 m + 20 cm · (3+4)/2 · 250mm · 1,5 km. Etiketi sürükleyin; Shift \
                 ince, Ctrl kaba ayar.",
            ),
        ]
        .spacing(8)
        .max_width(typography::scaled(520.0));

        let position = column![
            number::vector(
                gallery.position,
                |value| Message::Gallery(Demo::Position(value)),
                units::LENGTH,
                0.01,
                &theme,
            ),
            label::caption("Eksen harfleri sürüklenir; her bileşen ayrı ayrı ifade kabul eder."),
        ]
        .spacing(8)
        .max_width(typography::scaled(620.0));

        let angles = row![
            column![
                label::caption("Döndürme (CAD: 0° doğu, saat yönünün tersine)"),
                number::angle(gallery.rotation, |value| {
                    Message::Gallery(Demo::Rotation(value))
                })
                .width(typography::scaled(220.0)),
            ]
            .spacing(6),
            column![
                label::caption("Yön açısı (pusula: 0° kuzey, saat yönünde)"),
                row![
                    Dial::new(gallery.bearing, |value| Message::Gallery(Demo::Bearing(
                        value
                    )))
                    .bearing()
                    .size(40.0),
                    NumberInput::new(gallery.bearing, |value| {
                        Message::Gallery(Demo::Bearing(value.rem_euclid(360.0)))
                    })
                    .label("Y")
                    .units(units::ANGLE)
                    .step(1.0)
                    .width(typography::scaled(150.0)),
                ]
                .spacing(8)
                .align_y(Center),
            ]
            .spacing(6),
        ]
        .spacing(32);

        let recent = [0x8fbf4f, 0xd98c5f, 0x5b626b].map(|value| {
            iced::Color::from_rgb8((value >> 16) as u8, (value >> 8) as u8, value as u8)
        });

        let colors = column![
            field(
                "Çizgi",
                ColorPicker::new(gallery.stroke, |color| Message::Gallery(Demo::Stroke(
                    color
                )))
                .recent(recent),
                color::to_hex(gallery.stroke),
            ),
            field(
                "Dolgu",
                ColorPicker::new(gallery.fill, |color| Message::Gallery(Demo::Fill(color))).alpha(),
                color::to_hex(gallery.fill),
            ),
            row![
                space::horizontal().width(typography::scaled(LABEL)),
                sample(gallery.stroke, gallery.fill),
            ]
            .spacing(12),
        ]
        .spacing(8)
        .max_width(typography::scaled(520.0));

        let demo = |message| Message::Gallery(message);

        let switches = row![
            Switch::new(gallery.switches[0], move |on| demo(Demo::Switched(0, on)))
                .label("Nesne yakalama"),
            Switch::new(gallery.switches[1], move |on| demo(Demo::Switched(1, on))).label("Izgara"),
            Switch::<Message>::disabled(true).label("Salt okunur katman"),
        ]
        .spacing(28)
        .align_y(Center);

        let radios = row![
            RadioGroup::new(gallery.method, move |method| demo(Demo::Method(method)))
                .option(0, "Pencere", "Tamamen içinde kalan öğeler seçilir.")
                .option(1, "Kesişen", "Pencereye değen öğeler de seçilir.")
                .disabled(2, "Çokgenle (bu katmanda yok)"),
            RadioGroup::new(gallery.unit_system, move |system| demo(Demo::UnitSystem(
                system
            )))
            .option(0, "Metrik", "")
            .option(1, "İmparatorluk", "")
            .horizontal(),
        ]
        .spacing(48);

        // Mahal alanlarının dağılımı; seçili aralıktaki mahaller sayılır.
        let (low, high) = gallery.areas;
        let inside = ROOM_AREAS
            .iter()
            .filter(|value| **value >= low && **value <= high)
            .count();

        let range = column![
            RangeSlider::new(AREAS, gallery.areas, move |range| {
                demo(Demo::Areas(range))
            })
            .step(0.5)
            .histogram(&histogram(ROOM_AREAS, AREAS, AREA_BINS)),
            row![
                label::mono_caption(format!("{} m²", real(low, 1))),
                space::horizontal(),
                label::caption(format!("{inside} / {} mahal bu aralıkta", ROOM_AREAS.len())),
                space::horizontal(),
                label::mono_caption(format!("{} m²", real(high, 1))),
            ],
        ]
        .spacing(6)
        .max_width(typography::scaled(560.0));

        let tags = column![
            ChipInput::new(&gallery.tags, move |tags| demo(Demo::Tags(tags)))
                .suggestions(["konut", "ruhsat", "uygulama", "tadilat", "rölöve"])
                .placeholder("Etiket yazın"),
            label::caption(
                "Enter ya da virgül ekler; boş alanda Backspace son etiketi siler; Tab öneriyi \
                 tamamlar."
            ),
        ]
        .spacing(6)
        .max_width(typography::scaled(560.0));

        let name_error = gallery
            .sheet_name
            .trim()
            .is_empty()
            .then_some("Pafta adı boş olamaz.");

        let form = Form::new()
            .section("Pafta")
            .field(
                "Ad",
                InputField::new("Pafta adı", &gallery.sheet_name)
                    .on_input(move |name| demo(Demo::SheetName(name)))
                    .invalid(name_error.is_some()),
            )
            .required()
            .help("Antet kutusunda ve sekmede görünür.")
            .warning(
                (gallery.sheet_name.chars().count() > 40)
                    .then_some("Uzun ad antet kutusunda kısaltılır."),
            )
            .error(name_error)
            .field(
                "Kâğıt",
                RadioGroup::new(gallery.paper, move |paper| demo(Demo::Paper(paper)))
                    .option(0, "A4", "")
                    .option(1, "A3", "")
                    .option(2, "A1", "")
                    .horizontal(),
            )
            .section("Yerleşim")
            .field(
                "Dönüklük",
                NumberInput::new(gallery.sheet_rotation, move |value| {
                    demo(Demo::SheetRotation(value))
                })
                .units(units::ANGLE)
                .range(-180.0..=180.0)
                .step(1.0)
                .width(typography::scaled(200.0)),
            )
            .help("Derece, dakika ve saniye de yazılabilir: 12°30'00\"")
            .section("Seçenekler")
            .row(
                Switch::new(gallery.title_block, move |on| demo(Demo::TitleBlock(on)))
                    .label("Antet kutusunu göster"),
            )
            .field(
                "Etiketler",
                ChipInput::new(&gallery.tags, move |tags| demo(Demo::Tags(tags)))
                    .placeholder("Etiket yazın"),
            );

        vec![
            entry(
                "Metin alanı",
                "kentos_ui::widget::InputField",
                "Metin girişi, önündeki ikon ya da kısa etiket, arkasındaki birim, temizleme \
                 ve eylem düğmeleri tek çerçevede. Çerçeve bütün alanın durumunu gösterir: \
                 üzerine gelince belirgin çizgi, odakta vurgu çizgisi, geçersiz \
                 değerde kırmızı. Boş bir yerine tıklamak girişi odaklar. Yükseklik ortak \
                 ölçüdendir: yanındaki seçim kutusu, sayı girişi ve parçalı seçimle aynı \
                 boydadır. Hücre türü, özellik ızgarasında hücreyi çizgiden çizgiye doldurur; \
                 durumlarını hücre çizer.",
                self.text_fields(),
                Some(
                    "InputField::new(\"Katman ara\", &self.search)\n    \
                         .on_input(Message::SearchChanged)\n    \
                         .icon(Icon::Search)\n    \
                         .clear(Message::SearchChanged(String::new()))\n\n\
                     InputField::new(\"\", &self.x)\n    \
                         .on_input(Message::XTyped)\n    \
                         .prefix(\"X\", Some(number::axis_color(0, &theme)))\n    \
                         .suffix(\"m\")\n    \
                         .mono()",
                ),
            ),
            entry(
                "Sayı girişi",
                "kentos_ui::widget::NumberInput",
                "Birimli değer girişi. Alana tıklayınca değer seçili düzenlenir; Enter ya da \
                 alandan çıkmak onaylar, Esc vazgeçer, ↑ ↓ adım kadar değiştirir. Dört işlem ve \
                 parantezli ifadeler, başka birimde yazılan sayılar (alanın birimine çevrilir) ve \
                 Türkçe sayı yazımı kabul edilir; hatalı ifadede kenar kırmızıdır. Öndeki etiket \
                 basılıp yana sürüklenince değer adımıyla değişir. Değer uygulamada temel birimde \
                 durur; sağdaki sütun onu gösterir.",
                numbers,
                Some(
                    "NumberInput::new(self.width, Message::WidthChanged)\n    \
                         .label(\"G\")\n    \
                         .units(units::LENGTH)      // m; cm, mm, km yazılabilir\n    \
                         .range(0.0..=10_000.0)\n    \
                         .step(0.1)                 // ok ve sürükleme adımı\n    \
                         .on_release(Message::WidthSettled)\n\n\
                     number::evaluate(\"1 m + 20 cm\", units::LENGTH) // Ok(1.2)",
                ),
            ),
            entry(
                "Vektör girişi",
                "kentos_ui::widget::number::vector",
                "Konum ve boyut gibi iki ya da üç bileşenli değerler. Etiketler eksen \
                 renklerindedir (X kırmızı, Y yeşil, Z mavi), model alanındaki eksen \
                 göstergesiyle aynı.",
                position,
                Some("number::vector(self.position, Message::Moved, units::LENGTH, 0.01, &theme)"),
            ),
            entry(
                "Açı girişi",
                "kentos_ui::widget::number::angle",
                "Kadran ve derece alanı. Kadranı sürüklemek açıyı değiştirir; Shift 15°'lik \
                 adımlara oturtur. Derece, dakika ve saniye bitişik yazılır (30°15'20\"); \
                 radyan ve grad da kabul edilir. Kadran CAD'deki gibi doğudan saat yönünün \
                 tersine ya da pusuladaki gibi kuzeyden saat yönüne ölçer.",
                angles,
                Some(
                    "number::angle(self.rotation, Message::Rotated)\n\
                     Dial::new(self.bearing, Message::BearingChanged).bearing()",
                ),
            ),
            entry(
                "Renk seçici",
                "kentos_ui::widget::ColorPicker",
                "Alana tıklayınca açılır: doygunluk ve parlaklık düzlemi, ton şeridi, istenirse \
                 saydamlık şeridi, onaltılık giriş (#RGB, #RRGGBB, #RRGGBBAA), hazır renkler ve \
                 uygulamanın verdiği son kullanılanlar. Soldaki kutu panel açıldığındaki renktir; \
                 tıklamak geri döndürür. Renk sürüklerken sürekli bildirilir; Enter ya da \
                 dışarı tıklamak paneli kapatır.",
                colors,
                Some(
                    "ColorPicker::new(layer.color, Message::ColorChanged)\n    \
                         .alpha()\n    \
                         .recent(self.recent.iter().copied())",
                ),
            ),
            entry(
                "Anahtar",
                "kentos_ui::widget::Switch",
                "Hemen uygulanan açık/kapalı ayarlar için (ör. ızgarayı açmak); onay kutusu ise \
                 bir formla birlikte onaylanan seçimler içindir. Düğme yeni konumuna kayar; \
                 etiket de tıklanabilir. Devre dışı anahtar durumunu gösterir.",
                switches,
                Some("Switch::new(self.snap, Message::SnapToggled).label(\"Nesne yakalama\")"),
            ),
            entry(
                "Radyo grubu",
                "kentos_ui::widget::RadioGroup",
                "Birbirini dışlayan seçenekler; her seçeneğin açıklaması olabilir, seçilemeyen \
                 seçenek sönük görünür. Kısa seçenekler yan yana dizilir.",
                radios,
                Some(
                    "RadioGroup::new(self.mode, Message::ModeSelected)\n    \
                         .option(Mode::Window, \"Pencere\", \"Tamamen içinde kalan öğeler seçilir.\")\n    \
                         .option(Mode::Crossing, \"Kesişen\", \"Pencereye değen öğeler de seçilir.\")",
                ),
            ),
            entry(
                "Aralık kaydırıcısı ve histogram",
                "kentos_ui::widget::RangeSlider",
                "İki tutamakla alt ve üst sınır; aradaki parça sürüklenince aralık bütün olarak \
                 kayar, rayın boş yerine basmak en yakın tutamağı taşır. Histogram verinin \
                 dağılımını gösterir, seçili aralıktaki çubuklar vurgu rengindedir. Burada bir \
                 projenin mahal alanları.",
                range,
                Some(
                    "RangeSlider::new(0.0..=48.0, self.areas, Message::AreaRange)\n    \
                         .step(0.5)\n    \
                         .histogram(&range::histogram(values, 0.0..=48.0, 24))",
                ),
            ),
            entry(
                "Etiket girişi",
                "kentos_ui::widget::ChipInput",
                "Yazılan değerler kaldırılabilir etiketlere dönüşür. Aynı etiket büyük/küçük harf \
                 ve Türkçe harf ayırmadan ikinci kez eklenmez. Öneriler verilmişse yazılanla \
                 başlayan ilki sağda görünür, Tab tamamlar. Etiketler sığmayınca alt satıra geçer.",
                tags,
                Some(
                    "ChipInput::new(&self.tags, Message::TagsChanged)\n    \
                         .suggestions([\"konut\", \"ruhsat\", \"tadilat\"])",
                ),
            ),
            entry(
                "Form düzeni",
                "kentos_ui::widget::Form",
                "Etiketler aynı genişlikte bir sütunda, alanın ilk satırına hizalı durur. Bölüm \
                 başlıkları formu böler; zorunlu alanın adının yanında yıldız, altında yardım ya \
                 da hata yazar. Adı silerek hatayı görün.",
                container(form).max_width(typography::scaled(620.0)),
                Some(
                    "Form::new()\n    \
                         .section(\"Pafta\")\n    \
                         .field(\"Ad\", name_input).required()\n    \
                         .help(\"Antet kutusunda ve sekmede görünür.\")\n    \
                         .error(self.name_error())\n    \
                         .row(Switch::new(self.title_block, Message::TitleBlock).label(\"Antet\"))",
                ),
            ),
        ]
    }
}

/// Çizgi ve dolgu renklerinin örnek poligonu: saydam dolgu ızgaranın
/// üstünde.
fn sample<'a>(stroke: iced::Color, fill: iced::Color) -> Element<'a, Message> {
    container(
        container(space::horizontal())
            .width(typography::scaled(120.0))
            .height(typography::scaled(44.0))
            .style(move |_theme| container::Style {
                background: Some(fill.into()),
                border: iced::Border {
                    color: stroke,
                    width: 2.0,
                    radius: 2.0.into(),
                },
                ..container::Style::default()
            }),
    )
    .padding(8)
    .style(style::container::field_box)
    .into()
}

impl Showcase {
    /// Metin alanı örnekleri: yan yana kontroller, koordinat, hatalı değer,
    /// salt okunur alan ve özellik hücreleri.
    fn text_fields(&self) -> Element<'_, Message> {
        let gallery = &self.gallery;
        let theme = self.theme();
        let typed = |slot: usize| move |text: String| Message::Gallery(Demo::FieldText(slot, text));
        let fields = &gallery.fields;
        let parcel_valid = fields[3]
            .split('/')
            .all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit()));

        let levels: Vec<Choice> = ["Bodrum", "Zemin kat", "1. kat", "2. kat", "Çatı"]
            .into_iter()
            .map(Choice::new)
            .collect();

        let side_by_side = row![
            container(
                InputField::new("Katman ara", &fields[0])
                    .on_input(typed(0))
                    .icon(Icon::Search)
                    .clear(Message::Gallery(Demo::FieldText(0, String::new())))
            )
            .width(Fill),
            container(Select::new(levels, gallery.picked_level, |index| {
                Message::Gallery(Demo::LevelPicked(Some(index)))
            }))
            .width(typography::scaled(150.0)),
            container(
                NumberInput::new(gallery.length, |value| Message::Gallery(Demo::Length(
                    value
                )))
                .label("G")
                .units(units::LENGTH)
                .step(0.1)
            )
            .width(typography::scaled(130.0)),
            Segmented::new(["2B", "3B"], "2B", |_| {
                Message::Gallery(Demo::Pressed("Görünüm"))
            }),
        ]
        .spacing(8)
        .align_y(Center);

        let coordinates = row![
            InputField::new("", &fields[1])
                .on_input(typed(1))
                .prefix("X", Some(number::axis_color(0, &theme)))
                .suffix("m")
                .mono(),
            InputField::new("", &fields[2])
                .on_input(typed(2))
                .prefix("Y", Some(number::axis_color(1, &theme)))
                .suffix("m")
                .mono(),
            InputField::new("Nesne seçilmedi", "Parsel 1204/7")
                .on_input(|_| Message::Gallery(Demo::Pressed("Başvuru")))
                .icon(Icon::Link)
                .action(Icon::Target, "Çizimden seç", pressed("Çizimden seç")),
        ]
        .spacing(8)
        .align_y(Center);

        let mut parcel = column![
            InputField::new("Ada/parsel", &fields[3])
                .on_input(typed(3))
                .invalid(!parcel_valid)
                .mono()
        ]
        .spacing(4);

        if !parcel_valid {
            parcel = parcel.push(
                row![
                    icon(Icon::Warning).size(12.0).tone(Tone::Danger),
                    label::caption("Ada ve parsel numarası rakamla yazılır: 1204/7.")
                        .style(style::text::danger),
                ]
                .spacing(6)
                .align_y(Center),
            );
        }

        let states = row![
            container(parcel).width(Fill),
            container(InputField::new("", "Zemin kat planı.dwg").icon(Icon::Document)).width(Fill),
        ]
        .spacing(8);

        // Izgara hücresi: düzenleyici hücreyi çizgiden çizgiye doldurur; durumları hücre çizer (docs/adr/0804).
        let cells = container(
            PropertySheet::new()
                .row(
                    "Ad",
                    Cell::new(InputField::new("", &fields[4]).on_input(typed(4)).cell()),
                )
                .row(
                    "Yükseklik",
                    Cell::new(
                        InputField::new("", &fields[5])
                            .on_input(typed(5))
                            .suffix("m")
                            .mono()
                            .cell(),
                    ),
                )
                .row(
                    "Kat",
                    Cell::new(
                        Select::new(
                            ["Zemin kat", "1. kat", "2. kat"].map(Choice::new),
                            Some(0),
                            |_| pressed("Kat"),
                        )
                        .cell(),
                    ),
                )
                .row(
                    "Görünür",
                    Cell::new(
                        Segmented::new(["Evet", "Hayır"], "Evet", |_| pressed("Görünür")).cell(),
                    ),
                )
                .row("Kimlik", value("1204/7", false, None)),
        )
        .width(typography::scaled(360.0));

        let caption = |text: &'static str| label::caption(text);

        column![
            caption(
                "Yan yana: metin alanı, seçim kutusu, sayı girişi ve parçalı seçim aynı boyda."
            ),
            side_by_side,
            caption("Etiketli ve birimli koordinat, eylemli başvuru."),
            coordinates,
            caption("Geçersiz değer ve salt okunur alan."),
            states,
            caption("Izgara hücresi: gömük zeminde yazılabilir, düz yazıyla salt okunur."),
            cells,
        ]
        .spacing(8)
        .into()
    }
}

/// Form satırı: solda ad, ortada giriş, sağda uygulamadaki değer.
fn field<'a>(
    name: &'a str,
    input: impl Into<Element<'a, Message>>,
    value: String,
) -> Element<'a, Message> {
    row![
        label::body(name).width(typography::scaled(LABEL)),
        Column::new().push(input.into()).width(Fill),
        text(value)
            .font(typography::mono())
            .size(typography::caption())
            .width(typography::scaled(120.0)),
    ]
    .spacing(12)
    .align_y(Center)
    .into()
}
