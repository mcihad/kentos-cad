//! Geri bildirim sayfası: bildirimler, ilerleme ve görevler, onay kutusu,
//! uyarı şeridi, boş ve hata durumları.

use iced::widget::{Row, button, column, container, row};
use iced::{Center, Element, Fill};

use kentos_ui::icon::Icon;
use kentos_ui::label;
use kentos_ui::style;
use kentos_ui::theme::typography;
use kentos_ui::widget::progress::{self, State, Task, TaskList, Tint};
use kentos_ui::widget::{
    Banner, Confirm, EmptyState, PropertiesDialog, Status, Wizard, status_pill,
};

use super::{entry, pressed};
use crate::app::Showcase;
use crate::gallery::{Demo, sample_toasts};
use crate::message::Message;

impl Showcase {
    pub(super) fn feedback_page(&self) -> Vec<Element<'_, Message>> {
        let samples = sample_toasts();
        let all = samples.len();

        let buttons = samples
            .into_iter()
            .enumerate()
            .map(|(index, (name, _))| demo_button(name, index))
            .chain(std::iter::once(demo_button("Hepsi birden", all)));

        let bars = column![
            bar_row("Oranı bilinen", progress::bar(Some(0.62)).into(), "%62"),
            bar_row("Oranı bilinmeyen", progress::bar(None).into(), "sürüyor"),
            bar_row(
                "Bitti",
                progress::bar(Some(1.0)).tint(Tint::Success).into(),
                "%100",
            ),
            bar_row(
                "Başarısız",
                progress::bar(Some(0.7)).tint(Tint::Danger).into(),
                "%70",
            ),
        ]
        .spacing(12);

        let spinners = row![
            progress::spinner().size(12.0),
            progress::spinner(),
            progress::spinner().size(20.0),
            progress::spinner().size(28.0).tint(Tint::Muted),
        ]
        .spacing(20)
        .align_y(Center);

        let tasks = TaskList::new()
            .push(
                Task::new("GeoJSON olarak dışa aktar")
                    .detail("Türkiye.geojson: 38 / 60 öğe")
                    .running(Some(0.63))
                    .on_cancel(pressed("İptal et")),
            )
            .push(
                Task::new("Uzamsal dizin oluştur")
                    .detail("Katmanlar taranıyor")
                    .on_cancel(pressed("İptal et")),
            )
            .push(
                Task::new("Paftaları içe aktar")
                    .detail("48 pafta, 12 saniye.")
                    .state(State::Done)
                    .on_dismiss(pressed("Listeden kaldır")),
            )
            .push(
                Task::new("DXF olarak dışa aktar")
                    .detail("Karayolları: çizgi tipi DXF'te karşılanamadı.")
                    .state(State::Failed)
                    .on_retry(pressed("Yeniden dene"))
                    .on_dismiss(pressed("Listeden kaldır")),
            );

