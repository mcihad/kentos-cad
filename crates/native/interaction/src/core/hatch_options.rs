//! Tarama's and Çoklu tara's pattern options (docs/adr/0186 §4): Desen (D)
//! with its menu, Ölçek (Ö) and Açı (Ç), İkinci renk (R) and Ters (T) for a
//! gradient, Adalar (A), İlişkili (İ) and Yazılar (Y); the values asked in
//! the command line, and the pattern a hatch is written with. The choices
//! and the pattern are the core's (`tools::hatch`); the web's are
//! `tools/hatchOptions.ts`.

use kentos_commands::HatchPattern;
use kentos_geometry_core::tools::hatch::{
    COLOURS, Choice, Kind, Options, USER_ANGLE, USER_SPACING_MM, choice_holding, choice_named,
    choices, colour_of, pattern_of,
};
use kentos_geometry_core::tools::point_text::{parse_number, trim_white};
use kentos_native_application::geometry::contract_pattern;
use kentos_style_library::plan_hatches::{PlanHatch, plan_hatch, plan_hatches};

use crate::Vec2;
use crate::format::shortest;
use crate::log::Level;
use crate::prompt::Prompt;
use crate::tool::{Context, Memory, OptionChoice};

/// Kullanıcı tanımlı and Renk (usage review G30-36, docs/adr/9372): lines a given distance apart in the drawing (one
/// way, or both at a right angle: çift), not by Ölçek on the paper; and the hatch's own colour (none: the ribbon's, else
/// its layer's).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spaced {
    pub on: bool,
    pub double: bool,
    /// Metres between the lines.
    pub spacing: f64,
    /// 0xRRGGBB.
    pub colour: Option<u32>,
}

impl Spaced {
    pub const OFF: Spaced = Spaced {
        on: false,
        double: false,
        spacing: 1.0,
        colour: None,
    };
}

/// Kullanıcı tanımlı's names in Desen's menu and prompt.
pub const USER: &str = "Kullanıcı tanımlı";
pub const USER_DOUBLE: &str = "Kullanıcı tanımlı çift";

/// The widest Aralık: Ölçek's most (`MOST_SCALE`) of the user lines' 3 mm in the drawing.
const MOST_SPACING: f64 = MOST_SCALE * USER_SPACING_MM / 1000.0;

/// What an option asks for while it is asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asking {
    /// Kullanıcı tanımlı's Aralık, metres (docs/adr/9372).
    Spacing,
    /// Renk: the hatch's own colour (docs/adr/9372).
    OwnColour,
    Scale,
    Angle,
    Colour,
    /// Boşluk, in the line work (docs/adr/0329 §3).
    Gap,
    /// Başlangıç's point, by a click (docs/adr/0331 §2).
    Origin,
    /// Özellik al: a hatch whose pattern the next hatches take (docs/adr/0331 §2).
    Inherit,
    /// Saydamlık, a percentage (docs/adr/0332 §1).
    Transparency,
    /// Arka plan: the hatch's background colour (docs/adr/9382).
    Background,
}

/// Sıra's choices (docs/adr/0332 §1), `Memory::hatch_order`'s order: their words and the command's.
pub const ORDERS: [(&str, kentos_commands::HatchDrawOrder); 5] = [
    ("atama", kentos_commands::HatchDrawOrder::None),
    ("arkaya", kentos_commands::HatchDrawOrder::Back),
    ("öne", kentos_commands::HatchDrawOrder::Front),
    (
        "sınırın arkasına",
        kentos_commands::HatchDrawOrder::BehindBoundary,
    ),
    (
        "sınırın önüne",
        kentos_commands::HatchDrawOrder::AboveBoundary,
    ),
];

/// The next hatches' Saydamlık and Sıra as the command takes them.
pub fn look_of(m: &Memory) -> (Option<f64>, Option<kentos_commands::HatchDrawOrder>) {
    let order = ORDERS[usize::from(m.hatch_order.min(4))].1;
    (
        (m.hatch_transparency > 0.0).then_some(m.hatch_transparency),
        (order != kentos_commands::HatchDrawOrder::None).then_some(order),
    )
}

/// Saydamlık as it is said: “%40”.
fn percent(m: &Memory) -> String {
    format!("%{}", shortest((m.hatch_transparency * 100.0).round()))
}

/// Başlangıç's rules (docs/adr/0331 §2), `Memory::hatch_origin`'s order: their words and what the command takes.
pub const ORIGINS: [&str; 7] = [
    "dünya",
    "sol alt",
    "sağ alt",
    "sol üst",
    "sağ üst",
    "orta",
    "nokta",
];

/// The project's own patterns' names (docs/adr/0331 §1), in their order.
pub fn user_names(cx: &Context<'_>) -> Vec<String> {
    cx.doc
        .settings()
        .hatch_patterns
        .iter()
        .map(|d| d.name.clone())
        .collect()
}

/// The project's patterns' categories, as [`user_names`] lists them (docs/adr/9389).
pub fn user_categories(cx: &Context<'_>) -> Vec<Option<String>> {
    cx.doc
        .settings()
        .hatch_patterns
        .iter()
        .map(|d| d.category.clone())
        .collect()
}

/// The name of the pattern a hatch is written with: the project pattern chosen, else the plan legend's, else the
/// library's choice (what a success message names, as [`spec`] writes it).
pub fn chosen_name(m: &Memory, user: &[String]) -> String {
    let s = m.hatch_spaced;
    match (user_of(m, user), plan_of(m)) {
        (Some(own), _) => own.to_owned(),
        (None, Some(p)) => p.name.clone(),
        (None, None) if s.on => if s.double { USER_DOUBLE } else { USER }.to_owned(),
        (None, None) => choice(m).name,
    }
}

/// What a success message calls the pattern: a plan legend's by its name and plan (`Park alanı (UİP)`), another as
/// [`chosen_name`] names it.
pub fn chosen_title(m: &Memory, user: &[String]) -> String {
    match (user_of(m, user), plan_of(m)) {
        (None, Some(p)) => p.label(),
        _ => chosen_name(m, user),
    }
}

