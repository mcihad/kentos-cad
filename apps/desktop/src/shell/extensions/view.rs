//! The Eklentiler window and the review over it (docs/adr/8057 §3): the list on the left, the chosen extension's
//! details and actions on the right; a package's review with its capabilities, their reasons and what changed.

use iced::widget::{Column, column, container, row};
use iced::{Element, Fill};
use kentos_extension_host::{Change, ExtensionView, Level, NeedStatus, Record, State};
use kentos_extensions::catalog::CatalogEntry;
use kentos_extensions::manifest::Manifest;
use kentos_ui::label;
use kentos_ui::widget::Dialog as Frame;
use kentos_ui::widget::select::{Choice, Select};
use kentos_ui::widget::{Banner, Form, ListDetails, Segmented};

use super::browse::{self, Counted};
use super::{Event, Part, Pending, is_update, msg, problems};
use crate::app::{App, Dialog, Message};
use crate::exchange::words::{self, Kind as Line};

const TITLE: &str = "Eklentiler";

/// A state as a short word for the list.
fn state_word(state: &State) -> &'static str {
    state.label()
}

/// Records the details show before "Tüm günlük".
const NEWEST: usize = 8;

/// A list's first cell: the package's icon (its own SVG, else the puzzle) and the name.
fn named_with_icon<'a>(icon: kentos_ui::icon::Icon, name: String) -> Element<'a, Message> {
    row![kentos_ui::icon::icon(icon).size(16.0), label::body(name)]
        .spacing(8)
        .align_y(iced::Center)
        .into()
}

/// A log record's mark.
fn mark(level: Level) -> Line {
    match level {
        Level::Error => Line::Error,
        Level::Warning => Line::Warn,
        Level::Info => Line::Info,
    }
}

/// A log record as the details show it: its head (when, level, part, code), its words and the start of its error.
fn record_line<'a>(r: &Record) -> Element<'a, Message> {
    let mut lines = column![
        label::caption(problems::head(r)),
        label::body(r.message.clone())
    ]
    .spacing(2);
    if let Some(detail) = &r.detail {
        lines = lines.push(label::caption(problems::short(detail)));
    }
    words::line(mark(r.level), lines)
}

