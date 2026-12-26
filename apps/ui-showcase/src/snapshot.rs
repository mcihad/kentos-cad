//! Ekransız görüntü alt komutu: vitrini pencere açmadan çizip PNG'ye yazar.
//! Ekran kapalı ya da kilitliyken de çalışır.
//!
//! ```sh
//! cargo run -p kentos-ui-showcase -- snapshot renkler.png
//! cargo run -p kentos-ui-showcase -- snapshot veri.png --sayfa veri --boyut 1440x2400
//! ```
//!
//! `--sayfa` galeri sayfasını seçer. Girdiler (`--imlec`, `--tikla`,
//! `--sag-tikla`, `--tekerlek`, `--surukle`, `--bas`, `--birak`, `--tus`,
//! `--yaz`) ardından, verildikleri sırayla arayüze verilir; konumlar pencere koordinatıdır ve görüntüdeki
//! piksellerle aynıdır (ölçek 1 iken).

use iced::keyboard::key::Named;
use iced::{Point, Size};

use kentos_ui::snapshot::{Input, Snapshot};
use kentos_ui::theme::typography::{Family, Mono, Typography};
use kentos_ui::theme::{Accent, Mode};

use crate::app::{Showcase, WINDOW_SIZE};
use crate::gallery::Page;
use crate::message::{Message, RibbonTab};

/// Galeri sayfalarının komut satırı adları.
const PAGES: [(&str, Page); 15] = [
    ("renkler", Page::Colors),
    ("yazi", Page::Typography),
    ("ikonlar", Page::Icons),
    ("dugmeler", Page::Buttons),
    ("veri", Page::Data),
    ("cerceve", Page::Frame),
    ("yerlesim", Page::Layout),
    ("girdiler", Page::Inputs),
    ("python", Page::Python),
    ("ai", Page::Ai),
    ("geri-bildirim", Page::Feedback),
    ("oznitelikler", Page::Attributes),
    ("kitaplik", Page::Library),
    ("yapi", Page::Building),
    ("model", Page::Model),
];

const USAGE: &str = "\
Kullanım: showcase snapshot <çıktı.png> [seçenekler]

Seçenekler:
  --sayfa <ad>          galeri sayfası (varsayılan: renkler)
  --gorunum             şeridin Görünüm sekmesi
  --boyut <G>x<Y>       pencere boyutu (varsayılan: 1440x900)
  --olcek <katsayı>     piksel yoğunluğu (varsayılan: 1)
  --tema <ad>           koyu, acik, gece, karsitlik (varsayılan: koyu)
  --vurgu <renk>        mavi, turkuaz, yesil, kehribar, turuncu, pembe, mor, gri ya da #RRGGBB
  --yazi <aile>         ibm-plex-sans, inter, plus-jakarta-sans
  --esaralikli <aile>   ibm-plex-mono, jetbrains-mono
  --punto <boyut>       gövde metninin boyutu, 11-18 (varsayılan: 13)

Girdiler (verildikleri sırayla):
  --imlec <x>,<y>       imleci taşır
  --tikla <x>,<y>       sol tık
  --sag-tikla <x>,<y>   sağ tık
  --tekerlek <x>,<y>,<satır>
  --surukle <x>,<y>,<x>,<y>   sol tuşla sürükler (ör. panel sekmesi, yuvanın kenarı)
  --bas <x>,<y>         sol tuşa basar ve tutar; ardından --imlec sürükler
  --birak <x>,<y>       tutulan sol tuşu bırakır
  --tus <ad>            asagi, yukari, sag, sol, enter, esc, sekme, bosluk
  --yaz <metin>         metin yazar";