/// The spatial plan legend's hatch chosen (docs/adr/9382); none: the library's choice or a project pattern.
pub fn plan_of(m: &Memory) -> Option<&'static PlanHatch> {
    m.hatch_plan
        .and_then(|k| plan_hatches().get(usize::from(k)))
}

/// Chooses a plan legend's hatch with its colours (docs/adr/9382): its lines' colour as Renk (the legend's ink: the
/// drawing's), its fill as Arka plan.
fn choose_plan(m: &mut Memory, k: usize) {
    let Some(p) = plan_hatches().get(k) else {
        return;
    };
    let hex = |c: &Option<String>| {
        c.as_deref()
            .and_then(|c| u32::from_str_radix(c.trim_start_matches('#'), 16).ok())
    };
    m.hatch_plan = u16::try_from(k).ok();
    m.hatch_user = None;
    m.hatch_spaced.on = false;
    m.hatch_spaced.colour = hex(&p.color);
    m.hatch_background = hex(&p.background);
}

/// Arka plan as the command takes it, `#RRGGBB`.
pub fn background(m: &Memory) -> Option<String> {
    m.hatch_background
        .map(|c| format!("#{:06X}", c & 0xFF_FF_FF))
}

/// Arka plan's value: the colour's name or #RRGGBB, else “yok”.
fn background_words(m: &Memory) -> String {
    match background(m) {
        None => "yok".to_owned(),
        Some(hex) => COLOURS
            .iter()
            .find(|(_, h)| *h == hex)
            .map_or(hex, |(name, _)| (*name).to_owned()),
    }
}

/// The project pattern chosen, by its name; none: the library's choice.
pub fn user_of<'a>(m: &Memory, user: &'a [String]) -> Option<&'a str> {
    m.hatch_user
        .and_then(|k| user.get(usize::from(k)))
        .map(String::as_str)
}

/// Whether the pattern chosen draws lines (Ölçek, Başlangıç and Ölçekli read).
pub fn lined(m: &Memory, user: &[String]) -> bool {
    user_of(m, user).is_some()
        || plan_of(m).is_some()
        || !matches!(choice(m).kind, Kind::Solid | Kind::Gradient(_))
}

/// Başlangıç as the command takes it.
pub fn origin_spec(m: &Memory) -> Option<kentos_commands::HatchOrigin> {
    use kentos_commands::{BoxCorner as C, HatchOrigin as O};
    let corner = |corner| O::Corner {
        corner,
        across: m.hatch_origin_across,
    };
    match m.hatch_origin {
        1 => Some(corner(C::BottomLeft)),
        2 => Some(corner(C::BottomRight)),
        3 => Some(corner(C::TopLeft)),
        4 => Some(corner(C::TopRight)),
        5 => Some(corner(C::Center)),
        6 => m.hatch_origin_at.map(|p| O::Point {
            at: kentos_commands::Vec2 { x: p.x, y: p.y },
        }),
        _ => None,
    }
}

/// How the islands are taken as Adalar says (docs/adr/0329 §1): taranmaz is Dış, iç içe Normal, taranır Yok say.
pub fn island_style(m: &Memory) -> Option<kentos_commands::IslandStyle> {
    (m.hatch_islands && m.hatch_nested).then_some(kentos_commands::IslandStyle::Normal)
}

/// Adalar's word.
fn islands_word(m: &Memory) -> &'static str {
    match (m.hatch_islands, m.hatch_nested) {
        (false, _) => "taranır",
        (true, true) => "iç içe",
        (true, false) => "taranmaz",
    }
}

/// The largest Ölçek taken.
const MOST_SCALE: f64 = 10_000.0;

/// The session's choice.
pub fn choice(m: &Memory) -> Choice {
    let list = choices();
    let k = m.hatch_choice.min(list.len().saturating_sub(1));
    list.into_iter().nth(k).unwrap_or_else(|| Choice {
        name: "Dolu".into(),
        label: "Dolu".into(),
        typed: "dolu".into(),
        icon: "hatchSwatchSolid".into(),
        preview: "hatchPreviewSolid".into(),
        kind: Kind::Solid,
        class: "solid",
        group: "Genel",
    })
}

/// İkinci renk as written, `#RRGGBB`.
pub fn colour_text(m: &Memory) -> String {
    format!("#{:06X}", m.hatch_color2 & 0xFF_FF_FF)
}

/// The pattern as Tarama's command takes it (docs/adr/0254 §7): the
/// session's choice by its name, and its options. Kullanıcı tanımlı is Çizgili or Çapraz at Ölçek in the drawing: its
/// lines Aralık apart at Açı (docs/adr/9372).
pub fn spec(m: &Memory, user: &[String]) -> kentos_commands::HatchPatternSpec {
    let s = m.hatch_spaced;
    if s.on {
        return kentos_commands::HatchPatternSpec {
            name: if s.double { "Çapraz" } else { "Çizgili" }.to_owned(),
            scale: Some(s.spacing * 1000.0 / USER_SPACING_MM),
            angle: Some(m.hatch_angle - USER_ANGLE),
            second_color: Some(colour_text(m)),
            inverted: Some(m.hatch_inverted),
            basis: Some(kentos_commands::ScaleBasis::World),
            origin: origin_spec(m),
            annotative: None,
        };
    }
    let lined = lined(m, user);
    kentos_commands::HatchPatternSpec {
        name: chosen_name(m, user),
        scale: Some(m.hatch_scale),
        angle: Some(m.hatch_angle),
        second_color: Some(colour_text(m)),
        inverted: Some(m.hatch_inverted),
        basis: (lined && m.hatch_world).then_some(kentos_commands::ScaleBasis::World),
        origin: if lined { origin_spec(m) } else { None },
        annotative: (lined && m.hatch_annotative && !m.hatch_world).then_some(true),
    }
}

