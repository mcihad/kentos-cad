//! What a move into the project's system says of its objects' Zs (docs/adr/9407 decision 32), as the import window
//! offers it: Nesnelerin kotları and Z'ler side by side, the command's words by the window's choices, and a line of what
//! becomes of the Zs. The command decides; the window only answers what it asks.

use iced::widget::{container, row};
use iced::{Element, Fill};
use kentos_commands::{HeightKind, HeightReference, ZMove, ZWay, ZsMoved};
use kentos_ui::widget::select::{Choice, Select};

use crate::app::{App, Message};
use crate::exchange::words;

pub const HEIGHTS: &str = "Nesnelerin kotları";
pub const ZS: &str = "Z'ler";
pub const TURN: &str = "Çevrilsin";
pub const DROP: &str = "Bırakılsın";
const UNSAID: &str = "Belirtilmemiş";
const ELLIPSOIDAL: &str = "Elipsoit yüksekliği";
const AS_PROJECT: &str = "Projeninkiyle aynı";

/// The refusals of the heights' rule: the window then offers what the Zs are and the answer.
const CODES: [&str; 6] = [
    "vertical_datum",
    "heights_unknown",
    "geoid_required",
    "geoid_missing",
    "vertical_unsupported",
    "invalid_heights",
];

/// Whether a command's refusal is the heights' rule's: the window then offers the two choices.
pub fn asks(code: &str) -> bool {
    CODES.contains(&code)
}

/// What the window answers: the objects' heights (`fromHeights`) and the answer (`z`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Answers {
    pub heights: Option<HeightReference>,
    pub z: Option<ZMove>,
}

impl Answers {
    /// The n-th of Nesnelerin kotları's choices for a project of `project`'s heights; false when there is none.
    pub fn pick_heights(&mut self, project: Option<&HeightReference>, i: usize) -> bool {
        match height_choices(project).into_iter().nth(i) {
            Some((_, h)) => {
                self.heights = h;
                true
            }
            None => false,
        }
    }
}

/// What Nesnelerin kotları offers: not said, ellipsoidal heights, and the project's own when they are orthometric
/// (the Zs then pass as they are).
pub fn height_choices(project: Option<&HeightReference>) -> Vec<(String, Option<HeightReference>)> {
    let mut out = vec![
        (UNSAID.to_owned(), None),
        (
            ELLIPSOIDAL.to_owned(),
            Some(HeightReference {
                kind: HeightKind::Ellipsoidal,
                vertical_srid: None,
                geoid: None,
            }),
        ),
    ];
    if let Some(p) = project.filter(|p| p.kind == HeightKind::Orthometric) {
        out.push((format!("{AS_PROJECT}: {}", p.title()), Some(p.clone())));
    }
    out
}

/// Where a choice of Nesnelerin kotları is, by its words or by the words before its colon (Projeninkiyle aynı).
pub fn heights_at(project: Option<&HeightReference>, item: &str) -> Result<usize, String> {
    height_choices(project)
        .iter()
        .position(|(words, _)| words == item || words.split(':').next() == Some(item))
        .ok_or_else(|| format!("“{HEIGHTS}” listesinde “{item}” yok"))
}

/// A command's words as the window says them: its inputs by the window's choices (a move's `z`, an export's `zMove`).
pub fn words(text: &str) -> String {
    let mut out = text.to_owned();
    for answer in ["z", "zMove"] {
        out = out
            .replace(&format!("({answer}: drop)"), &format!("({ZS} › {DROP})"))
            .replace(&format!("({answer}: geoid"), &format!("({ZS} › {TURN}"));
    }
    out.replace("fromHeights", &format!("“{HEIGHTS}”"))
}

/// What the move does to the Zs, before the move.
pub fn line(z: ZsMoved) -> Option<String> {
    let n = z.objects;
    Some(match z.how {
        ZWay::Kept => format!("{n} nesnenin Z'si olduğu gibi kalır: düşey datum değişmiyor."),
        ZWay::Unit => {
            format!("{n} nesnenin Z'si projenin kot birimine çevrilir: düşey datum aynı.")
        }
        ZWay::Geoid => format!(
            "{n} nesnenin Z'si çevrilir: ortometrik kot geoit modeliyle, elipsoit yüksekliği datum kaymasıyla."
        ),
        // The command's warning says it.
        ZWay::Dropped => return None,
    })
}

/// What the move does to the Zs, before an import: the drop too, since the window says no command warning before it.
pub fn import_line(z: ZsMoved) -> String {
    line(z).unwrap_or_else(|| {
        format!(
            "{} nesnenin Z'leri bırakılır ({ZS} › {DROP}); nesneler Z'siz alınır.",
            z.objects
        )
    })
}

impl App {
    /// The open drawing's heights (Proje ayarları › Kotlar ve epok): what Projeninkiyle aynı offers.
    pub(crate) fn project_heights(&self) -> Option<HeightReference> {
        self.document
            .as_ref()
            .and_then(|d| d.settings().heights.clone())
    }
}

/// Z'ler's list: Çevrilsin or Bırakılsın, none chosen until answered; each a message of the window's.
pub fn z_select<'a>(z: Option<ZMove>, on_z: fn(ZMove) -> Message) -> Element<'a, Message> {
    Select::new(
        [Choice::new(TURN), Choice::new(DROP)],
        z.map(|z| match z {
            ZMove::Geoid => 0,
            ZMove::Drop => 1,
        }),
        move |i| on_z(if i == 0 { ZMove::Geoid } else { ZMove::Drop }),
    )
    .placeholder("Seçin")
    .searchable(false)
    .into()
}

/// Nesnelerin kotları and Z'ler side by side, each choice a message of the window's.
pub fn choices<'a>(
    project: Option<&HeightReference>,
    answers: &Answers,
    on_heights: fn(usize) -> Message,
    on_z: fn(ZMove) -> Message,
) -> Element<'a, Message> {
    let offered = height_choices(project);
    let at = offered.iter().position(|(_, h)| *h == answers.heights);
    let heights = Select::new(
        offered.into_iter().map(|(words, _)| Choice::new(words)),
        at,
        on_heights,
    )
    .searchable(false);
    let z = z_select(answers.z, on_z);
    row![
        container(words::field(
            HEIGHTS,
            heights,
            Some("Z'lerin ölçüldüğü yüzey; projeninkiyle aynıysa Z'ler olduğu gibi geçer.".to_owned())
        ))
        .width(Fill),
        container(words::field(
            ZS,
            z,
            Some(
                "Düşey datum değişirken: geoit modeliyle ve datum kaymasıyla çevrilsin ya da bırakılsın."
                    .to_owned()
            )
        ))
        .width(Fill),
    ]
    .spacing(16)
    .into()
}