/// Alt komutu çalıştırır.
pub fn run(mut args: impl Iterator<Item = String>) -> Result<(), String> {
    let mut output = None;
    let mut page = Page::Colors;
    let mut tab = RibbonTab::Gallery;
    let mut size = WINDOW_SIZE;
    let mut scale = 1.0;
    let mut mode = None;
    let mut accent = None;
    let mut inputs = Vec::new();
    let mut typography = Typography::DEFAULT;

    while let Some(argument) = args.next() {
        let mut value = || {
            args.next()
                .ok_or_else(|| format!("{argument} bir değer bekliyor.\n\n{USAGE}"))
        };

        match argument.as_str() {
            "--yardim" | "--help" | "-h" => {
                println!(
                    "{USAGE}\n\nGaleri sayfaları: {}",
                    PAGES.map(|(name, _)| name).join(", ")
                );
                return Ok(());
            }
            "--sayfa" => page = parse_page(&value()?)?,
            "--gorunum" => tab = RibbonTab::View,
            "--boyut" => size = parse_size(&value()?)?,
            "--olcek" => scale = parse_number(&value()?)?,
            "--tema" => {
                let name = value()?;
                mode = Some(match name.as_str() {
                    "koyu" => Mode::Dark,
                    "acik" | "aydinlik" => Mode::Light,
                    "gece" => Mode::Night,
                    "karsitlik" => Mode::HighContrast,
                    other => return Err(format!("Bilinmeyen tema: {other}")),
                });
            }
            "--vurgu" => {
                let name = value()?;
                accent = Some(
                    Accent::parse(&name)
                        .ok_or_else(|| format!("Bilinmeyen vurgu rengi: {name}"))?,
                );
            }
            "--yazi" => {
                let name = value()?;
                typography.family = Family::ALL
                    .into_iter()
                    .find(|family| key_of(family.name()) == name)
                    .ok_or_else(|| format!("Bilinmeyen yazı ailesi: {name}"))?;
            }
            "--esaralikli" => {
                let name = value()?;
                typography.mono = Mono::ALL
                    .into_iter()
                    .find(|mono| key_of(mono.name()) == name)
                    .ok_or_else(|| format!("Bilinmeyen eş aralıklı aile: {name}"))?;
            }
            "--punto" => typography.size = parse_number(&value()?)?,
            "--imlec" => inputs.push(Input::Move(parse_point(&value()?)?)),
            "--tikla" => inputs.push(Input::Click(parse_point(&value()?)?)),
            "--sag-tikla" => inputs.push(Input::RightClick(parse_point(&value()?)?)),
            "--tekerlek" => {
                let value = value()?;
                let (point, lines) = value
                    .rsplit_once(',')
                    .ok_or_else(|| format!("Tekerlek x,y,satır biçiminde olmalı: {value}"))?;

                inputs.push(Input::Scroll(parse_point(point)?, parse_number(lines)?));
            }
            "--surukle" => {
                let value = value()?;
                let numbers: Vec<&str> = value.split(',').collect();

                let [x1, y1, x2, y2] = numbers[..] else {
                    return Err(format!("Sürükleme x,y,x,y biçiminde olmalı: {value}"));
                };

                inputs.push(Input::Drag(
                    Point::new(parse_number(x1)?, parse_number(y1)?),
                    Point::new(parse_number(x2)?, parse_number(y2)?),
                ));
            }
            "--bas" => inputs.push(Input::Press(parse_point(&value()?)?)),
            "--birak" => inputs.push(Input::Release(parse_point(&value()?)?)),
            "--tus" => inputs.push(Input::Key(parse_key(&value()?)?)),
            "--yaz" => inputs.push(Input::Type(value()?)),
            path if !path.starts_with("--") && output.is_none() => output = Some(path.to_owned()),
            other => return Err(format!("Bilinmeyen seçenek: {other}\n\n{USAGE}")),
        }
    }

    let output = output.ok_or_else(|| format!("Çıktı dosyası verilmedi.\n\n{USAGE}"))?;

    // Yazı ayarı uygulama kurulmadan verilir; uygulama onu okur.
    kentos_ui::theme::typography::set(typography);
    // Görüntü tek karedir: geçişler yarıda kalmasın, bileşenler son
    // hâlleriyle çizilsin.
    kentos_ui::theme::motion::set_reduced(true);

    let mut app = Showcase::new();
    let _ = app.update(Message::RibbonTabSelected(tab));
    let _ = app.update(Message::GalleryPageSelected(page));

    if let Some(mode) = mode {
        let _ = app.update(Message::ThemeSelected(mode));
    }

    if let Some(accent) = accent {
        let _ = app.update(Message::AccentChanged(accent));
    }

    let mut snapshot = Snapshot::new(size)
        .map_err(|error| error.to_string())?
        .scale(scale);
    let mut update = |app: &mut Showcase, message: Message| {
        let _ = app.update(message);
    };

    snapshot.settle(&mut app, Showcase::view, &mut update);

    for input in inputs {
        snapshot.input(&mut app, Showcase::view, &mut update, input);
    }

    let image = snapshot.render(app.view(), &app.theme());

    image
        .save(&output)
        .map_err(|error| format!("{output} yazılamadı: {error}"))?;

    println!(
        "{output}: {}×{} piksel, çizici {}",
        image.width,
        image.height,
        snapshot.renderer_name()
    );

    Ok(())
}

fn parse_page(name: &str) -> Result<Page, String> {
    PAGES
        .iter()
        .find(|(candidate, _)| *candidate == name)
        .map(|(_, page)| *page)
        .ok_or_else(|| {
            format!(
                "Bilinmeyen galeri sayfası: {name}. Sayfalar: {}",
                PAGES.map(|(name, _)| name).join(", ")
            )
        })
}

/// Ailenin komut satırındaki adı ("IBM Plex Sans" → "ibm-plex-sans").
fn key_of(name: &str) -> String {
    name.to_ascii_lowercase().replace(' ', "-")
}

fn parse_number(text: &str) -> Result<f32, String> {
    text.trim()
        .parse()
        .map_err(|_| format!("Sayı bekleniyordu: {text}"))
}

fn parse_point(text: &str) -> Result<Point, String> {
    let (x, y) = text
        .split_once(',')
        .ok_or_else(|| format!("Konum x,y biçiminde olmalı: {text}"))?;

    Ok(Point::new(parse_number(x)?, parse_number(y)?))
}

fn parse_size(text: &str) -> Result<Size, String> {
    let (width, height) = text
        .split_once('x')
        .ok_or_else(|| format!("Boyut GxY biçiminde olmalı: {text}"))?;

    Ok(Size::new(parse_number(width)?, parse_number(height)?))
}

fn parse_key(name: &str) -> Result<Named, String> {
    Ok(match name {
        "asagi" => Named::ArrowDown,
        "yukari" => Named::ArrowUp,
        "sag" => Named::ArrowRight,
        "sol" => Named::ArrowLeft,
        "enter" => Named::Enter,
        "esc" => Named::Escape,
        "sekme" => Named::Tab,
        "bosluk" => Named::Space,
        other => return Err(format!("Bilinmeyen tuş: {other}")),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arguments_are_parsed() {
        assert_eq!(parse_point("10,20.5"), Ok(Point::new(10.0, 20.5)));
        assert_eq!(parse_size("1440x900"), Ok(Size::new(1440.0, 900.0)));
        assert_eq!(parse_key("esc"), Ok(Named::Escape));
        assert!(parse_point("10").is_err());
    }

    #[test]
    fn every_page_is_named_once_and_opens() {
        for (name, page) in PAGES {
            assert_eq!(parse_page(name), Ok(page), "{name}");

            let mut app = Showcase::new();
            let _ = app.update(Message::GalleryPageSelected(page));
            let _ = app.view();
        }

        assert!(parse_page("yok").is_err());
    }
}