/// The pattern a hatch is written with at the drawing's plot scale (1:N).
pub fn pattern(m: &Memory, plot_scale: f64) -> Option<HatchPattern> {
    let s = m.hatch_spaced;
    let (choice, scale, angle) = if s.on {
        (
            usize::from(s.double),
            s.spacing * 1000.0 / (USER_SPACING_MM * plot_scale),
            m.hatch_angle - USER_ANGLE,
        )
    } else {
        (m.hatch_choice, m.hatch_scale, m.hatch_angle)
    };
    // A plan legend's families are paper millimetres (docs/adr/9382).
    if let Some(p) = plan_of(m).filter(|_| !s.on) {
        return Some(HatchPattern {
            kind: kentos_commands::HatchPatternType::Pattern,
            angle: kentos_geometry_core::geom::hatch_pattern::turn_of(angle),
            spacing: 1.0,
            name: Some(p.name.clone()),
            scale: Some(scale * plot_scale / 1000.0),
            lines: Some(p.lines.clone()),
            gradient: None,
            origin: None,
            tile: None,
        });
    }
    contract_pattern(pattern_of(&Options {
        choice,
        scale,
        angle,
        color2: colour_text(m),
        inverted: m.hatch_inverted,
        plot_scale,
    }))
}

fn on(b: bool) -> &'static str {
    if b { "açık" } else { "kapalı" }
}

/// Desen and what it reads: İkinci renk and Ters for a gradient, Ölçek for
/// lines and patterns, Açı for all but Dolu.
pub fn with_pattern_options(prompt: Prompt, m: &Memory, user: &[String]) -> Prompt {
    let c = choice(m);
    let own = user_of(m, user);
    let plan = plan_of(m);
    let library = own.is_none() && plan.is_none();
    let gradient = library && matches!(c.kind, Kind::Gradient(_));
    let solid = library && c.kind == Kind::Solid;
    let s = m.hatch_spaced;
    let name = match (own, plan) {
        (Some(o), _) => o.to_owned(),
        (None, Some(p)) => p.label(),
        (None, None) if s.on && s.double => USER_DOUBLE.to_owned(),
        (None, None) if s.on => USER.to_owned(),
        (None, None) => c.name,
    };
    let mut prompt = prompt.option_with("Desen", "D", name);
    if s.on {
        // Kullanıcı tanımlı: Aralık in the drawing for Ölçek; Açı is its lines' own (docs/adr/9372).
        prompt = prompt.option_with("Aralık", "R", format!("{} m", shortest(s.spacing)));
    } else if gradient {
        prompt = prompt
            .option_with("İkinci renk", "R", colour_text(m))
            .option_with("Ters", "T", on(m.hatch_inverted));
    } else if !solid {
        prompt = prompt.option_with("Ölçek", "Ö", shortest(m.hatch_scale));
    }
    if !solid {
        prompt = prompt.option_with("Açı", "Ç", format!("{}°", shortest(m.hatch_angle)));
    }
    // docs/adr/0331: what Ölçek is of, where the lines are anchored, Ölçekli; and Özellik al. Kullanıcı tanımlı is in
    // the drawing, not scaled: its Başlangıç alone.
    if s.on {
        prompt = prompt.option_with(
            "Başlangıç",
            "S",
            ORIGINS[usize::from(m.hatch_origin.min(6))],
        );
    } else if lined(m, user) {
        prompt = prompt
            .option_with(
                "Ölçek tabanı",
                "E",
                if m.hatch_world {
                    "çizimde"
                } else {
                    "kâğıtta"
                },
            )
            .option_with(
                "Başlangıç",
                "S",
                ORIGINS[usize::from(m.hatch_origin.min(6))],
            )
            .option_if(!m.hatch_world, "Ölçekli", "L", on(m.hatch_annotative));
    }
    prompt
        .option_with("Renk", "N", own_colour_words(m))
        .option_with("Arka plan", "P", background_words(m))
        .option_with("Saydamlık", "M", percent(m))
        .option_with("Sıra", "O", ORDERS[usize::from(m.hatch_order.min(4))].0)
        .option("Özellik al", "Z")
}

/// Adalar, İlişkili (where the hatch can follow its objects) and Yazılar. Yazılar goes right after Desen (UR-004):
/// the command line keeps its first options in sight and folds the rest into Diğer, and whether the words are
/// hatched over is what a hatch is read by.
pub fn with_region_options(prompt: Prompt, m: &Memory, tie: bool) -> Prompt {
    let mut prompt = prompt
        .option_with("Adalar", "A", islands_word(m))
        .option_if(tie, "İlişkili", "İ", on(m.hatch_assoc))
        .option_with(
            "Yazılar",
            "Y",
            if m.hatch_texts {
                "boş bırakılır"
            } else {
                "taranır"
            },
        );
    if let Some(desen) = prompt.options.iter().position(|o| o.key == "D")
        && let Some(texts) = prompt.options.pop()
    {
        prompt.options.insert(desen + 1, texts);
    }
    prompt
}

/// Renk's value: the colour's name or #RRGGBB, else “çizimdeki gibi” (the ribbon's colour, or the layer's).
fn own_colour_words(m: &Memory) -> String {
    match m.hatch_spaced.colour {
        None => "çizimdeki gibi".to_owned(),
        Some(c) => {
            let hex = format!("#{:06X}", c & 0xFF_FF_FF);
            COLOURS
                .iter()
                .find(|(_, h)| *h == hex)
                .map_or(hex, |(name, _)| (*name).to_owned())
        }
    }
}

/// The colour a hatch is written with: Renk's, else `drawn` (the ribbon's).
pub fn own_colour(m: &Memory, drawn: Option<String>) -> Option<String> {
    m.hatch_spaced
        .colour
        .map(|c| format!("#{:06X}", c & 0xFF_FF_FF))
        .or(drawn)
}