fn modules(m: &[kentos_extensions::manifest::Module]) -> String {
    m.iter()
        .map(|m| match m.id() {
            "mimari" => "KentOS Mimari",
            "harita" => "KentOS Harita",
            "cbs" => "KentOS GIS",
            _ => "KentOS Yol",
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn kind_words(m: &Manifest) -> &'static str {
    match m.kind {
        kentos_extensions::manifest::ExtensionKind::Vertical => {
            "Dikey eklenti (kendi şerit sekmesi)"
        }
        kentos_extensions::manifest::ExtensionKind::Utility => "Yardımcı eklenti",
    }
}

/// A capability line: its title, reason, servers and whether it sends data to an outside AI.
fn capability_words(title: &str, reason: &str, hosts: &[String], ai: bool) -> String {
    let mut words = format!("{title} — {reason}");
    if !hosts.is_empty() {
        words.push_str(&format!(" (sunucular: {})", hosts.join(", ")));
    }
    if ai {
        words.push_str(" · dış yapay zekâya veri gönderir");
    }
    words
}

impl App {
    /// The Eklentiler window.
    pub(crate) fn extensions_view(&self) -> Element<'_, Message> {
        let x = &self.extensions;
        let mut frame = Frame::new(TITLE).key("eklentiler");
        if x.registry.is_none() {
            let why = x.missing.clone().unwrap_or_default();
            return frame
                .push(Banner::warning(why))
                .action(words::secondary("Kapat", Some(msg(Event::Close))))
                .width(720.0)
                .modal(msg(Event::Close));
        }
        // The parts with their counts, the word and the program (browse.rs, D1).
        let counted: Vec<Counted> = Part::ALL.iter().map(|p| Counted(*p, x.count(*p))).collect();
        let selected = counted
            .iter()
            .copied()
            .find(|c| c.0 == x.part)
            .unwrap_or(Counted(x.part, 0));
        let parts = Segmented::new(counted, selected, |c| msg(Event::Part(c.0)));
        let programs = Select::new(
            browse::PROGRAMS
                .iter()
                .map(|(_, words)| Choice::new(*words)),
            browse::PROGRAMS.iter().position(|(m, _)| *m == x.program),
            |i| msg(Event::ProgramFilter(i)),
        );
        // The report card's signals (docs/adr/8057 §88), beside the program: the three boxes on the right one width,
        // in one row with the parts (a second row broke the dialog's symmetry: the owner's word, 16 November). A box's
        // list opens wider than the box, so its words show whole.
        let signals = Select::new(
            browse::SIGNALS
                .iter()
                .map(|(_, words, short)| Choice::new(*words).shown(*short)),
            browse::SIGNALS.iter().position(|(s, _, _)| *s == x.signal),
            |i| msg(Event::SignalFilter(i)),
        );
        // 150: the parts keep their natural width (about 450 px of the dialog's 1 025 at 170 each they wrapped).
        let width = kentos_ui::theme::typography::scaled(150.0);
        let filters = row![
            container(parts).width(Fill),
            container(
                kentos_ui::widget::text_field("Ara: ad, açıklama…", &x.query)
                    .on_input(|t| msg(Event::Query(t)))
            )
            .width(width),
            container(programs).width(width),
            container(signals).width(width),
        ]
        .spacing(10)
        .align_y(iced::Center);
        let filtered =
            !x.query.trim().is_empty() || x.program.is_some() || x.signal != browse::Signal::All;
        let empty = |part: Part| -> &'static str {
            if filtered {
                return "Süzgeçle eşleşen eklenti yok.";
            }
            match part {
                Part::Installed => {
                    "Kurulu eklenti yok. Paket yükle… ya da Katalog klasörü… ile başlayın."
                }
                Part::Troubled => "Sorunlu eklenti yok.",
                Part::Available => "Katalogdakilerin hepsi kurulu.",
                Part::Updates => "Güncellenecek eklenti yok.",
                Part::New => "Katalog önceki açılışından beri değişmedi.",
            }
        };
        // Resized or full screen, the list and its details take the window's height (`Dialog::fill`).
        let kept = kentos_ui::widget::sizable::sizes::get("eklentiler").is_some();
        let body: Element<'_, Message> = if !x.part.is_catalog() {
            let list = x.installed_of(x.part);
            let chosen = x
                .chosen
                .as_deref()
                .and_then(|id| list.iter().find(|e| e.id == id).cloned());
            ListDetails::new(
                self.installed_list(&list, empty(x.part)),
                self.installed_details(chosen),
            )
            .list_width(380.0)
            .height(470.0)
            .grow(kept)
            .into()
        } else {
            match &x.catalog {
                None => column![
                    Banner::info(
                        "Kurumunuzun eklenti kataloğu bir klasörde (paylaşımlı klasör ya da çevrimdışı disk) durur; \
                         klasörde “kentos kek index” ile yazılmış index.json olmalı."
                    ),
                    words::primary("Katalog klasörünü aç…", Some(msg(Event::PickCatalog))),
                ]
                .spacing(12)
                .into(),
                Some(found) => {
                    let latest = x.entries_of(x.part);
                    let chosen = x
                        .chosen
                        .as_deref()
                        .and_then(|f| latest.iter().find(|e| e.file == f).copied());
                    ListDetails::new(
                        self.catalog_list(&latest, empty(x.part)),
                        self.catalog_details(chosen),
                    )
                    .list_foot(label::caption(format!(
                        "{} · {}",
                        found.catalog.name,
                        found.folder.display()
                    )))
                    .list_width(380.0)
                    .height(470.0)
                    .grow(kept)
                    .into()
                }
            }
        };
        if let Some(line) = self.bisect_line() {
            frame = frame.push(line);
        }
        frame = frame.push(filters);
        frame = if kept {
            frame.fill(body)
        } else {
            frame.push(body)
        };
        frame = frame
            .aside(words::ghost("Paket yükle…", Some(msg(Event::PickPackage))))
            .aside(words::ghost(
                "Katalog klasörü…",
                Some(msg(Event::PickCatalog)),
            ))
            .aside(words::ghost(
                "Sorunlu eklentiyi bul…",
                Some(msg(Event::BisectOpen)),
            ))
            .aside(words::check(
                x.safe_next(),
                "Bir sonraki açılışta eklentisiz başlat",
                Some(msg(Event::SafeNext(!x.safe_next()))),
            ))
            .action(words::secondary("Kapat", Some(msg(Event::Close))));
        if x.safe_mode {
            frame = frame.status(words::text_line(
                Line::Info,
                "Bu açılış eklentisiz: hiçbir eklenti etkinleştirilmedi.",
            ));
        }
        if let Some((error, said)) = &x.note {
            frame = frame.status(words::text_line(
                if *error { Line::Error } else { Line::Ok },
                said.clone(),
            ));
        }
        frame.width(980.0).modal(msg(Event::Close))
    }

    fn installed_list<'a>(
        &self,
        list: &[ExtensionView],
        empty: &'static str,
    ) -> Element<'a, Message> {
        use kentos_ui::widget::table::{Column as Col, Row, Table};
        let mut table = Table::new([
            Col::new("Eklenti").width(Fill),
            Col::new("Sürüm").width(kentos_ui::theme::typography::scaled(64.0)),
            Col::new("Durum").width(kentos_ui::theme::typography::scaled(140.0)),
        ])
        .empty(empty);
        for e in list {
            // A problem standing or a failed state is marked red, a state that keeps it from running amber.
            let state: Element<'a, Message> = match (&e.state, &e.problem) {
                (State::Failed { .. }, _) | (_, Some(_)) => {
                    words::line(Line::Error, label::caption(state_word(&e.state)))
                }
                (
                    State::Blocked { .. } | State::Incompatible { .. } | State::Waiting { .. },
                    None,
                ) => words::line(Line::Warn, label::caption(state_word(&e.state))),
                _ => label::caption(state_word(&e.state)).into(),
            };
            let icon = self
                .extensions
                .icons
                .get(&e.id)
                .copied()
                .unwrap_or_else(|| crate::icons::from_web(Some("extensions")));
            table = table.push(
                Row::new([
                    named_with_icon(icon, e.name.clone()),
                    label::caption(e.version.clone()).into(),
                    state,
                ])
                .selected(self.extensions.chosen.as_deref() == Some(e.id.as_str()))
                .on_press(msg(Event::Choose(e.id.clone()))),
            );
        }
        table.into()
    }

    /// A retired extension's banner ([`retired_words`]), with the way to its replacement when it is not installed.
    fn retired_banner<'a>(
        &self,
        d: &kentos_extensions::manifest::Deprecation,
    ) -> Banner<'a, Message> {
        let installed = d.replaced_by.as_ref().and_then(|next| {
            self.extensions
                .registry
                .as_ref()
                .is_some_and(|r| r.extensions().iter().any(|e| &e.id == next))
                .then(|| self.extension_name(next))
        });
        let (words, find) = retired_words(d, installed.as_deref());
        match find {
            Some(next) => {
                Banner::warning(words).action("Yerine geçeni bul", msg(Event::Find(next)))
            }
            None => Banner::warning(words),
        }
    }

    fn installed_details<'a>(&'a self, chosen: Option<ExtensionView>) -> Element<'a, Message> {
        let Some(e) = chosen else {
            return label::caption("Soldan bir eklenti seçin.").into();
        };
        let registry = self.extensions.registry.as_ref();
        let manifest = registry.and_then(|r| r.manifest(&e.id));
        let mut form = Form::new().label_width(120.0).section(e.name.clone());
        // Another installed extension it reads as (docs/adr/8059 §14): the one installed in spite of the warning.
        let (same, near): (Vec<_>, Vec<_>) = e.resemblances.iter().cloned().partition(|r| r.exact);
        if !same.is_empty() {
            form = form.wide(Banner::warning(format!(
                "Kurulu başka bir eklentiyle karışabilir. {} Hangisinin hangisi olduğundan emin değilseniz birini \
                 kaldırın.",
                kentos_extensions::resemblance::sentences(&same).join(" ")
            )));
        }
        if !near.is_empty() {
            form = form.wide(Banner::info(
                kentos_extensions::resemblance::sentences(&near).join(" "),
            ));
        }
        // The problem still standing first, where it cannot be missed (docs/adr/8057 §4).
        if let Some(p) = &e.problem {
            form = form.wide(
                Banner::error(format!(
                    "Hata — {}: {}",
                    p.part.as_deref().unwrap_or("eklenti"),
                    p.message
                ))
                .action("Raporu kopyala", msg(Event::CopyReport(e.id.clone()))),
            );
            let mut said = format!(
                "{} · sürüm {}",
                problems::head(p),
                p.version.as_deref().unwrap_or("?")
            );
            if let Some(detail) = &p.detail {
                said.push_str(&format!("\n{detail}"));
            }
            form = form.wide(label::caption(said));
        }
        // Retired by its publisher, with its replacement (plan/eklenti.md ADIM 22A › Emeklilik ve devir; §119): said
        // before what it is, with the way to the replacement when it is not installed.
        if let Some(d) = manifest.and_then(|m| m.deprecation.as_ref()) {
            form = form.wide(self.retired_banner(d));
        }
        if let Some(m) = manifest {
            form = form.wide(label::body(m.summary.clone()));
            if let Some(d) = &m.description {
                form = form.wide(label::caption(d.clone()));
            }
            form = form
                .field("Tür", label::body(kind_words(m)))
                .field("Programlar", label::body(modules(&m.modules)))
                .field(
                    "Yayımcı",
                    label::body(format!(
                        "{}{}",
                        m.authors.join(", "),
                        m.publisher_id
                            .as_ref()
                            .map(|p| format!(" ({p})"))
                            .unwrap_or_default()
                    )),
                );
            // Who wrote it when an agent did (docs/adr/8057 §76): KentOS's record, not the agent's word.
            if let Some(g) = &m.generated {
                form = form.field("Yazan", label::body(g.words()));
            }
            form = form.field("Lisans", label::body(m.license.clone()));
        }
        form = form
            .field("Kimlik", label::caption(e.id.clone()))
            .field("Sürüm", label::body(e.versions.join(" · ")))
            .field(
                "Kaynak",
                label::body(format!("{} — {}", e.source.kind.words(), e.source.location)),
            )
            .field("Güven", label::body(e.trust.label()));
        let banner = match &e.state {
            State::Active | State::Ready | State::Disabled | State::Held => {
                Banner::info(format!("{}: {}", e.state_label, e.help))
            }
            _ => Banner::warning(format!("{}: {}", e.state_label, e.help)),
        };
        form = form.section("Durum").wide(banner);
        if let Some(metrics) = e.metrics {
            form = form.field(
                "Etkinleşme",
                label::caption(format!(
                    "{:.1} ms",
                    metrics.activation_micros as f64 / 1000.0
                )),
            );
        }
        // Its Python environment, when it has Python contributions (environment.rs).
        form = self.env_section(form, &e.id);
        if let Some(m) = manifest {
            if !m.requested_capabilities.is_empty() {
                form = form.section("Yetenekler");
                // What the person granted is seen where it stays (docs/adr/8057 §122).
                let grant = registry.and_then(|r| r.grant(&e.id));
                for r in &m.requested_capabilities {
                    let mut words = capability_words(
                        r.id.title(),
                        &r.reason,
                        &r.hosts,
                        r.sends_data_to_ai == Some(true),
                    );
                    if !grant.is_some_and(|g| g.capabilities.contains(&r.id)) {
                        words.push_str(" · verilmedi");
                    }
                    form = form.wide(label::caption(words));
                }
            }
            if !m.dependencies.extensions.is_empty() {
                form = form.section("Bağımlılıklar");
                let needs: Vec<(String, String)> = m
                    .dependencies
                    .extensions
                    .iter()
                    .map(|d| (d.id.clone(), d.version.clone()))
                    .collect();
                for need in registry
                    .map(|r| r.project_needs(&needs))
                    .unwrap_or_default()
                {
                    let words = match &need.status {
                        NeedStatus::Ready => format!("{} {} — etkin", need.id, need.versions),
                        NeedStatus::NotRunning { reason } => {
                            format!("{} {} — {reason}", need.id, need.versions)
                        }
                        NeedStatus::Missing => {
                            format!("{} {} — kurulu değil", need.id, need.versions)
                        }
                    };
                    form = form.wide(label::caption(words));
                }
            }
        }
        if !e.log.is_empty() {
            form = form.section("Günlük");
            let shown = if self.extensions.full_log {
                e.log.len()
            } else {
                NEWEST
            };
            for r in e.log.iter().rev().take(shown) {
                form = form.wide(record_line(r));
            }
            let mut more = row![].spacing(8);
            if self.extensions.full_log {
                more = more.push(words::ghost(
                    "Son kayıtlar",
                    Some(msg(Event::FullLog(false))),
                ));
            } else if e.log.len() > NEWEST {
                more = more.push(words::ghost(
                    format!("Tüm günlük ({} kayıt)", e.log.len()),
                    Some(msg(Event::FullLog(true))),
                ));
            }
            more = more.push(words::ghost(
                "Raporu kopyala",
                Some(msg(Event::CopyReport(e.id.clone()))),
            ));
            form = form.wide(more);
            if let Some(registry) = registry {
                form = form.wide(label::caption(format!(
                    "Günlük dosyası: {}",
                    registry.journal().file(Some(&e.id)).display()
                )));
            }
        }
        let id = e.id.clone();
        let mut actions = row![].spacing(8);
        actions = match &e.state {
            State::Failed { .. } => actions.push(words::primary(
                "Yeniden dene",
                Some(msg(Event::Retry(id.clone()))),
            )),
            _ if e.enabled => actions.push(words::secondary(
                "Devre dışı bırak",
                Some(msg(Event::Disable(id.clone()))),
            )),
            _ => actions.push(words::primary(
                "Etkinleştir",
                Some(msg(Event::Enable(id.clone()))),
            )),
        };
        if let Some(other) = e.versions.get(1) {
            actions = actions.push(words::secondary(
                format!("{other} sürümüne dön"),
                Some(msg(Event::Switch(id.clone(), other.clone()))),
            ));
        }
        // Its tools', rules' and expression functions' examples (docs/adr/8057 §48, §75, §78): while one runs, the
        // button waits.
        let rules_give = self
            .extensions
            .registry
            .as_ref()
            .and_then(|r| r.manifest(&id))
            .is_some_and(|m| {
                m.entrypoints.audits.iter().any(|a| a.examples.is_some())
                    || m.entrypoints
                        .expressions
                        .iter()
                        .any(|e| !e.examples.is_empty())
            });
        if e.enabled && (rules_give || !kentos_extension_tools::examples::of(&id).is_empty()) {
            let running = self
                .extensions
                .trial
                .as_ref()
                .is_some_and(|t| t.running.is_some());
            actions = actions.push(words::secondary(
                if running {
                    "Örnekler çalışıyor…"
                } else {
                    "Örnekleri çalıştır"
                },
                (!running).then(|| msg(Event::RunExamples(id.clone()))),
            ));
        }
        // One the user develops goes to a catalog from its folder (submit.rs, docs/adr/8057 §107).
        if e.source.kind == kentos_extension_host::SourceKind::DeveloperFolder {
            actions = actions.push(words::secondary(
                "Kataloğa gönder…",
                Some(msg(Event::Submit(super::submit::SubmitEvent::Open(
                    id.clone(),
                )))),
            ));
        }
        actions = actions
            .push(words::ghost(
                "Verisini sıfırla",
                Some(msg(Event::ResetData(id.clone()))),
            ))
            .push(words::ghost("Kaldır", Some(msg(Event::Remove(id)))));
        // The actions first: what they act on is the chosen extension, and they stay in sight however long it is.
        column![actions.wrap(), form].spacing(12).into()
    }

    fn catalog_list<'a>(
        &self,
        latest: &[&CatalogEntry],
        empty: &'static str,
    ) -> Element<'a, Message> {
        use kentos_ui::widget::table::{Column as Col, Row, Table};
        let mut table = Table::new([
            Col::new("Eklenti").width(Fill),
            Col::new("Sürüm").width(kentos_ui::theme::typography::scaled(64.0)),
            Col::new("").width(kentos_ui::theme::typography::scaled(96.0)),
        ])
        .empty(empty);
        for entry in latest {
            let installed = self.installed_version(&entry.id);
            let state = match &installed {
                None => "Kurulabilir".to_owned(),
                Some(_) if is_update(entry, installed.as_deref()) => "Güncelleme var".to_owned(),
                Some(v) => format!("Kurulu ({v})"),
            };
            // Checked when the catalog was read (Catalog::read).
            let icon = entry.icon.as_deref().map_or_else(
                || crate::icons::from_web(Some("extensions")),
                |svg| kentos_ui::icon::Icon::Svg(super::ribbon::intern(svg)),
            );
            table = table.push(
                Row::new([
                    named_with_icon(icon, entry.name.clone()),
                    label::caption(entry.version.clone()).into(),
                    label::caption(state).into(),
                ])
                .selected(self.extensions.chosen.as_deref() == Some(entry.file.as_str()))
                .on_press(msg(Event::Choose(entry.file.clone()))),
            );
        }
        table.into()
    }

    fn catalog_details<'a>(&self, chosen: Option<&CatalogEntry>) -> Element<'a, Message> {
        let Some(entry) = chosen else {
            return label::caption("Soldan bir eklenti seçin.").into();
        };
        let installed = self.installed_version(&entry.id);
        let mut form = Form::new().label_width(120.0).section(entry.name.clone());
        // Retired: said first, the replacement a press away (§119).
        if let Some(d) = &entry.deprecation {
            form = form.wide(self.retired_banner(d));
        }
        form = form.wide(label::body(entry.summary.clone()));
        if let Some(d) = &entry.description {
            form = form.wide(label::caption(d.clone()));
        }
        form = form
            .field("Programlar", label::body(modules(&entry.modules)))
            .field("Yayımcı", label::body(entry.authors.join(", ")));
        if let Some(g) = &entry.generated {
            form = form.field("Yazan", label::body(g.words()));
        }
        form = form
            .field("Lisans", label::body(entry.license.clone()))
            .field("Sürüm", label::body(entry.version.clone()))
            .field(
                "Kurulu",
                label::body(installed.clone().unwrap_or_else(|| "Hayır".to_owned())),
            );
        form = report_card(form, entry, self.extensions.registry.as_ref());
        if !entry.requested_capabilities.is_empty() {
            form = form.section("Yetenekler");
            for r in &entry.requested_capabilities {
                form = form.wide(label::caption(capability_words(
                    r.id.title(),
                    &r.reason,
                    &r.hosts,
                    r.sends_data_to_ai == Some(true),
                )));
            }
        }
        if let Some(text) = &entry.changelog {
            form = form
                .section("Değişiklik notu")
                .wide(kentos_ui::widget::notes(text));
        }
        let verb = match &installed {
            None => "Gözden geçir ve kur…",
            Some(_) if is_update(entry, installed.as_deref()) => "Gözden geçir ve güncelle…",
            Some(_) => "Yeniden kur…",
        };
        column![
            words::primary(verb, Some(msg(Event::Get(entry.file.clone())))),
            form
        ]
        .spacing(12)
        .into()
    }

    /// The review of a package over the window: nothing is installed until Kur.
    pub(crate) fn extension_review_window(&self) -> Option<Element<'_, Message>> {
        if self.dialog
            != Some(Dialog::Own(crate::dialogs::Shown(
                &crate::extensions::EXTENSIONS,
            )))
        {
            return None;
        }
        let p = self.extensions.review.as_ref()?;
        let r = &p.review;
        let manifest = r.inspection.manifest.as_ref();
        let title = manifest.map_or_else(
            || "Eklenti paketi".to_owned(),
            |m| format!("{} {}", m.name, m.version),
        );
        let mut window = Frame::new(title).key("eklenti-incele");
        if !r.inspection.is_valid() {
            let mut lines = Column::new().spacing(6).push(Banner::warning(format!(
                "{} kurulamaz: {} sorun. Paketin yayımcısına bildirin.",
                p.file,
                r.inspection.problems.len()
            )));
            for problem in r.inspection.problems.iter().take(30) {
                lines = lines.push(label::caption(problem.to_string()));
            }
            return Some(
                window
                    .scroll(lines)
                    .action(words::secondary("Kapat", Some(msg(Event::CancelReview))))
                    .width(700.0)
                    .max_height(720.0)
                    .modal(msg(Event::CancelReview)),
            );
        }
        window = window.scroll(review_form(p, manifest));
        let blocked = r.incompatible.is_some()
            || r.policy.is_some()
            || r.revoked.is_some()
            || r.cycle.is_some();
        let can = r.installable
            && !blocked
            && (!r.source_conflict || p.replace_source)
            && (!r.imitates() || p.accept_imitation)
            && (!r.publisher_changed() || p.accept_publisher);
        let verb = match &r.installed {
            Some((v, _)) if manifest.is_some_and(|m| m.version != *v) => "Güncelle",
            Some(_) => "Yeniden kur",
            None => "Kur",
        };
        Some(
            window
                .action(words::secondary("Vazgeç", Some(msg(Event::CancelReview))))
                .action(words::primary(verb, can.then(|| msg(Event::Install))))
                .width(700.0)
                .max_height(760.0)
                .modal(msg(Event::CancelReview)),
        )
    }
}

