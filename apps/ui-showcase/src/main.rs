//! KentOS UI bileşenlerinin vitrini: her bileşen canlı örneği ve kullanım
//! koduyla bir galeri sayfasındadır.

mod ai;
mod app;
mod command;
mod gallery;
mod message;
mod model_demo;
mod models;
mod python;
mod settings;
mod snapshot;
mod view;

use kentos_ui::theme::typography;

fn main() -> iced::Result {
    // Gömülü yazı tipleri: makinede kurulu olmaları gerekmez.
    typography::load();

    // `kentos-ui-showcase snapshot çıktı.png ...`: pencere açmadan görüntü alır.
    let mut args = std::env::args().skip(1);

    if args.next().as_deref() == Some("snapshot") {
        if let Err(error) = snapshot::run(args) {
            eprintln!("{error}");
            std::process::exit(1);
        }

        return Ok(());
    }

    // Saklanan tema ve yazı ayarı; yazı ayarı pencere açılmadan verilir ki
    // varsayılan yazı tipi de seçilen aile olsun.
    let path = settings::Settings::path();
    let saved = path
        .as_deref()
        .map(settings::Settings::load)
        .unwrap_or_default();

    typography::set(saved.typography);

    iced::application(
        move || app::Showcase::boot(saved.clone(), path.clone()),
        app::Showcase::update,
        app::Showcase::view,
    )
    .title("KentOS UI — Bileşen vitrini")
    .theme(app::Showcase::theme)
    .default_font(typography::ui())
    .subscription(app::Showcase::subscription)
    .window_size(app::WINDOW_SIZE)
    .antialiasing(true)
    .run()
}