/// What a stage that asks says.
pub fn asking_prompt(label: &'static str, asking: Asking) -> Prompt {
    match asking {
        Asking::Spacing => Prompt::new(label, "çizgilerin arasını çizimde metre olarak yazın"),
        Asking::OwnColour => Prompt::new(
            label,
            "taramanın rengini yazın (#RRGGBB ya da renk adı); boş: çizimdeki gibi",
        ),
        Asking::Scale => Prompt::new(
            label,
            "desenin kâğıttaki ölçeğini yazın (1: kitaplığın büyüklüğü)",
        ),
        Asking::Angle => Prompt::new(label, "desenin açısını derece olarak yazın"),
        Asking::Gap => Prompt::new(
            label,
            "kapatılacak en büyük boşluğu metre olarak yazın (0: boşluk kapatılmaz)",
        ),
        Asking::Colour => Prompt::new(
            label,
            "ikinci rengi yazın (#RRGGBB ya da renk adı) ya da menüden seçin",
        )
        .option("İkinci renk", "R"),
        Asking::Origin => Prompt::new(
            label,
            "desenin başlangıç noktasına tıklayın ya da Y,X yazın",
        ),
        Asking::Inherit => Prompt::new(label, "özelliklerini alacağınız taramaya tıklayın"),
        Asking::Transparency => {
            Prompt::new(label, "saydamlığı yüzde olarak yazın (0: opak, en çok 90)")
        }
        Asking::Background => Prompt::new(
            label,
            "arka planın rengini yazın (#RRGGBB ya da renk adı); boş ya da yok: arka plansız",
        ),
    }
}

/// A click while Başlangıç's point or Özellik al is asked: whether it answered (docs/adr/0331 §2).
pub fn clicked(asking: &mut Option<Asking>, at: Vec2, raw: Vec2, cx: &mut Context<'_>) -> bool {
    match *asking {
        Some(Asking::Origin) => {
            cx.memory.hatch_origin = 6;
            cx.memory.hatch_origin_at = Some(at);
            *asking = None;
            true
        }
        Some(Asking::Inherit) => {
            let hatch = crate::selectable::candidates(cx, raw)
                .into_iter()
                .find_map(|s| match cx.doc.get(s) {
                    Some(kentos_commands::Entity::Hatch(h)) => Some(h.clone()),
                    _ => None,
                });
            match hatch {
                Some(h) => {
                    let user = user_names(cx);
                    let plot = cx.doc.settings().plot_scale;
                    inherit(&h, cx.memory, &user, plot);
                    *asking = None;
                    cx.say(
                        Level::Success,
                        "Taramanın deseni, ölçeği, açısı ve başlangıcı alındı.",
                    );
                }
                None => cx.say(
                    Level::Warn,
                    "Özelliklerini alacağınız bir taramaya tıklayın.",
                ),
            }
            true
        }
        _ => false,
    }
}

/// The options a hatch was made with, as near as its pattern says them (Özellik al, docs/adr/0331
/// §2): its pattern (the project's by name first), Ölçek and Açı on paper at its own scale, its origin, Ölçekli.
pub fn inherit(h: &kentos_commands::HatchEntity, m: &mut Memory, user: &[String], plot_scale: f64) {
    use kentos_commands::HatchPatternType as T;
    let p = &h.pattern;
    let at = h.annotative.as_ref().map_or(plot_scale, |a| a.at);
    let own = (p.kind == T::Pattern)
        .then_some(p.name.as_deref())
        .flatten()
        .and_then(|n| {
            user.iter()
                .position(|u| kentos_commands::same_hatch_pattern_name(u, n))
        });
    m.hatch_user = own.and_then(|k| u16::try_from(k).ok());
    // A plan legend's by its name (docs/adr/9382).
    m.hatch_plan = if own.is_none() && p.kind == T::Pattern {
        p.name
            .as_deref()
            .and_then(plan_hatch)
            .and_then(|found| plan_hatches().iter().position(|h| h.name == found.name))
            .and_then(|k| u16::try_from(k).ok())
    } else {
        None
    };
    if own.is_none()
        && m.hatch_plan.is_none()
        && let Some(k) = choice_of(p)
    {
        m.hatch_choice = k;
    }
    // Its background (docs/adr/9382).
    m.hatch_background = h
        .base
        .look
        .background
        .as_deref()
        .and_then(|c| u32::from_str_radix(c.trim_start_matches('#'), 16).ok());
    let metres = at / 1000.0;
    let scale = match p.kind {
        T::Pattern => p.scale.unwrap_or(metres) / metres,
        T::Lines | T::Cross => {
            p.spacing / (kentos_geometry_core::tools::hatch::USER_SPACING_MM * metres)
        }
        _ => 1.0,
    };
    if scale.is_finite() && scale > 0.0 && scale <= MOST_SCALE {
        m.hatch_scale = scale;
    }
    m.hatch_angle = match p.kind {
        T::Lines | T::Cross => p.angle - kentos_geometry_core::tools::hatch::USER_ANGLE,
        T::Solid => 0.0,
        _ => p.angle,
    };
    if let Some(g) = &p.gradient {
        m.hatch_color2 =
            u32::from_str_radix(g.color2.trim_start_matches('#'), 16).unwrap_or(0xFF_FF_FF);
        m.hatch_inverted = g.inverted;
    }
    m.hatch_world = false;
    m.hatch_annotative = h.annotative.is_some();
    match p.origin {
        Some(o) => {
            m.hatch_origin = 6;
            m.hatch_origin_at = Some(Vec2::new(o.x, o.y));
        }
        None => m.hatch_origin = 0,
    }
    // Its transparency too (docs/adr/0332 §1).
    m.hatch_transparency = h.base.look.transparency.unwrap_or(0.0);
}