/// A catalog entry's report card (docs/adr/8057 §86, D17): honest signals, read before choosing, no stars. Whether it
/// runs on this KentOS, what it reads as among the installed extensions, the Python packages it brings, whether it
/// goes on the internet or sends data to an AI service, who wrote it, how many examples it gives.
fn report_card<'a>(
    mut form: Form<'a, Message>,
    entry: &CatalogEntry,
    registry: Option<&kentos_extension_host::Registry>,
) -> Form<'a, Message> {
    use kentos_extensions::resemblance::{Known, resemblances, sentences};
    form = form.section("Karne");
    let runs = kentos_extensions::compat::compatible(&entry.compatibility, &super::host());
    form = form.field(
        "Bu KentOS'ta",
        label::body(match &runs {
            Ok(()) => "Çalışır".to_owned(),
            Err(p) => format!("Çalışmaz: {}", p.message),
        }),
    );
    // What it reads as among the installed extensions (docs/adr/8059 §14): before the review, while browsing.
    if let Some(r) = registry {
        let installed: Vec<Known> = r
            .extensions()
            .iter()
            .filter(|e| e.id != entry.id)
            .map(|e| Known {
                id: e.id.clone(),
                name: e.name.clone(),
                ..Known::default()
            })
            .collect();
        let found = resemblances(
            &kentos_extension_host::imitation::of_entry(entry),
            &installed,
        );
        let (same, near): (Vec<_>, Vec<_>) = found.into_iter().partition(|x| x.exact);
        if !same.is_empty() {
            form = form.wide(Banner::warning(format!(
                "Kurulu bir eklentiyi taklit ediyor olabilir. {}",
                sentences(&same).join(" ")
            )));
        }
        if !near.is_empty() {
            form = form.wide(Banner::info(sentences(&near).join(" ")));
        }
    }
    form = form.field(
        "Python",
        label::body(if entry.python_packages.is_empty() {
            "Paket kurmaz".to_owned()
        } else {
            format!(
                "{} paket: {}",
                entry.python_packages.len(),
                entry.python_packages.join(", ")
            )
        }),
    );
    let hosts: Vec<&str> = entry
        .requested_capabilities
        .iter()
        .filter(|r| r.id == kentos_extensions::manifest::Capability::Network)
        .flat_map(|r| r.hosts.iter().map(String::as_str))
        .collect();
    let network = entry
        .requested_capabilities
        .iter()
        .any(|r| r.id == kentos_extensions::manifest::Capability::Network);
    form = form.field(
        "İnternet",
        label::body(match (network, hosts.is_empty()) {
            (false, _) => "Bağlanmaz".to_owned(),
            (true, true) => "Bağlanır".to_owned(),
            (true, false) => format!("Bağlanır: {}", hosts.join(", ")),
        }),
    );
    if entry
        .requested_capabilities
        .iter()
        .any(|r| r.sends_data_to_ai == Some(true))
    {
        form = form.field(
            "Yapay zekâ",
            label::body("Verinizi dış bir yapay zekâ servisine gönderir"),
        );
    }
    form.field(
        "Örnekler",
        label::body(match entry.examples {
            0 => "Örneği yok".to_owned(),
            n => format!("{n} örnek (Örnekleri çalıştır ve kentos kek test çalıştırır)"),
        }),
    )
}

