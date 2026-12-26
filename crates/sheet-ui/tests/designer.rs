//! The sheet mode driven as the desktop drives it: messages in, the book,
//! the chosen items and the effects out. Every change is the core's
//! operation, so these check what the interface asks of it: a press chooses,
//! a drag moves with snapping, a handle resizes, a box chooses what it
//! holds, a tool draws a new item, the inspector, the page, guides, the
//! tree, the gallery, the preflight's fixes, the store and the exports.

use iced::{Point, Size};
use kentos_sheet::kinds::{GroundPoint, ItemKind};
use kentos_sheet::model::{HConstraint, Item, Orientation, Paper};
use kentos_sheet::profile::Capabilities;
use kentos_sheet_ui::gallery::{Asking, GalleryMessage, Source};
use kentos_sheet_ui::library::TemplateAction;
use kentos_sheet_ui::message::{FrameField, Side};
use kentos_sheet_ui::questions::QuestionsMessage;
use kentos_sheet_ui::save_template::SaveMessage;
use kentos_sheet_ui::{
    Context, DemoViewports, Designer, Effect, ExportKind, InspectorTab, Message, Say, StageEvent,
    Store, Tool, lend,
};
use kentos_ui::widget::rulers;

// The tests by topic.
#[path = "designer/editing.rs"]
mod editing;
#[path = "designer/viewports_and_output.rs"]
mod viewports_and_output;

const STAGE: Size = Size::new(1000.0, 700.0);

fn context() -> Context {
    Context {
        capabilities: Capabilities {
            georeferenced: true,
            plot_scale: Some(1000),
            frozen_layers: Vec::new(),
        },
        center: Some(GroundPoint {
            x: 500_000.0,
            y: 4_420_000.0,
        }),
        ..Context::default()
    }
}

/// A designer with a sheet of the general A3 template in front.
fn designer() -> Designer {
    let mut d = Designer::new(context());
    let effects = new_sheet(&mut d);
    assert_eq!(effects, [Effect::ShowSheet]);
    assert!(d.is_active());
    d
}

/// A sheet of the general A3 template: its questions are asked first; answered with its own values.
fn new_sheet(d: &mut Designer) -> Vec<Effect> {
    d.update(Message::Gallery(GalleryMessage::Open));
    d.update(Message::Gallery(GalleryMessage::Pick(
        "sys:genel-a3-yatay".into(),
    )));
    assert!(
        d.update(Message::Gallery(GalleryMessage::Use)).is_empty(),
        "the questions first"
    );
    assert!(d.questions().is_some());
    d.update(Message::Questions(QuestionsMessage::Make))
}

/// Kullan: the template's questions, when it has any, answered with its own values.
fn use_picked(d: &mut Designer) -> Vec<Effect> {
    let effects = d.update(Message::Gallery(GalleryMessage::Use));
    if d.questions().is_some() {
        assert!(effects.is_empty(), "{effects:?}");
        return d.update(Message::Questions(QuestionsMessage::Make));
    }
    effects
}

fn item<'a>(d: &'a Designer, name: &str) -> &'a Item {
    d.open_sheet()
        .unwrap()
        .items
        .iter()
        .find(|i| i.name == name)
        .unwrap_or_else(|| panic!("{name} yok"))
}

fn center(i: &Item) -> [f64; 2] {
    i.frame.center()
}

fn press(d: &mut Designer, at: [f64; 2], shift: bool) {
    d.update(Message::Stage(StageEvent::Press {
        at,
        px: Point::ORIGIN,
        size: STAGE,
        shift,
        ctrl: false,
        alt: false,
    }));
}

/// A drag in four steps; `free` holds Ctrl (no snapping).
fn drag(d: &mut Designer, from: [f64; 2], to: [f64; 2], free: bool) {
    press(d, from, false);
    for k in 1..=4 {
        let t = f64::from(k) / 4.0;
        let at = [
            from[0] + (to[0] - from[0]) * t,
            from[1] + (to[1] - from[1]) * t,
        ];
        d.update(Message::Stage(StageEvent::Move {
            at,
            size: STAGE,
            shift: false,
            ctrl: free,
            alt: false,
        }));
    }
    d.update(Message::Stage(StageEvent::Release {
        at: to,
        shift: false,
        ctrl: free,
        alt: false,
    }));
}

/// A small PNG, its colours running across it (a logo's stand-in).
fn png_of(width: u32, height: u32) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut e = png::Encoder::new(&mut out, width, height);
        e.set_color(png::ColorType::Rgba);
        e.set_depth(png::BitDepth::Eight);
        let mut w = e.write_header().expect("a header");
        let px: Vec<u8> = (0..width * height)
            .flat_map(|i| [(i % width * 255 / width) as u8, 80, 160, 255])
            .collect();
        w.write_image_data(&px).expect("the pixels");
    }
    out
}