/// The options' keys: whether `key` was one of them (a key that asks for a
/// value starts asking it). `tie`: İlişkili is offered.
pub fn option(key: &str, tie: bool, asking: &mut Option<Asking>, cx: &mut Context<'_>) -> bool {
    let user = user_names(cx);
    let own = user_of(cx.memory, &user).is_some();
    let plan = plan_of(cx.memory).is_some();
    let kind = choice(cx.memory).kind;
    let gradient = !own && !plan && matches!(kind, Kind::Gradient(_));
    let solid = !own && !plan && kind == Kind::Solid;
    let lined = lined(cx.memory, &user);
    let m = &mut *cx.memory;
    let spaced = m.hatch_spaced.on;
    match key {
        // Desen: the library's next; a project pattern chosen goes back to the library's; Kullanıcı tanımlı to the
        // library's next.
        "D" if own => m.hatch_user = None,
        "D" if plan => m.hatch_plan = None,
        "D" => {
            m.hatch_spaced.on = false;
            m.hatch_choice = (m.hatch_choice + 1) % choices().len();
        }
        "R" if spaced => *asking = Some(Asking::Spacing),
        "N" => *asking = Some(Asking::OwnColour),
        "P" => *asking = Some(Asking::Background),
        "Ö" if !gradient && !solid && !spaced => *asking = Some(Asking::Scale),
        "Ç" if !solid => *asking = Some(Asking::Angle),
        "E" if lined && !spaced => {
            m.hatch_world = !m.hatch_world;
            if m.hatch_world {
                m.hatch_annotative = false;
            }
        }
        // Başlangıç: dünya → sol alt → … → orta → nokta (asked by a click) → dünya.
        "S" if lined => {
            m.hatch_origin = (m.hatch_origin + 1) % 7;
            if m.hatch_origin == 6 {
                *asking = Some(Asking::Origin);
            }
        }
        "L" if lined && !m.hatch_world && !spaced => m.hatch_annotative = !m.hatch_annotative,
        "Z" => *asking = Some(Asking::Inherit),
        "M" => *asking = Some(Asking::Transparency),
        "O" => m.hatch_order = (m.hatch_order + 1) % 5,
        "R" if gradient => *asking = Some(Asking::Colour),
        "T" if gradient => m.hatch_inverted = !m.hatch_inverted,
        // taranmaz → taranır → iç içe → taranmaz.
        "A" => {
            (m.hatch_islands, m.hatch_nested) = match (m.hatch_islands, m.hatch_nested) {
                (true, false) => (false, false),
                (false, _) => (true, true),
                (true, true) => (true, false),
            }
        }
        "İ" if tie => m.hatch_assoc = !m.hatch_assoc,
        "Y" => m.hatch_texts = !m.hatch_texts,
        _ => return false,
    }
    true
}

/// A value typed for what is asked: whether it was taken (a wrong one is
/// said and asked again).
pub fn answer(asking: &mut Option<Asking>, text: &str, cx: &mut Context<'_>) -> bool {
    let Some(what) = *asking else {
        return false;
    };
    let t = trim_white(text);
    match what {
        Asking::Spacing => match parse_number(t) {
            Some(n) if n > 0.0 && n <= MOST_SPACING => {
                cx.memory.hatch_spaced.spacing = n;
                *asking = None;
            }
            _ => cx.say(
                Level::Warn,
                format!(
                    "Aralık sıfırdan büyük, en çok {} m bir sayı olmalı; “{t}” yazıldı.",
                    shortest(MOST_SPACING)
                ),
            ),
        },
        Asking::OwnColour => {
            let f = t.to_lowercase();
            if t.is_empty() || f == "çizimdeki gibi" || f == "katmana göre" {
                cx.memory.hatch_spaced.colour = None;
                *asking = None;
            } else if let Some(c) = colour_of(t) {
                cx.memory.hatch_spaced.colour = u32::from_str_radix(&c[1..], 16).ok();
                *asking = None;
            } else {
                cx.say(
                    Level::Warn,
                    format!("Renk #RRGGBB biçiminde ya da bir renk adı olmalı (kırmızı, yeşil …); “{t}” yazıldı."),
                );
            }
        }
        Asking::Scale => match parse_number(t) {
            Some(n) if n > 0.0 && n <= MOST_SCALE => {
                cx.memory.hatch_scale = n;
                *asking = None;
            }
            _ => cx.say(
                Level::Warn,
                format!("Ölçek sıfırdan büyük, en çok {} bir sayı olmalı; “{t}” yazıldı.", shortest(MOST_SCALE)),
            ),
        },
        Asking::Angle => match parse_number(t) {
            Some(n) if n.is_finite() => {
                cx.memory.hatch_angle = n;
                *asking = None;
            }
            _ => cx.say(Level::Warn, format!("Açı derece olarak bir sayı olmalı; “{t}” yazıldı.")),
        },
        Asking::Gap => match parse_number(t) {
            Some(n) if (0.0..=kentos_commands::MAX_HATCH_GAP).contains(&n) => {
                cx.memory.hatch_gap = n;
                *asking = None;
            }
            _ => cx.say(
                Level::Warn,
                format!("Boşluk 0 ile 1000 m arasında bir sayı olmalı; “{t}” yazıldı."),
            ),
        },
        Asking::Origin => match cx.typed_point(t, None, None) {
            Some(p) => {
                cx.memory.hatch_origin = 6;
                cx.memory.hatch_origin_at = Some(p);
                *asking = None;
            }
            None => cx.say(Level::Warn, format!("Başlangıç noktası Y,X olarak yazılmalı; “{t}” yazıldı.")),
        },
        Asking::Inherit => cx.say(Level::Warn, "Özelliklerini alacağınız taramaya tıklayın; Esc vazgeçer."),
        Asking::Background => {
            let f = t.to_lowercase();
            if t.is_empty() || f == "yok" {
                cx.memory.hatch_background = None;
                *asking = None;
            } else if let Some(c) = colour_of(t) {
                cx.memory.hatch_background = u32::from_str_radix(&c[1..], 16).ok();
                *asking = None;
            } else {
                cx.say(
                    Level::Warn,
                    format!("Arka plan #RRGGBB biçiminde ya da bir renk adı olmalı (beyaz, yeşil …); “{t}” yazıldı."),
                );
            }
        }
        Asking::Transparency => match parse_number(t.trim_start_matches('%')) {
            Some(n) if (0.0..=90.0).contains(&n) => {
                cx.memory.hatch_transparency = n / 100.0;
                *asking = None;
            }
            _ => cx.say(
                Level::Warn,
                format!("Saydamlık yüzde olarak 0 ile 90 arasında bir sayı olmalı; “{t}” yazıldı."),
            ),
        },
        Asking::Colour => match colour_of(t) {
            Some(c) => {
                cx.memory.hatch_color2 = u32::from_str_radix(&c[1..], 16).unwrap_or(0xFF_FF_FF);
                *asking = None;
            }
            None => cx.say(
                Level::Warn,
                format!("İkinci renk #RRGGBB biçiminde ya da bir renk adı olmalı (beyaz, siyah, kırmızı …); “{t}” yazıldı."),
            ),
        },
    }
    true
}