/// The Python packages the package installs (docs/adr/8057 §81): on a first install one line of them all; on an update
/// what changed, line by line, and how many did not.
fn python_packages<'a>(
    mut form: Form<'a, Message>,
    lines: &[kentos_extension_host::packages::PackageLine],
) -> Form<'a, Message> {
    if lines.is_empty() {
        return form;
    }
    let words = |l: &kentos_extension_host::packages::PackageLine| {
        let source = l
            .source
            .as_ref()
            .map(|s| format!(" ({s})"))
            .unwrap_or_default();
        match (l.change, &l.before) {
            (Change::Added, _) => format!("{} {}{source} · YENİ", l.name, l.version),
            (Change::Changed, Some(b)) if *b == l.version => {
                format!(
                    "{} {}{source} · aynı sürüm, başka dosyalar",
                    l.name, l.version
                )
            }
            (Change::Changed, Some(b)) if b.contains("://") => {
                format!(
                    "{} {} · kaynağı değişti: {b} yerine{source}",
                    l.name, l.version
                )
            }
            (Change::Changed, Some(b)) => {
                format!("{} {b} → {}{source} · DEĞİŞTİ", l.name, l.version)
            }
            (Change::Removed, _) => format!("{} {} · artık kurmuyor", l.name, l.version),
            _ => format!("{} {}{source}", l.name, l.version),
        }
    };
    if lines.iter().all(|l| l.change == Change::Asked) {
        let all: Vec<String> = lines.iter().map(words).collect();
        return form.wide(label::caption(format!(
            "Kuracağı Python paketleri ({}): {}.",
            lines.len(),
            all.join(", ")
        )));
    }
    let kept = lines.iter().filter(|l| l.change == Change::Same).count();
    for l in lines.iter().filter(|l| l.change != Change::Same) {
        form = form.wide(label::caption(words(l)));
    }
    form.wide(label::caption(if kept == lines.len() {
        format!("Python paketleri değişmedi ({kept}).")
    } else {
        format!("{kept} Python paketi değişmedi.")
    }))
}