        vec![
            entry(
                "Bildirimler",
                "kentos_ui::widget::Toaster",
                "Sardığı alanın sağ alt köşesinde üst üste dizilen kısa iletiler; vitrinde \
             bütün pencereyi sarar, bu yüzden her sekmede durum çubuğunun hemen üstünde, aynı \
             yerde durur. İkonun ve alttaki kalan süre çizgisinin rengi önem düzeyidir. Bilgi \
             ve başarı 5, uyarı 8 saniyede kapanır; eylemli bildirim en az 8 saniye durur, hata \
             kendiliğinden kapanmaz. İmleç üzerindeyken süre durur. En fazla üç bildirim \
             görünür, eskiler sayılır; aynı bildirim yinelenirse sayısı artar.",
                Row::with_children(buttons).spacing(6).align_y(Center),
                Some(
                    "self.toasts.push(\n    \
                 Toast::success(\"Çizim silindi\").action(\"Geri al\", Message::UndoDelete),\n);\n\n\
                 Toaster::new(window, &self.toasts, Message::ToastClosed)\n\n\
                 // update\n\
                 Message::ToastClosed(id) => self.toasts.dismiss(id),",
                ),
            ),
            entry(
                "İlerleme çubuğu",
                "kentos_ui::widget::progress::bar",
                "İnce çubuk: oranı bilinen işte dolar, bilinmeyende üzerinde bir parça soldan \
             sağa kayar. Renk işin durumunu söyler: süren iş vurgu, biten iş yeşil, başarısız \
             iş kırmızı.",
                bars,
                Some(
                    "progress::bar(Some(0.62))\nprogress::bar(None) // oranı bilinmeyen iş\nprogress::bar(Some(1.0)).tint(Tint::Success)",
                ),
            ),
            entry(
                "Dönen gösterge",
                "kentos_ui::widget::progress::spinner",
                "Süren işin küçük göstergesi: çember üzerinde sekiz nokta, öndeki en koyu. Durum \
             çubuğunda ve görev satırında kullanılır.",
                spinners,
                Some("progress::spinner().size(12.0)"),
            ),
            entry(
                "Görev listesi",
                "kentos_ui::widget::TaskList",
                "Arka plandaki işler durumlarıyla: sürüyor, sırada, bitti, başarısız, iptal edildi. \
             Süren ve sıradaki iş durdur düğmesiyle iptal edilir; başarısız iş yeniden denenir; \
             biten iş listeden kaldırılır. Vitrinde dışa aktarma ve dizin oluşturma buraya düşer: Yönet \
             sekmesi ya da uygulama menüsü.",
                container(tasks)
                    .width(typography::scaled(420.0))
                    .padding(1)
                    .style(style::container::bordered),
                Some(
                    "TaskList::new()\n    \
                 .push(Task::new(\"GeoJSON olarak dışa aktar\")\n        \
                 .detail(\"Türkiye.geojson: 38 / 60 öğe\")\n        \
                 .running(Some(0.63))\n        \
                 .on_cancel(Message::Cancel(id)))\n    \
                 .push(Task::new(\"DXF olarak dışa aktar\").state(State::Failed).on_retry(Message::Retry(id)))",
                ),
            ),
            entry(
                "Onay kutusu",
                "kentos_ui::widget::Confirm",
                "Başlık soru olarak yazılır; onay düğmesi işin adını taşır (\"Tamam\" değil, \
                 \"Tümünü sil\"). Yıkıcı işte onay düğmesi kırmızıdır; geri alınabiliyorsa bu \
                 söylenir. overlay::modal ile ortalanır; Enter onaylar, Esc vazgeçer. Vitrinde \
                 Çizimler katmanının menüsündeki \"Çizimleri temizle\" ve çizim varken çıkış \
                 onay ister.",
                confirm_sample(),
                Some(
                    "overlay::modal(\n    \
                     Confirm::new(\"Bütün çizimler silinsin mi?\", Message::Clear, Message::Cancel)\n        \
                     .message(\"Çizimler katmanındaki 5 öğe silinecek.\")\n        \
                     .confirm(\"Tümünü sil\")\n        \
                     .destructive(),\n    \
                     Message::Cancel,\n)",
                ),
            ),
            entry(
                "Durum hapı",
                "kentos_ui::widget::status_pill",
                "Bir kaynağın, işin ya da denetimin hâli: tonun noktası ve kısa söz, yumuşak zeminde. Beş ton \
                 var: güncel yeşil, nötr gri, bilgi vurgu, uyarı amber, sorun kırmızı. Güncel olan çoğu yerde \
                 hiç gösterilmez; dikkat isteyen yalnız uyarı ve sorundur.",
                row![
                    status_pill(Status::Ok, "Güncel"),
                    status_pill(Status::Neutral, "Kabul edilmedi"),
                    status_pill(Status::Info, "Onaylı"),
                    status_pill(Status::Warning, "Güncel değil"),
                    status_pill(Status::Danger, "Kurulamıyor"),
                ]
                .spacing(8)
                .align_y(Center),
                Some("status_pill(Status::Warning, \"Güncel değil\")"),
            ),
            entry(
                "Uyarı şeridi",
                "kentos_ui::widget::Banner",
                "Bir alanın üstünde süren bir durumu anlatır: olay değil, hâl. Bildirimden farkı \
                 kapatılana ya da durum değişene kadar yerinde kalmasıdır.",
                banners(),
                Some(
                    "Banner::warning(\"Dış referans katmanları salt okunur.\")\n    \
                     .action(\"Çizimlere geç\", Message::ActivateDrawings)\n    \
                     .on_dismiss(Message::BannerClosed)",
                ),
            ),
            entry(
                "Boş ve hata durumları",
                "kentos_ui::widget::EmptyState",
                "İçeriği olmayan alanın ortasında ne olduğu ve ne yapılabileceği; hata durumunda \
                 neyin yapılamadığı ve nasıl düzeltileceği. Hata özür dilemez, neyin olduğunu \
                 açıkça söyler.",
                empty_states(),
                Some(
                    "EmptyState::new(Icon::Layers, \"Çizimde görünür katman yok\")\n    \
                     .description(\"Bütün katmanlar gizli.\")\n    \
                     .primary(\"Tümünü göster\", Message::ShowAll)\n\n\
                     EmptyState::error(\"metraj.csv okunamadı\")\n    \
                     .description(reason)\n    \
                     .primary(\"Yeniden dene\", Message::Retry)",
                ),
            ),
            entry(
                "Adımlı sihirbaz",
                "kentos_ui::widget::Wizard",
                "Bir işi sırayla birkaç adımda yaptırır. Biten adımlar onay işaretiyle, süren \
                 adım vurgu renginde gösterilir; içerik sabit yüksekliktedir, kutu adımlar \
                 arasında zıplamaz. İleri adım tamamlanmadıysa devre dışıdır ve alttaki not \
                 nedenini söyler; son düğme işin adını taşır. Arkasına tıklamak ilerlemeyi \
                 kaybettirmez. Örnekte Geri ve İleri çalışır.",
                self.wizard_sample(),
                Some(
                    "overlay::blocking(\n    \
                     Wizard::new(\"Veri içe aktar\", [\"Kaynak\", \"Alanlar\", \"Birim\", \"Özet\"])\n        \
                     .current(step)\n        \
                     .body(self.step_body())\n        \
                     .hint(problem.unwrap_or(note))\n        \
                     .back(Message::Back)\n        \
                     .next(ready.then_some(Message::Next))\n        \
                     .finish(\"İçe aktar\", ready.then_some(Message::Finish))\n        \
                     .on_cancel(Message::Cancel),\n)",
                ),
            ),
            entry(
                "Özellikler penceresi",
                "kentos_ui::widget::PropertiesDialog",
                "Solunda bölüm listesi olan pencere (katman özellikleri gibi). \
                 Değişiklikler taslakta tutulur: Uygula yazar ve açık kalır, Tamam yazar ve \
                 kapatır, İptal atar. Taslak farklıyken Uygula etkindir ve altta not görünür.",
                self.properties_sample(),
                Some(
                    "PropertiesDialog::new(\"Katman özellikleri\")\n    \
                     .subtitle(\"Duvarlar\")\n    \
                     .section(Icon::Info, \"Genel\", selected, Message::Section(Section::General))\n    \
                     .body(\"Genel\", self.general())\n    \
                     .description(\"Katmanın adı, görünürlüğü ve opaklığı.\")\n    \
                     .dirty(draft != original)\n    \
                     .on_apply(Message::Apply).on_accept(Message::Accept).on_cancel(Message::Cancel)",
                ),
            ),
        ]
    }

    /// Sihirbaz örneği: adımlar gerçek değil, gezilebilir.
    fn wizard_sample(&self) -> Element<'_, Message> {
        let step = self.gallery.wizard_step;
        let steps = ["Kaynak", "Alanlar", "Özet"];

        let body = match step {
            0 => column![
                label::body("Dosya: mahal listesi.csv"),
                label::muted("İlk adımda dosya seçilir; okunamayan dosyada İleri devre dışıdır."),
            ],
            1 => column![
                label::body("Ad: mahal, Alan: m2"),
                label::muted("Sütunlar adlarından tanındı; önizlemede vurgulanır."),
            ],
            _ => column![
                label::body("Mahal listesi: 24 satır"),
                label::muted("Son düğme işin adını taşır: İçe aktar."),
            ],
        }
        .spacing(6);

        column![
            Wizard::new("Veri içe aktar", steps)
                .current(step)
                .body(body)
                .hint(match step {
                    0 => "Dosya okunabiliyor; sütunlara geçin.",
                    1 => "Değerler seçilen sütunlardan okunur.",
                    _ => "İçe aktarma arka planda sürer.",
                })
                .back(Message::Gallery(Demo::WizardStep(step.saturating_sub(1))))
                .next(Some(Message::Gallery(Demo::WizardStep(step + 1))))
                .finish("İçe aktar", Some(pressed("İçe aktar")))
                .on_cancel(pressed("Vazgeç"))
                .size(560.0, 72.0),
        ]
        .spacing(12)
        .into()
    }

    /// Özellikler penceresi örneği: bölümler gezilebilir.
    fn properties_sample(&self) -> Element<'_, Message> {
        let current = self.gallery.section;
        let sections = [
            (Icon::Info, "Genel"),
            (Icon::Document, "Kaynak"),
            (Icon::Drop, "Görünüm"),
        ];

        let body = match current {
            0 => column![
                sample_row("Ad", "Duvarlar"),
                sample_row("Çizgi", "0.50 mm"),
                sample_row("Opaklık", "%100"),
            ],
            1 => column![
                sample_row("Kaynak", "Zemin kat planı.dwg"),
                sample_row("Nesne sayısı", "128"),
                sample_row("Birim", "Metre"),
            ],
            _ => column![
                sample_row("Renk", "Kırmızı"),
                sample_row("Çizgi tipi", "Sürekli"),
            ],
        }
        .spacing(8);

        let dialog = sections.iter().enumerate().fold(
            PropertiesDialog::new("Katman özellikleri").subtitle("Duvarlar"),
            |dialog, (index, (glyph, name))| {
                dialog.section(
                    *glyph,
                    *name,
                    index == current,
                    Message::Gallery(Demo::SectionSelected(index)),
                )
            },
        );

        column![
            dialog
                .body(sections[current.min(2)].1, body)
                .description("Örnek içerik.")
                .dirty(current == 2)
                .on_apply(pressed("Uygula"))
                .on_accept(pressed("Tamam"))
                .on_cancel(pressed("İptal"))
                .size(640.0, 200.0),
        ]
        .spacing(12)
        .into()
    }
}