/// A pattern's name typed while nothing is asked (“ansi31”, “dolu”): whether it was one.
pub fn typed_choice(text: &str, cx: &mut Context<'_>) -> bool {
    // Kullanıcı tanımlı, one way or both (docs/adr/9372): Çizgili or Çapraz with Aralık in the drawing.
    let folded = trim_white(text).to_lowercase().replace(' ', "");
    if folded == "kullanıcı"
        || folded == "kullanıcıtanımlı"
        || folded == "kullanıcıçift"
        || folded == "kullanıcıtanımlıçift"
    {
        let double = folded.ends_with("çift");
        cx.memory.hatch_spaced.on = true;
        cx.memory.hatch_spaced.double = double;
        cx.memory.hatch_choice = usize::from(double);
        cx.memory.hatch_user = None;
        cx.memory.hatch_plan = None;
        return true;
    }
    cx.memory.hatch_spaced.on = false;
    // A project pattern of the name first, as the command finds it (docs/adr/0331 §1).
    let user = user_names(cx);
    if let Some(k) = user
        .iter()
        .position(|u| kentos_commands::same_hatch_pattern_name(u, trim_white(text)))
    {
        cx.memory.hatch_user = u16::try_from(k).ok();
        cx.memory.hatch_plan = None;
        return true;
    }
    // The library's name, a plan legend's name, a part of a library name (“çelik”, docs/adr/9372), a part of a
    // legend's name (“yeşil”, docs/adr/9382).
    let library = |cx: &mut Context<'_>, k: usize| {
        cx.memory.hatch_choice = k;
        cx.memory.hatch_user = None;
        cx.memory.hatch_plan = None;
        true
    };
    if let Some(k) = choice_named(text) {
        return library(cx, k);
    }
    if let Some(k) = plan_hatch(trim_white(text))
        .and_then(|found| plan_hatches().iter().position(|h| h.name == found.name))
    {
        choose_plan(cx.memory, k);
        return true;
    }
    if let Some(k) = choice_holding(text) {
        return library(cx, k);
    }
    match plan_holding(text) {
        Some(k) => {
            choose_plan(cx.memory, k);
            true
        }
        None => false,
    }
}

/// The first plan legend whose name holds `word` (its case aside, Turkish), from three letters (docs/adr/9382).
fn plan_holding(word: &str) -> Option<usize> {
    // Turkish capitals first (İ → i, I → ı), then the dotted and the dotless i alike.
    let fold = |s: &str| -> String {
        s.trim()
            .chars()
            .map(|c| match c {
                'İ' => 'i',
                'I' => 'ı',
                c => c,
            })
            .collect::<String>()
            .to_lowercase()
            .replace('ı', "i")
    };
    let w = fold(word);
    if w.chars().count() < 3 {
        return None;
    }
    plan_hatches()
        .iter()
        .position(|h| fold(&h.label()).contains(&w))
}

/// A group's title in a menu: an entry without a value.
fn header(title: &str) -> OptionChoice {
    OptionChoice {
        label: title.to_owned(),
        typed: String::new(),
        icon: None,
        preview: None,
        checked: false,
        command: None,
    }
}

/// Desen's menu (docs/adr/0186 §4, 9372): the choices by their groups (Genel with Kullanıcı tanımlı, ANSI, ISO,
/// TS 5319, Degrade), the project's own under Proje, and Desenleri yönet….
fn pattern_menu(
    m: &Memory,
    user: &[String],
    categories: &[Option<String>],
    own: Option<&str>,
) -> Vec<OptionChoice> {
    let s = m.hatch_spaced;
    let mut out = Vec::new();
    // The groups in this order, each choice in its own order (the menu chooses by name, not by place).
    let all = choices();
    let plan = plan_of(m).map(|p| p.name.as_str());
    for group in ["Genel", "ANSI", "ISO", "TS 5319", "Degrade"] {
        // The spatial plan legends before the gradients, by their plans (docs/adr/9382).
        if group == "Degrade" {
            out.extend(plan_menu(own.or(plan)));
        }
        let mut first = true;
        for (k, c) in all.iter().enumerate().filter(|(_, c)| c.group == group) {
            if first {
                out.push(header(group));
                first = false;
            }
            out.push(OptionChoice {
                label: c.label.clone(),
                typed: c.typed.clone(),
                icon: Some(icon_name(&c.icon)),
                preview: Some(icon_name(&c.preview)),
                checked: own.is_none() && plan.is_none() && !s.on && k == m.hatch_choice,
                command: None,
            });
        }
        // Kullanıcı tanımlı closes Genel.
        if group == "Genel" {
            out.extend(user_defined(s, own));
        }
    }
    // The project's own, after the library's (docs/adr/0331 §1), by their categories (docs/adr/9389): those of none
    // under Proje first, then each category under Proje › its parts, in the order first met.
    let mut groups: Vec<(Option<&str>, Vec<&String>)> = Vec::new();
    for (k, name) in user.iter().enumerate() {
        let category = categories.get(k).and_then(|c| c.as_deref());
        match groups.iter_mut().find(|(c, _)| *c == category) {
            Some(group) => group.1.push(name),
            None => groups.push((category, vec![name])),
        }
    }
    groups.sort_by_key(|(c, _)| c.is_some());
    for (category, names) in groups {
        out.push(header(&category.map_or_else(
            || "Proje".to_owned(),
            |c| format!("Proje › {}", c.replace('/', " › ")),
        )));
        out.extend(names.into_iter().map(|name| OptionChoice {
            label: format!("{name} (proje)"),
            typed: name.clone(),
            icon: Some("hatchPatterns"),
            preview: None,
            checked: own == Some(name.as_str()),
            command: None,
        }));
    }
    out.push(OptionChoice {
        label: "Desenleri yönet…".to_owned(),
        typed: String::new(),
        icon: Some("hatchPatterns"),
        preview: None,
        checked: false,
        command: Some("hatchPatterns.manage"),
    });
    out
}