/// What the package's Python lock means on this computer (docs/adr/8057 §94): a computer it does not support, the
/// packages built here from their sources, the ones that do not install here. Said before Kur: a build runs the
/// package's own code here.
fn on_this_computer<'a>(
    mut form: Form<'a, Message>,
    here: &kentos_extensions::python_builds::OnComputer,
) -> Form<'a, Message> {
    use kentos_extensions::python_builds::Need;
    let t = &here.target;
    let computer = format!(
        "{} {}, Python {}.{}",
        t.os,
        t.machine.id(),
        t.python.0,
        t.python.1
    );
    if !here.supported {
        return form.wide(Banner::warning(format!(
            "Eklentinin Python kilidi bu bilgisayarı ({computer}) desteklemiyor: Python ortamı burada hazırlanamaz, \
             Python katkıları çalışmaz. Formlar, veri kaynakları ve şerit düğmeleri Python'suz çalışır."
        )));
    }
    let named = |need: Need| -> Vec<String> {
        here.unwheeled
            .iter()
            .filter(|u| u.needs.iter().any(|(_, n)| *n == need))
            .map(|u| format!("{} {}", u.name, u.version))
            .collect()
    };
    let built = named(Need::Source);
    if !built.is_empty() {
        form = form.wide(Banner::warning(format!(
            "Bu bilgisayar ({computer}) için hazır kurulum dosyası (wheel) olmayan paketler kaynağından derlenecek: \
             {}. Derleme, paketin kendi derleme betiğini bu bilgisayarda sizin yetkilerinizle çalıştırır, kilitte \
             olmayan derleme araçlarını indirir ve derleyici isteyebilir; derlenemezse Python ortamı hazırlanamaz.",
            built.join(", ")
        )));
    }
    let nothing = named(Need::Nothing);
    if !nothing.is_empty() {
        form = form.wide(Banner::warning(format!(
            "Bu bilgisayarda ({computer}) kurulamayacak paketler: {} (ne hazır kurulum dosyası ne kaynağı var). \
             Python ortamı burada hazırlanamaz.",
            nothing.join(", ")
        )));
    }
    form
}