/// Özellikler örneğinin satırı.
fn sample_row<'a>(name: &'a str, value: &'a str) -> Element<'a, Message> {
    row![
        label::muted(name).width(typography::scaled(132.0)),
        label::body(value),
    ]
    .spacing(12)
    .into()
}

/// Onay kutusu örneği; bir kaplama olmadan, yerinde.
fn confirm_sample<'a>() -> Element<'a, Message> {
    Confirm::new(
        "Bütün çizimler silinsin mi?",
        pressed("Tümünü sil"),
        pressed("Vazgeç"),
    )
    .message("Çizimler katmanındaki 5 öğe silinecek.")
    .detail("Silinen çizimler bildirimdeki Geri al ile geri getirilebilir.")
    .confirm("Tümünü sil")
    .destructive()
    .into()
}

/// Üç önem düzeyinde uyarı şeridi.
fn banners<'a>() -> Element<'a, Message> {
    column![
        banner(
            Banner::info(
                "Bu çizim KentOS CAD 0.1 ile kaydedilmiş; açılırken yeni sürüme yükseltildi."
            )
            .on_dismiss(pressed("Kapat")),
        ),
        banner(
            Banner::warning(
                "Dış referans katmanları salt okunur: yalnızca çizimin kendi katmanları düzenlenir."
            )
            .action("Çizimlere geç", pressed("Çizimlere geç"))
            .on_dismiss(pressed("Kapat")),
        ),
        banner(
            Banner::error("mobilya.dwg dış referansı bulunamadı; son okunan hâli gösteriliyor.")
                .action("Yerini göster", pressed("Yerini göster")),
        ),
    ]
    .spacing(8)
    .into()
}