/// The spatial plan legends' hatches under Mekânsal plan · UİP, NİP, ÇDP, MSP (docs/adr/9382), each with its sample.
fn plan_menu(chosen: Option<&str>) -> Vec<OptionChoice> {
    let mut out = Vec::new();
    for plan in ["UİP", "NİP", "ÇDP", "MSP"] {
        let mut first = true;
        for h in plan_hatches().iter().filter(|h| h.plan == plan) {
            if first {
                out.push(header(&format!("Mekânsal plan · {plan}")));
                first = false;
            }
            out.push(OptionChoice {
                label: h.label(),
                typed: h.name.clone(),
                icon: Some(icon_name(&format!("hatchSwatch{}", h.name))),
                preview: Some(icon_name(&format!("hatchPreview{}", h.name))),
                checked: chosen == Some(h.name.as_str()),
                command: None,
            });
        }
    }
    out
}

/// Kullanıcı tanımlı's two entries.
fn user_defined(s: Spaced, own: Option<&str>) -> [OptionChoice; 2] {
    let entry = |label: &str, typed: &str, double: bool| OptionChoice {
        label: format!("{label} (aralık çizimde)"),
        typed: typed.to_owned(),
        icon: Some(if double {
            "hatchSwatchCross"
        } else {
            "hatchSwatchLines"
        }),
        preview: Some(if double {
            "hatchPreviewCross"
        } else {
            "hatchPreviewLines"
        }),
        checked: own.is_none() && s.on && s.double == double,
        command: None,
    };
    [
        entry(USER, "kullanıcı", false),
        entry(USER_DOUBLE, "kullanıcıçift", true),
    ]
}

/// Desen's and İkinci renk's menus.
pub fn choices_of(
    key: &str,
    m: &Memory,
    user: &[String],
    categories: &[Option<String>],
) -> Vec<OptionChoice> {
    let own = user_of(m, user);
    match key {
        "D" => pattern_menu(m, user, categories, own),
        "S" => [
            "Dünya başlangıcı",
            "Sol alt",
            "Sağ alt",
            "Sol üst",
            "Sağ üst",
            "Orta",
            "Nokta…",
        ]
        .iter()
        .zip(ORIGINS)
        .enumerate()
        .map(|(k, (label, typed))| OptionChoice {
            label: (*label).to_owned(),
            typed: typed.to_owned(),
            icon: None,
            preview: None,
            checked: usize::from(m.hatch_origin) == k,
            command: None,
        })
        .collect(),
        "O" => [
            "Atama",
            "Arkaya gönder",
            "Öne getir",
            "Sınırın arkasına",
            "Sınırın önüne",
        ]
        .iter()
        .zip(ORDERS)
        .enumerate()
        .map(|(k, (label, (typed, _)))| OptionChoice {
            label: (*label).to_owned(),
            typed: typed.to_owned(),
            icon: None,
            preview: None,
            checked: usize::from(m.hatch_order) == k,
            command: None,
        })
        .collect(),
        "R" => {
            let now = colour_text(m);
            COLOURS
                .iter()
                .map(|(name, hex)| OptionChoice {
                    label: format!("{name} ({hex})"),
                    typed: name.to_lowercase(),
                    icon: None,
                    preview: None,
                    checked: *hex == now,
                    command: None,
                })
                .collect()
        }
        _ => Vec::new(),
    }
}

/// One of the menus' entries chosen: whether it was taken.
pub fn choose(key: &str, typed: &str, asking: &mut Option<Asking>, cx: &mut Context<'_>) -> bool {
    match key {
        "D" => typed_choice(typed, cx),
        "S" => match ORIGINS.iter().position(|o| *o == typed) {
            Some(k) => {
                cx.memory.hatch_origin = k as u8;
                *asking = (k == 6).then_some(Asking::Origin);
                true
            }
            None => false,
        },
        "R" => match colour_of(typed) {
            Some(c) => {
                cx.memory.hatch_color2 = u32::from_str_radix(&c[1..], 16).unwrap_or(0xFF_FF_FF);
                *asking = None;
                true
            }
            None => false,
        },
        "O" => match ORDERS.iter().position(|(w, _)| *w == typed) {
            Some(k) => {
                cx.memory.hatch_order = k as u8;
                true
            }
            None => false,
        },
        _ => false,
    }
}

/// A hatch's pattern given another of Desen's choices in Öznitelikler
/// (docs/adr/0186 §7): its own Ölçek and Açı carried over as the tool's
/// (a pattern's scale or user lines' spacing on the paper, user lines' turn
/// past 45°), its gradient's colour and way.
pub fn rechosen(p: &HatchPattern, choice: usize, plot_scale: f64) -> Option<HatchPattern> {
    use kentos_commands::HatchPatternType as T;
    let metres = plot_scale / 1000.0;
    let scale = match p.kind {
        T::Pattern => p.scale.unwrap_or(metres) / metres,
        T::Lines | T::Cross => {
            p.spacing / (kentos_geometry_core::tools::hatch::USER_SPACING_MM * metres)
        }
        _ => 1.0,
    };
    let angle = match p.kind {
        T::Lines | T::Cross => p.angle - kentos_geometry_core::tools::hatch::USER_ANGLE,
        T::Solid => 0.0,
        _ => p.angle,
    };
    let g = p.gradient.as_ref();
    contract_pattern(pattern_of(&Options {
        choice,
        scale: if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        },
        angle,
        color2: g.map_or_else(|| "#FFFFFF".to_owned(), |g| g.color2.clone()),
        inverted: g.is_some_and(|g| g.inverted),
        plot_scale,
    }))
}