fn review_form<'a>(p: &'a Pending, manifest: Option<&'a Manifest>) -> Element<'a, Message> {
    use kentos_extensions::resemblance::sentences;
    let r = &p.review;
    let mut form = Form::new().label_width(120.0);
    // What it reads as, first (docs/adr/8059 §14): an imitation a warning to answer, a resemblance said.
    let (imitations, near): (Vec<_>, Vec<_>) = r.resemblances.iter().partition(|x| x.exact);
    if !imitations.is_empty() {
        let imitations: Vec<_> = imitations.into_iter().cloned().collect();
        form = form
            .wide(Banner::warning(format!(
                "Başka bir eklentiyi taklit ediyor olabilir. {} Taklit paketler kullanıcıyı yanıltmak için yapılır: \
                 nereden geldiğinden emin değilseniz kurmayın.",
                sentences(&imitations).join(" ")
            )))
            .wide(words::check(
                p.accept_imitation,
                "Benzerliği okudum, yine de kur",
                Some(msg(Event::AcceptImitation(!p.accept_imitation))),
            ));
    }
    // Another publisher than the installed version's (docs/adr/8057 §126), first too: the extension may have changed
    // hands, or its id been taken.
    if let Some(change) = &r.publisher_change {
        let named = |p: &Option<String>| {
            p.as_ref().map_or_else(
                || "yayımcısı belirtilmemiş".to_owned(),
                |id| format!("“{id}”"),
            )
        };
        form = form
            .wide(Banner::warning(format!(
                "Yayımcısı değişti: kurulu sürüm {}, bu paket {}. Eklentinin sahibi değişmiş ya da kimliği başkasınca \
                 kullanılmış olabilir: yeni yayımcıyı tanımıyorsanız güncellemeyin.",
                named(&change.before),
                named(&change.after)
            )))
            .wide(words::check(
                p.accept_publisher,
                "Yayımcının değiştiğini okudum, yine de kur",
                Some(msg(Event::AcceptPublisher(!p.accept_publisher))),
            ));
    }
    // A Python package named a letter from a well-known one's (docs/adr/8057 §81), first too: its code would run.
    for l in r
        .python_packages
        .iter()
        .filter(|l| l.change != Change::Removed)
    {
        if let Some(known) = l.resembles {
            form = form.wide(Banner::warning(format!(
                "“{}” Python paketinin adı tanınmış “{known}” paketininkine çok benziyor: doğru paket olduğundan emin \
                 olun (yazım hatası taklidi ya da yapay zekânın uydurduğu bir ad olabilir).",
                l.name
            )));
        }
    }
    if !near.is_empty() {
        let near: Vec<_> = near.into_iter().cloned().collect();
        form = form.wide(Banner::info(format!(
            "{} Aynı eklenti sanmayın.",
            sentences(&near).join(" ")
        )));
    }
    if let Some(m) = manifest {
        form = form.section("Paket");
        // Retired by its publisher: said before the user decides to install it (§119).
        if let Some(d) = &m.deprecation {
            form = form.wide(Banner::warning(retired_words(d, None).0));
        }
        form = form.wide(label::body(m.summary.clone()));
        if let Some(d) = &m.description {
            form = form.wide(label::caption(d.clone()));
        }
        form = form
            .field("Tür", label::body(kind_words(m)))
            .field("Programlar", label::body(modules(&m.modules)))
            .field("Yayımcı", label::body(m.authors.join(", ")));
        // An agent wrote it (docs/adr/8057 §76, plan D17): said before the user decides, as a plain fact.
        if let Some(g) = &m.generated {
            // Only what is known: a catalog may have reviewed it, the workshop's own banner says where it comes from.
            form = form.field("Yazan", label::body(g.words())).wide(Banner::info(
                "Bu eklentiyi bir yapay zekâ ajanı yazdı. İstediği yetenekleri okuyup karar verin: kurulursa kodu \
                 sizin haklarınızla çalışır.",
            ));
        }
        form = form.field("Lisans", label::body(m.license.clone())).field(
            "Kaynak",
            label::body(format!(
                "{} — {}",
                p.source.kind.words(),
                // A working folder is where its reloads come from; the package made of it is a passing file.
                if p.source.kind == kentos_extension_host::store::SourceKind::DeveloperFolder {
                    &p.source.location
                } else {
                    &p.file
                }
            )),
        );
        if let Some((version, _)) = &r.installed {
            form = form.field("Kurulu sürüm", label::body(version.clone()));
        }
        // What installing from the agents' workshop allows, said before the user decides (docs/adr/8057 §22).
        if p.source.kind == kentos_extension_host::store::SourceKind::DeveloperFolder {
            form = form.wide(Banner::info(format!(
                "Atölyeden kuruluyor: kurulduktan sonra {} değişiklikleri bu klasörden uygulama kapanmadan \
                 yükleyebilir; her yüklemede size bildirilir. Yeni bir yetenek isterse yeniden sizin incelemenize \
                 gelir.",
                p.agent.as_deref().unwrap_or("onu yazan ajan")
            )));
        }
    }
    for refusal in [&r.incompatible, &r.policy, &r.revoked]
        .into_iter()
        .flatten()
    {
        form = form.wide(Banner::warning(refusal.clone()));
    }
    if let Some(cycle) = &r.cycle {
        form = form.wide(Banner::warning(format!(
            "Bağımlılık döngüsü: {}.",
            cycle.join(" → ")
        )));
    }
    if r.source_conflict {
        let from = r
            .installed
            .as_ref()
            .map(|(_, s)| s.kind.words())
            .unwrap_or("başka bir");
        form = form
            .wide(Banner::warning(format!(
                "Bu eklenti {from} kaynağından kurulu; bu paket {} kaynağından.",
                p.source.kind.words()
            )))
            .wide(words::check(
                p.replace_source,
                "Kurulu olanın yerine bu kaynaktakini kullan",
                Some(msg(Event::ReplaceSource(!p.replace_source))),
            ));
    }
    if !r.dependencies.is_empty() {
        form = form.section("Bağımlılıklar");
        for d in &r.dependencies {
            let mark = if d.met { "✓" } else { "✗" };
            form = form.wide(label::caption(format!(
                "{mark} {} {} — {}",
                d.id, d.versions, d.note
            )));
        }
    }
    if !r.capabilities.is_empty() {
        form = form.section("İstediği yetenekler");
        for c in &r.capabilities {
            let mut change = match c.change {
                Change::Added => " · YENİ",
                Change::Changed if c.wider => " · GENİŞLEDİ",
                Change::Changed => " · DEĞİŞTİ",
                Change::Removed => " · artık istemiyor",
                Change::Asked | Change::Same => "",
            }
            .to_owned();
            // Why a line asked as before starts ungranted (docs/adr/8057 §121).
            if matches!(c.change, Change::Same | Change::Changed)
                && p.withheld.contains(&c.capability)
            {
                change.push_str(" · önceki sürüme vermemiştiniz");
            }
            let words_line = format!(
                "{}{change}",
                capability_words(c.title, &c.reason, &c.hosts, c.sends_data_to_ai)
            );
            form = if c.change == Change::Removed {
                form.wide(label::caption(words_line))
            } else {
                let on = p.granted.contains(&c.capability);
                form.wide(words::check(
                    on,
                    words_line,
                    Some(msg(Event::Grant(c.capability, !on))),
                ))
            };
        }
        // An update takes nothing new by itself (docs/adr/8057 §121): said where it asks for more.
        if r.capabilities
            .iter()
            .any(|c| c.change == Change::Added || c.wider)
        {
            form = form.wide(label::caption(
                "Güncelleme yeni ya da genişleyen bir yeteneği kendiliğinden almaz: vermek için işaretleyin.",
            ));
        }
        let left_out: Vec<&'static str> = r
            .capabilities
            .iter()
            .filter(|c| c.change != Change::Removed && !p.granted.contains(&c.capability))
            .map(|c| c.title)
            .collect();
        if !left_out.is_empty() {
            form = form.wide(label::caption(format!(
                "İzin vermediğiniz yeteneğe bağlı katkılar kurulur ama çalışmaz: {}.",
                left_out.join("; ")
            )));
        }
    }
    // Where an update runs, when that changes (PY-CLOUD-14): a system or a runtime it drops first.
    if !r.platforms.is_empty() {
        form = form.section("Çalıştığı yerler");
        for line in &r.platforms {
            form = form.wide(label::caption(line.clone()));
        }
    }
    if p.has_python {
        form = form.section("Python").wide(words::check(
            p.python,
            "Python katkılarını da kur (komutlar, araçlar, denetimler)",
            Some(msg(Event::Python(!p.python))),
        ));
        form = form.wide(label::caption(
            "Python katkıları, Python ortamı hazırlandığında çalışır; formlar, veri kaynakları ve şerit düğmeleri \
             Python'suz çalışır.",
        ));
        form = python_packages(form, &r.python_packages);
        if let Some(here) = &p.here {
            form = on_this_computer(form, here);
        }
    }
    // A package named like a well-known one is said at the top; the computers without a wheel, for this one in the
    // Python section (the lint's sentences name every computer the package says it runs on: the author's).
    let named = r.python_packages.iter().any(|l| l.resembles.is_some());
    let warnings: Vec<_> = r
        .inspection
        .warnings
        .iter()
        .filter(|w| !(named && w.code == "python_name_resembles"))
        .filter(|w| {
            p.here.is_none() || !matches!(w.code, "python_source_build" | "python_no_wheel")
        })
        .collect();
    if !warnings.is_empty() {
        form = form.section("Uyarılar");
        for w in warnings {
            form = form.wide(label::caption(w.to_string()));
        }
    }
    if let Some(text) = &p.changelog {
        form = form
            .section("Değişiklik notu")
            .wide(kentos_ui::widget::notes(text));
    }
    form.into()
}

/// A retired extension's words (docs/adr/8057 §119): its publisher's, its replacement by name when `installed` (the
/// replacement's name), else by id with the id to look for in the catalogs.
pub(crate) fn retired_words(
    d: &kentos_extensions::manifest::Deprecation,
    installed: Option<&str>,
) -> (String, Option<String>) {
    let mut words = format!(
        "Bu eklenti yayımcısınca emekliye ayrıldı: {}.",
        d.message.trim().trim_end_matches('.')
    );
    match (&d.replaced_by, installed) {
        (None, _) => (words, None),
        (Some(_), Some(name)) => {
            words.push_str(&format!(" Yerine geçen “{name}” kurulu."));
            (words, None)
        }
        (Some(next), None) => {
            words.push_str(&format!(" Yerine geçen: {next}."));
            (words, Some(next.clone()))
        }
    }
}