/// Uyarı şeridi örneği: ince kenarlı bir alanın üstünde.
fn banner<'a>(banner: Banner<'a, Message>) -> Element<'a, Message> {
    container(column![
        banner,
        container(label::caption("…")).padding([10, 12])
    ])
    .padding(1)
    .width(Fill)
    .style(style::container::bordered)
    .into()
}

/// Boş durum ve hata durumu yan yana.
fn empty_states<'a>() -> Element<'a, Message> {
    let stage = |state: EmptyState<'a, Message>| {
        container(state)
            .width(Fill)
            .height(typography::scaled(250.0))
            .style(style::container::field_box)
    };

    row![
        stage(
            EmptyState::new(Icon::Search, "\"Kapı\" için kayıt yok")
                .description(
                    "Arama bütün alanlarda, büyük küçük harf ve Türkçe karakter ayırmadan yapılır.",
                )
                .primary("Aramayı temizle", pressed("Aramayı temizle")),
        ),
        stage(
            EmptyState::error("metraj.csv okunamadı")
                .description(
                    "12. satırda 5 sütun bekleniyordu, 4 var. Dosyayı düzeltip yeniden deneyin \
                     ya da başka bir dosya seçin.",
                )
                .primary("Yeniden dene", pressed("Yeniden dene"))
                .secondary("Başka dosya", pressed("Başka dosya")),
        ),
    ]
    .spacing(12)
    .into()
}

/// Ad, çubuk ve değerden oluşan örnek satırı.
fn bar_row<'a>(name: &'a str, bar: Element<'a, Message>, value: &'a str) -> Element<'a, Message> {
    row![
        label::muted(name).width(typography::scaled(120.0)),
        container(bar).width(typography::scaled(280.0)),
        label::caption(value),
    ]
    .spacing(12)
    .align_y(Center)
    .width(Fill)
    .into()
}

fn demo_button<'a>(name: &'a str, index: usize) -> Element<'a, Message> {
    button(label::body(name))
        .on_press(Message::Gallery(Demo::Notify(index)))
        .padding(kentos_ui::theme::metrics::action())
        .style(style::button::secondary)
        .into()
}