/// The choice a hatch's pattern is: its library name, else its kind's.
pub fn choice_of(p: &HatchPattern) -> Option<usize> {
    use kentos_commands::HatchPatternType as T;
    let list = choices();
    match p.kind {
        T::Pattern => p.name.as_deref().and_then(choice_named),
        T::Gradient => {
            let shape = p.gradient.as_ref().map(|g| g.shape);
            list.iter().position(|c| match (c.kind, shape) {
                (Kind::Gradient(s), Some(kentos_commands::GradientShape::Linear)) => s == "linear",
                (Kind::Gradient(s), Some(kentos_commands::GradientShape::Cylinder)) => {
                    s == "cylinder"
                }
                (Kind::Gradient(s), Some(kentos_commands::GradientShape::Spherical)) => {
                    s == "spherical"
                }
                _ => false,
            })
        }
        T::Lines => Some(0),
        T::Cross => Some(1),
        T::Solid => Some(2),
    }
}

/// A choice's icon or wide sample by its name, as the menus take them (`&'static str`).
pub fn icon_name(name: &str) -> &'static str {
    static NAMES: std::sync::OnceLock<Vec<&'static str>> = std::sync::OnceLock::new();
    NAMES
        .get_or_init(|| {
            choices()
                .into_iter()
                .flat_map(|c| [c.icon, c.preview])
                .chain(plan_hatches().iter().flat_map(|h| {
                    [
                        format!("hatchSwatch{}", h.name),
                        format!("hatchPreview{}", h.name),
                    ]
                }))
                .map(|n| &*Box::leak(n.into_boxed_str()))
                .collect()
        })
        .iter()
        .find(|n| **n == name)
        .copied()
        .unwrap_or("hatch")
}

/// A plan legend's name and plan for its pattern's name (docs/adr/9382): `Park alanı (UİP)`.
pub fn legend_label(name: &str) -> Option<String> {
    plan_hatch(name).map(PlanHatch::label)
}

/// A plan legend's background for its pattern's name (docs/adr/9382), `#RRGGBB`: what Tarama gives its hatches.
pub fn legend_background(name: &str) -> Option<String> {
    plan_hatch(name).and_then(|p| p.background.clone())
}

/// A plan legend's sample as an icon's markup, for an icon name the catalog has none of (docs/adr/9382):
/// `hatchSwatch<name>` a 20 × 20 square, `hatchPreview<name>` the menu's wide sample, both framed as the catalog's
/// samples are and drawn from the pattern's families at a millimetre a unit. None for another name.
pub fn swatch_markup(name: &str) -> Option<&'static str> {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    static MADE: OnceLock<Mutex<HashMap<String, &'static str>>> = OnceLock::new();
    let (wide, pattern) = match (
        name.strip_prefix("hatchSwatch"),
        name.strip_prefix("hatchPreview"),
    ) {
        (Some(n), _) => (false, n),
        (_, Some(n)) => (true, n),
        _ => return None,
    };
    let hatch = plan_hatches().iter().find(|h| h.name == pattern)?;
    let made = MADE.get_or_init(|| Mutex::new(HashMap::new()));
    let mut made = made.lock().ok()?;
    if let Some(markup) = made.get(name) {
        return Some(markup);
    }
    // The frame as the catalog's samples: its box, the lines inside it a unit in.
    let (x0, y0, w, h) = if wide {
        (0.5, 0.5, 45.67, 19.0)
    } else {
        (3.5, 3.5, 13.0, 13.0)
    };
    let (ix0, iy0, ix1, iy1) = (x0 + 0.5, y0 + 0.5, x0 + w - 0.5, y0 + h - 0.5);
    // The drawing's y is up, the icon's down: the ring in drawing units, the pieces turned back.
    let ring = [
        kentos_geometry_core::Vec2::new(ix0, 0.0),
        kentos_geometry_core::Vec2::new(ix1, 0.0),
        kentos_geometry_core::Vec2::new(ix1, iy1 - iy0),
        kentos_geometry_core::Vec2::new(ix0, iy1 - iy0),
    ];
    let contract = HatchPattern {
        kind: kentos_commands::HatchPatternType::Pattern,
        angle: 0.0,
        spacing: 1.0,
        name: Some(hatch.name.clone()),
        scale: Some(1.0),
        lines: Some(hatch.lines.clone()),
        gradient: None,
        origin: None,
        tile: None,
    };
    let pieces = kentos_geometry_core::geom::hatch_pattern::pattern_pieces(
        &ring,
        &[],
        &kentos_scene_query::geometry::core_pattern(&contract),
        400,
    );
    let at = |p: kentos_geometry_core::Vec2| (p.x, iy1 - p.y);
    let mut d = String::new();
    for [a, b] in &pieces.segments {
        let ((ax, ay), (bx, by)) = (at(*a), at(*b));
        d.push_str(&format!(
            "M{} {}L{} {}",
            shortest_px(ax),
            shortest_px(ay),
            shortest_px(bx),
            shortest_px(by)
        ));
    }
    for p in &pieces.dots {
        let (x, y) = at(*p);
        d.push_str(&format!(
            "M{} {}L{} {}",
            shortest_px(x - 0.3),
            shortest_px(y),
            shortest_px(x + 0.3),
            shortest_px(y)
        ));
    }
    let rx = if wide { 1.5 } else { 1.0 };
    let frame = if wide { 1.0 } else { 1.2 };
    let markup = format!(
        "<rect x=\"{x0}\" y=\"{y0}\" width=\"{w}\" height=\"{h}\" rx=\"{rx}\" stroke-width=\"{frame}\"/>{}",
        if d.is_empty() {
            String::new()
        } else {
            format!("<path d=\"{d}\" stroke-width=\"1\"/>")
        }
    );
    let leaked: &'static str = Box::leak(markup.into_boxed_str());
    made.insert(name.to_owned(), leaked);
    Some(leaked)
}

/// A coordinate of a sample to a hundredth.
fn shortest_px(v: f64) -> String {
    shortest((v * 100.0).round() / 100.0)
}
