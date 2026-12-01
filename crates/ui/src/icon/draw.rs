//! İkonların vektör çizimleri.
//!
//! Her ikon 16×16'lık bir ızgarada tasarlanır ve istenen boyuta ölçeklenir.
//! Çizgi kalınlığı ölçekle birlikte büyür ama 1,2 pikselin altına inmez;
//! böylece küçük boyutlarda da okunaklı kalır. Büyük ikonlar kalınlığı
//! sabit tutabilir ([`Glyph::weight`](super::Glyph::weight)): şeridin 28
//! piksellik ikonları ince çizgili kalır.

use std::f32::consts::PI;

use iced::widget::canvas::{self, LineCap, LineJoin, Path, Stroke, Style, path};
use iced::{Color, Point, Radians, Size, Vector};

use super::Icon;
use super::surface::{Recording, Surface};

/// The icon as an SVG document of `size` pixels, opaque black: the glyph
/// tints it (`Svg::color`) and fades it (`Svg::opacity`) with its tone.
pub(super) fn document(icon: Icon, weight: Option<f32>, size: Size) -> String {
    let mut recording = Recording::new(size);
    icon_sized(&mut recording, icon, Color::BLACK, weight, size);
    recording.document()
}

/// Draws `icon` in a `size` box at the frame's origin (the frame may be larger).
pub(super) fn icon_sized(
    frame: &mut impl Surface,
    icon: Icon,
    color: Color,
    weight: Option<f32>,
    size: Size,
) {
    if let Icon::Svg(markup) = icon {
        super::svg::draw(frame, markup, color, weight, size);
        return;
    }
    let pen = Pen {
        unit: size.width.min(size.height) / 16.0,
        color,
        weight,
    };

    pen.draw(frame, icon);
}

/// 16'lık ızgara koordinatlarını piksele çeviren çizim yardımcısı.
struct Pen {
    unit: f32,
    color: Color,
    /// Sabit çizgi kalınlığı (piksel); yoksa ölçekle büyür.
    weight: Option<f32>,
}

impl Pen {
    fn p(&self, x: f32, y: f32) -> Point {
        Point::new(x * self.unit, y * self.unit)
    }

    fn stroke(&self) -> Stroke<'static> {
        Stroke {
            style: Style::Solid(self.color),
            width: self.weight.unwrap_or((1.35 * self.unit).max(1.2)),
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Stroke::default()
        }
    }

    fn polyline(&self, frame: &mut impl Surface, points: &[(f32, f32)], closed: bool) {
        let path = Path::new(|builder| {
            let Some(((x, y), rest)) = points.split_first() else {
                return;
            };

            builder.move_to(self.p(*x, *y));

            for (x, y) in rest {
                builder.line_to(self.p(*x, *y));
            }

            if closed {
                builder.close();
            }
        });

        frame.stroke(&path, self.stroke());
    }

    fn line(&self, frame: &mut impl Surface, from: (f32, f32), to: (f32, f32)) {
        self.polyline(frame, &[from, to], false);
    }

    fn circle(&self, frame: &mut impl Surface, center: (f32, f32), radius: f32) {
        frame.stroke(
            &Path::circle(self.p(center.0, center.1), radius * self.unit),
            self.stroke(),
        );
    }

    fn dot(&self, frame: &mut impl Surface, center: (f32, f32), radius: f32) {
        frame.fill(
            &Path::circle(self.p(center.0, center.1), radius * self.unit),
            self.color,
        );
    }

    fn arc(
        &self,
        builder: &mut path::Builder,
        center: (f32, f32),
        radius: f32,
        from: f32,
        to: f32,
    ) {
        builder.arc(path::Arc {
            center: self.p(center.0, center.1),
            radius: radius * self.unit,
            start_angle: Radians(from),
            end_angle: Radians(to),
        });
    }

    /// Dolu, köşeleri yuvarlatılmış üçgen.
    fn triangle(&self, frame: &mut impl Surface, a: (f32, f32), b: (f32, f32), c: (f32, f32)) {
        let path = Path::new(|builder| {
            builder.move_to(self.p(a.0, a.1));
            builder.line_to(self.p(b.0, b.1));
            builder.line_to(self.p(c.0, c.1));
            builder.close();
        });

        frame.fill(&path, self.color);
        frame.stroke(
            &path,
            Stroke {
                width: 0.8 * self.unit,
                ..self.stroke()
            },
        );
    }

    fn magnifier(&self, frame: &mut impl Surface) {
        self.circle(frame, (6.75, 6.75), 4.75);
        self.line(frame, (10.25, 10.25), (14.0, 14.0));
    }

    fn undo(&self, frame: &mut impl Surface) {
        let arc = Path::new(|builder| {
            builder.move_to(self.p(3.5, 7.5));
            self.arc(builder, (8.5, 8.75), 5.0, PI * 1.08, PI * 2.5);
        });
        frame.stroke(&arc, self.stroke());
        self.polyline(frame, &[(2.75, 3.75), (3.25, 7.75), (7.0, 6.75)], false);
    }

    fn arrow_head(&self, frame: &mut impl Surface, tip: (f32, f32), direction: Vector) {
        let size = 2.25;
        let normal = Vector::new(-direction.y, direction.x);
        let back = (tip.0 - direction.x * size, tip.1 - direction.y * size);

        self.polyline(
            frame,
            &[
                (back.0 + normal.x * size, back.1 + normal.y * size),
                tip,
                (back.0 - normal.x * size, back.1 - normal.y * size),
            ],
            false,
        );
    }

    fn document(&self, frame: &mut impl Surface) {
        self.polyline(
            frame,
            &[
                (3.25, 1.75),
                (9.5, 1.75),
                (12.75, 5.0),
                (12.75, 14.25),
                (3.25, 14.25),
            ],
            true,
        );
        self.polyline(frame, &[(9.5, 1.75), (9.5, 5.0), (12.75, 5.0)], false);
    }

    /// Seçim ikonlarının kesik çizgili çerçevesi.
    fn dashed_square(&self, frame: &mut impl Surface) {
        let dashed = Stroke {
            line_dash: canvas::LineDash {
                segments: &[2.0, 2.0],
                offset: 0,
            },
            line_cap: LineCap::Butt,
            ..self.stroke()
        };

        frame.stroke(
            &Path::rectangle(
                self.p(2.0, 2.0),
                iced::Size::new(12.0 * self.unit, 12.0 * self.unit),
            ),
            dashed,
        );
    }

    fn draw(&self, frame: &mut impl Surface, icon: Icon) {
        match icon {
            Icon::ZoomIn => {
                self.magnifier(frame);
                self.line(frame, (4.5, 6.75), (9.0, 6.75));
                self.line(frame, (6.75, 4.5), (6.75, 9.0));
            }
            Icon::ZoomOut => {
                self.magnifier(frame);
                self.line(frame, (4.5, 6.75), (9.0, 6.75));
            }
            Icon::ZoomExtents => {
                for (corner, dx, dy) in [
                    ((2.0, 2.0), 1.0, 1.0),
                    ((14.0, 2.0), -1.0, 1.0),
                    ((2.0, 14.0), 1.0, -1.0),
                    ((14.0, 14.0), -1.0, -1.0),
                ] {
                    self.polyline(
                        frame,
                        &[
                            (corner.0, corner.1 + dy * 3.5),
                            corner,
                            (corner.0 + dx * 3.5, corner.1),
                        ],
                        false,
                    );
                }

                self.polyline(
                    frame,
                    &[(5.5, 5.5), (10.5, 5.5), (10.5, 10.5), (5.5, 10.5)],
                    true,
                );
            }
            Icon::Home => {
                self.polyline(frame, &[(1.75, 8.25), (8.0, 2.5), (14.25, 8.25)], false);
                self.polyline(
                    frame,
                    &[(3.75, 6.75), (3.75, 13.75), (12.25, 13.75), (12.25, 6.75)],
                    false,
                );
                self.polyline(
                    frame,
                    &[(6.75, 13.75), (6.75, 10.0), (9.25, 10.0), (9.25, 13.75)],
                    false,
                );
            }
            Icon::Target => {
                self.circle(frame, (8.0, 8.0), 4.75);
                self.line(frame, (8.0, 1.5), (8.0, 4.25));
                self.line(frame, (8.0, 11.75), (8.0, 14.5));
                self.line(frame, (1.5, 8.0), (4.25, 8.0));
                self.line(frame, (11.75, 8.0), (14.5, 8.0));
                self.dot(frame, (8.0, 8.0), 1.1);
            }
            Icon::Eye | Icon::EyeOff => {
                let almond = Path::new(|builder| {
                    builder.move_to(self.p(1.5, 8.0));
                    builder.quadratic_curve_to(self.p(8.0, 1.5), self.p(14.5, 8.0));
                    builder.quadratic_curve_to(self.p(8.0, 14.5), self.p(1.5, 8.0));
                });
                frame.stroke(&almond, self.stroke());
                self.circle(frame, (8.0, 8.0), 2.0);

                if icon == Icon::EyeOff {
                    self.line(frame, (2.5, 13.5), (13.5, 2.5));
                }
            }
            Icon::ClearSelection => {
                self.dashed_square(frame);
                self.line(frame, (5.75, 5.75), (10.25, 10.25));
                self.line(frame, (10.25, 5.75), (5.75, 10.25));
            }
            Icon::Eraser => {
                self.polyline(
                    frame,
                    &[
                        (2.25, 9.75),
                        (8.75, 3.25),
                        (13.25, 7.75),
                        (7.25, 13.75),
                        (4.25, 13.75),
                    ],
                    true,
                );
                self.line(frame, (5.5, 6.5), (10.0, 11.0));
                self.line(frame, (9.0, 13.75), (14.0, 13.75));
            }
            Icon::Contrast => {
                self.circle(frame, (8.0, 8.0), 6.0);
                let half = Path::new(|builder| {
                    builder.move_to(self.p(8.0, 2.0));
                    self.arc(builder, (8.0, 8.0), 6.0, -PI / 2.0, PI / 2.0);
                    builder.close();
                });
                frame.fill(&half, self.color);
            }
            Icon::Help => {
                self.circle(frame, (8.0, 8.0), 6.25);
                let hook = Path::new(|builder| {
                    self.arc(builder, (8.0, 6.5), 2.0, PI, PI * 2.35);
                    builder.line_to(self.p(8.0, 9.4));
                });
                frame.stroke(&hook, self.stroke());
                self.dot(frame, (8.0, 11.6), 0.85);
            }
            Icon::Terminal => {
                self.polyline(
                    frame,
                    &[(1.75, 2.75), (14.25, 2.75), (14.25, 13.25), (1.75, 13.25)],
                    true,
                );
                self.polyline(frame, &[(4.5, 6.0), (6.75, 8.0), (4.5, 10.0)], false);
                self.line(frame, (8.5, 10.25), (11.5, 10.25));
            }
            Icon::Pan => {
                self.line(frame, (8.0, 1.5), (8.0, 14.5));
                self.line(frame, (1.5, 8.0), (14.5, 8.0));
                self.arrow_head(frame, (8.0, 1.5), Vector::new(0.0, -1.0));
                self.arrow_head(frame, (8.0, 14.5), Vector::new(0.0, 1.0));
                self.arrow_head(frame, (1.5, 8.0), Vector::new(-1.0, 0.0));
                self.arrow_head(frame, (14.5, 8.0), Vector::new(1.0, 0.0));
            }
            Icon::Select => {
                self.polyline(
                    frame,
                    &[
                        (3.5, 1.75),
                        (3.5, 12.75),
                        (6.4, 10.1),
                        (8.4, 14.25),
                        (10.3, 13.35),
                        (8.35, 9.3),
                        (12.25, 9.0),
                    ],
                    true,
                );
            }
            Icon::Document => self.document(frame),
            Icon::DocumentNew => {
                self.document(frame);
                self.line(frame, (5.75, 9.5), (10.25, 9.5));
                self.line(frame, (8.0, 7.25), (8.0, 11.75));
            }
            Icon::Folder => {
                self.polyline(
                    frame,
                    &[
                        (1.75, 3.25),
                        (6.0, 3.25),
                        (7.5, 4.75),
                        (14.25, 4.75),
                        (14.25, 13.0),
                        (1.75, 13.0),
                    ],
                    true,
                );
                self.line(frame, (1.75, 7.0), (14.25, 7.0));
            }
            Icon::Save => {
                self.line(frame, (8.0, 1.75), (8.0, 9.75));
                self.arrow_head(frame, (8.0, 9.75), Vector::new(0.0, 1.0));
                self.polyline(
                    frame,
                    &[(2.0, 9.25), (2.0, 14.0), (14.0, 14.0), (14.0, 9.25)],
                    false,
                );
            }
            Icon::SaveAs => {
                self.document(frame);
                self.line(frame, (8.0, 6.25), (8.0, 11.5));
                self.arrow_head(frame, (8.0, 11.5), Vector::new(0.0, 1.0));
            }
            Icon::Export => {
                self.polyline(
                    frame,
                    &[
                        (7.0, 2.5),
                        (2.5, 2.5),
                        (2.5, 13.5),
                        (13.5, 13.5),
                        (13.5, 9.0),
                    ],
                    false,
                );
                self.line(frame, (7.25, 8.75), (13.5, 2.5));
                self.polyline(frame, &[(9.25, 2.5), (13.5, 2.5), (13.5, 6.75)], false);
            }
            Icon::Print => {
                self.polyline(
                    frame,
                    &[(4.5, 5.25), (4.5, 1.75), (11.5, 1.75), (11.5, 5.25)],
                    false,
                );
                self.polyline(
                    frame,
                    &[
                        (4.5, 11.25),
                        (1.75, 11.25),
                        (1.75, 5.25),
                        (14.25, 5.25),
                        (14.25, 11.25),
                        (11.5, 11.25),
                    ],
                    false,
                );
                self.polyline(
                    frame,
                    &[(4.5, 9.0), (11.5, 9.0), (11.5, 14.25), (4.5, 14.25)],
                    true,
                );
            }
            Icon::Power => {
                let ring = Path::new(|builder| {
                    self.arc(builder, (8.0, 8.75), 5.5, -PI / 2.0 + 0.7, PI * 1.5 - 0.7);
                });
                frame.stroke(&ring, self.stroke());
                self.line(frame, (8.0, 1.5), (8.0, 7.75));
            }
            Icon::ChevronDown => {
                self.polyline(frame, &[(4.0, 6.0), (8.0, 10.0), (12.0, 6.0)], false);
            }
            Icon::ChevronRight => {
                self.polyline(frame, &[(6.0, 4.0), (10.0, 8.0), (6.0, 12.0)], false);
            }
            // Filled, so it reads at a glance beside a name where a thin chevron was a speck (docs/adr/9395).
            Icon::Caret => self.triangle(frame, (2.5, 5.75), (13.5, 5.75), (8.0, 11.25)),
            Icon::Line => {
                self.line(frame, (3.0, 13.0), (13.0, 3.0));
                self.dot(frame, (3.0, 13.0), 1.6);
                self.dot(frame, (13.0, 3.0), 1.6);
            }
            Icon::Polyline => {
                let vertices = [(1.75, 12.5), (5.5, 4.5), (10.0, 10.5), (14.25, 3.25)];
                self.polyline(frame, &vertices, false);

                for vertex in vertices {
                    self.dot(frame, vertex, 1.3);
                }
            }
            Icon::Polygon => {
                self.polyline(
                    frame,
                    &[
                        (8.0, 1.75),
                        (14.25, 6.25),
                        (11.75, 14.0),
                        (4.25, 14.0),
                        (1.75, 6.25),
                    ],
                    true,
                );
            }
            Icon::Rectangle => {
                self.polyline(
                    frame,
                    &[(1.75, 3.75), (14.25, 3.75), (14.25, 12.25), (1.75, 12.25)],
                    true,
                );
            }
            Icon::Circle => {
                self.circle(frame, (8.0, 8.0), 6.25);
                self.dot(frame, (8.0, 8.0), 1.1);
            }
            Icon::Point => {
                self.line(frame, (3.5, 3.5), (12.5, 12.5));
                self.line(frame, (12.5, 3.5), (3.5, 12.5));
                self.dot(frame, (8.0, 8.0), 1.9);
            }
            Icon::Drop => {
                // Tepe noktası ve yuvarlak gövde; tepeden çizilen çizgiler
                // gövdeye teğettir.
                let (apex, center, radius): ((f32, f32), (f32, f32), f32) =
                    ((8.0, 1.75), (8.0, 10.0), 4.5);
                let tangent = (radius / (center.1 - apex.1)).acos();
                let start = -PI / 2.0 + tangent;

                let drop = Path::new(|builder| {
                    builder.move_to(self.p(apex.0, apex.1));
                    builder.line_to(self.p(
                        center.0 + radius * start.cos(),
                        center.1 + radius * start.sin(),
                    ));
                    self.arc(builder, center, radius, start, PI * 1.5 - tangent);
                    builder.close();
                });

                frame.stroke(&drop, self.stroke());
            }
            Icon::Type => {
                self.polyline(
                    frame,
                    &[(3.0, 4.75), (3.0, 2.75), (13.0, 2.75), (13.0, 4.75)],
                    false,
                );
                self.line(frame, (8.0, 2.75), (8.0, 13.25));
                self.line(frame, (5.75, 13.25), (10.25, 13.25));
            }
            Icon::Grid => {
                for (x, y) in [(2.0, 2.0), (9.0, 2.0), (2.0, 9.0), (9.0, 9.0)] {
                    self.polyline(
                        frame,
                        &[(x, y), (x + 5.0, y), (x + 5.0, y + 5.0), (x, y + 5.0)],
                        true,
                    );
                }
            }
            Icon::Button => {
                self.polyline(
                    frame,
                    &[(1.75, 4.25), (14.25, 4.25), (14.25, 11.75), (1.75, 11.75)],
                    true,
                );
                self.line(frame, (5.0, 8.0), (11.0, 8.0));
            }
            Icon::Table => {
                self.polyline(
                    frame,
                    &[(1.75, 2.75), (14.25, 2.75), (14.25, 13.25), (1.75, 13.25)],
                    true,
                );
                self.line(frame, (1.75, 6.25), (14.25, 6.25));
                self.line(frame, (1.75, 9.75), (14.25, 9.75));
                self.line(frame, (6.25, 6.25), (6.25, 13.25));
            }
            Icon::Layout => {
                self.polyline(
                    frame,
                    &[(1.75, 2.75), (14.25, 2.75), (14.25, 13.25), (1.75, 13.25)],
                    true,
                );
                self.line(frame, (1.75, 5.75), (14.25, 5.75));
                self.line(frame, (10.25, 5.75), (10.25, 13.25));
                self.line(frame, (1.75, 10.75), (10.25, 10.75));
            }
            Icon::Globe => {
                self.circle(frame, (8.0, 8.0), 6.25);
                self.line(frame, (1.75, 8.0), (14.25, 8.0));

                let meridian = Path::new(|builder| {
                    builder.move_to(self.p(8.0, 1.75));
                    builder.quadratic_curve_to(self.p(3.5, 8.0), self.p(8.0, 14.25));
                    builder.quadratic_curve_to(self.p(12.5, 8.0), self.p(8.0, 1.75));
                });

                frame.stroke(&meridian, self.stroke());
            }
            Icon::Search => self.magnifier(frame),
            Icon::Filter => {
                self.polyline(
                    frame,
                    &[
                        (1.75, 2.75),
                        (14.25, 2.75),
                        (9.25, 8.75),
                        (9.25, 13.75),
                        (6.75, 12.5),
                        (6.75, 8.75),
                    ],
                    true,
                );
            }
            Icon::SelectAll => {
                self.dashed_square(frame);
                self.polyline(frame, &[(5.0, 8.25), (7.25, 10.5), (11.0, 6.0)], false);
            }
            Icon::InvertSelection => {
                self.polyline(
                    frame,
                    &[(2.5, 2.5), (13.5, 2.5), (13.5, 13.5), (2.5, 13.5)],
                    true,
                );

                let half = Path::new(|builder| {
                    builder.move_to(self.p(13.5, 2.5));
                    builder.line_to(self.p(13.5, 13.5));
                    builder.line_to(self.p(2.5, 13.5));
                    builder.close();
                });
                frame.fill(&half, self.color);
            }
            Icon::Calendar => {
                self.polyline(
                    frame,
                    &[(1.75, 3.25), (14.25, 3.25), (14.25, 14.25), (1.75, 14.25)],
                    true,
                );
                self.line(frame, (1.75, 6.5), (14.25, 6.5));
                self.line(frame, (5.0, 1.5), (5.0, 4.5));
                self.line(frame, (11.0, 1.5), (11.0, 4.5));

                for (x, y) in [
                    (5.0, 9.25),
                    (8.0, 9.25),
                    (11.0, 9.25),
                    (5.0, 11.75),
                    (8.0, 11.75),
                ] {
                    self.dot(frame, (x, y), 0.85);
                }
            }
            Icon::Clock => {
                self.circle(frame, (8.0, 8.0), 6.25);
                self.polyline(frame, &[(8.0, 4.25), (8.0, 8.0), (10.75, 9.75)], false);
            }
            Icon::Link => {
                let unit = self.unit;
                let link = |x: f32| {
                    Path::rounded_rectangle(
                        self.p(x, 5.25),
                        iced::Size::new(7.0 * unit, 5.5 * unit),
                        (2.75 * unit).into(),
                    )
                };

                frame.stroke(&link(1.75), self.stroke());
                frame.stroke(&link(7.25), self.stroke());
            }
            Icon::ChevronUp => {
                self.polyline(frame, &[(4.0, 10.0), (8.0, 6.0), (12.0, 10.0)], false);
            }
            // The rest are drawn by draw_more (plan/bakim.md BK-40: one function each half of the icons).
            Icon::ChevronLeft
            | Icon::Close
            | Icon::Plus
            | Icon::Check
            | Icon::Warning
            | Icon::Minus
            | Icon::Hash
            | Icon::Slider
            | Icon::Unlock
            | Icon::NoSelect
            | Icon::Lock
            | Icon::Undo
            | Icon::Redo
            | Icon::Open
            | Icon::Copy
            | Icon::Properties
            | Icon::Magnet
            | Icon::Crosshair
            | Icon::Cube
            | Icon::Layers
            | Icon::Info
            | Icon::Success
            | Icon::Error
            | Icon::Stop
            | Icon::Retry
            | Icon::Import
            | Icon::Progress
            | Icon::Tabs
            | Icon::Maximize
            | Icon::Restore
            | Icon::ViewSingle
            | Icon::ViewColumns
            | Icon::ViewRows
            | Icon::ViewThree
            | Icon::ViewQuad
            | Icon::ExpandAll
            | Icon::CollapseAll
            | Icon::More
            | Icon::Ruler
            | Icon::North
            | Icon::Legend
            | Icon::Play
            | Icon::Pause
            | Icon::SkipBack
            | Icon::SkipForward
            | Icon::StepBack
            | Icon::StepForward
            | Icon::Svg(_)
            | Icon::Measure => self.draw_more(frame, icon),
        }
    }

    /// The second half of the icons' drawings; draw sends them here.
    fn draw_more(&self, frame: &mut impl Surface, icon: Icon) {
        match icon {
            Icon::ChevronLeft => {
                self.polyline(frame, &[(10.0, 4.0), (6.0, 8.0), (10.0, 12.0)], false);
            }
            Icon::Close => {
                self.line(frame, (4.0, 4.0), (12.0, 12.0));
                self.line(frame, (12.0, 4.0), (4.0, 12.0));
            }
            Icon::Plus => {
                self.line(frame, (8.0, 3.0), (8.0, 13.0));
                self.line(frame, (3.0, 8.0), (13.0, 8.0));
            }
            Icon::Check => {
                self.polyline(frame, &[(3.0, 8.5), (6.5, 12.0), (13.0, 4.5)], false);
            }
            Icon::Warning => {
                self.polyline(frame, &[(8.0, 2.0), (14.5, 13.5), (1.5, 13.5)], true);
                self.line(frame, (8.0, 6.25), (8.0, 9.5));
                self.dot(frame, (8.0, 11.5), 0.85);
            }
            Icon::Minus => self.line(frame, (3.0, 8.0), (13.0, 8.0)),
            Icon::Hash => {
                self.line(frame, (6.5, 2.5), (5.0, 13.5));
                self.line(frame, (11.0, 2.5), (9.5, 13.5));
                self.line(frame, (2.75, 6.0), (13.5, 6.0));
                self.line(frame, (2.5, 10.0), (13.25, 10.0));
            }
            Icon::Slider => {
                self.line(frame, (1.75, 8.0), (7.25, 8.0));
                self.line(frame, (12.75, 8.0), (14.25, 8.0));
                self.circle(frame, (10.0, 8.0), 2.75);
            }
            // Kilidin halkası açık: sağ ayağı gövdeden ayrılmış.
            Icon::Unlock => {
                self.polyline(
                    frame,
                    &[(3.25, 7.25), (12.75, 7.25), (12.75, 14.25), (3.25, 14.25)],
                    true,
                );

                let shackle = Path::new(|builder| {
                    builder.move_to(self.p(5.25, 7.25));
                    builder.line_to(self.p(5.25, 4.0));
                    self.arc(builder, (8.0, 4.0), 2.75, PI, 2.0 * PI);
                    builder.line_to(self.p(10.75, 4.75));
                });
                frame.stroke(&shackle, self.stroke());
                self.dot(frame, (8.0, 10.75), 1.0);
            }
            // Seçim oku üstünden çizgiyle.
            Icon::NoSelect => {
                self.polyline(
                    frame,
                    &[
                        (3.5, 1.75),
                        (3.5, 12.75),
                        (6.4, 10.1),
                        (8.4, 14.25),
                        (10.3, 13.35),
                        (8.35, 9.3),
                        (12.25, 9.0),
                    ],
                    true,
                );
                self.line(frame, (1.75, 14.25), (14.25, 1.75));
            }
            Icon::Lock => {
                self.polyline(
                    frame,
                    &[(3.25, 7.25), (12.75, 7.25), (12.75, 14.25), (3.25, 14.25)],
                    true,
                );

                let shackle = Path::new(|builder| {
                    builder.move_to(self.p(5.25, 7.25));
                    builder.line_to(self.p(5.25, 5.0));
                    self.arc(builder, (8.0, 5.0), 2.75, PI, 2.0 * PI);
                    builder.line_to(self.p(10.75, 7.25));
                });
                frame.stroke(&shackle, self.stroke());
                self.dot(frame, (8.0, 10.75), 1.0);
            }
            Icon::Undo => self.undo(frame),
            // Geri almanın aynadaki görüntüsü.
            Icon::Redo => {
                let width = self.p(16.0, 0.0).x;

                frame.with_save(|frame| {
                    frame.translate(Vector::new(width, 0.0));
                    frame.scale_nonuniform(Vector::new(-1.0, 1.0));
                    self.undo(frame);
                });
            }
            Icon::Open => {
                self.polyline(
                    frame,
                    &[
                        (7.0, 3.25),
                        (2.75, 3.25),
                        (2.75, 13.25),
                        (12.75, 13.25),
                        (12.75, 9.0),
                    ],
                    false,
                );
                self.line(frame, (7.75, 8.25), (13.5, 2.5));
                self.polyline(frame, &[(9.0, 2.5), (13.5, 2.5), (13.5, 7.0)], false);
            }
            Icon::Copy => {
                self.polyline(
                    frame,
                    &[(5.75, 5.25), (14.25, 5.25), (14.25, 14.25), (5.75, 14.25)],
                    true,
                );
                self.polyline(frame, &[(2.25, 11.25), (2.25, 1.75), (10.75, 1.75)], false);
            }
            Icon::Properties => {
                for (y, end) in [(3.5, 14.25), (8.0, 11.75), (12.5, 13.25)] {
                    self.dot(frame, (2.75, y), 1.25);
                    self.line(frame, (6.0, y), (end, y));
                }
            }
            Icon::Magnet => {
                // Ağzı yukarı bakan nal mıknatıs: dış ve iç kavis, kutup uçları.
                let outer = Path::new(|builder| {
                    builder.move_to(self.p(13.5, 2.0));
                    builder.line_to(self.p(13.5, 8.25));
                    self.arc(builder, (8.0, 8.25), 5.5, 0.0, PI);
                    builder.line_to(self.p(2.5, 2.0));
                });
                let inner = Path::new(|builder| {
                    builder.move_to(self.p(10.5, 2.0));
                    builder.line_to(self.p(10.5, 8.25));
                    self.arc(builder, (8.0, 8.25), 2.5, 0.0, PI);
                    builder.line_to(self.p(5.5, 2.0));
                });

                frame.stroke(&outer, self.stroke());
                frame.stroke(&inner, self.stroke());

                for x in [2.5, 10.5] {
                    self.line(frame, (x, 2.0), (x + 3.0, 2.0));
                    self.line(frame, (x, 5.0), (x + 3.0, 5.0));
                }
            }
            Icon::Crosshair => {
                self.polyline(
                    frame,
                    &[(6.25, 6.25), (9.75, 6.25), (9.75, 9.75), (6.25, 9.75)],
                    true,
                );
                self.line(frame, (1.0, 8.0), (6.25, 8.0));
                self.line(frame, (9.75, 8.0), (15.0, 8.0));
                self.line(frame, (8.0, 1.0), (8.0, 6.25));
                self.line(frame, (8.0, 9.75), (8.0, 15.0));
            }
            Icon::Cube => {
                self.polyline(
                    frame,
                    &[
                        (8.0, 1.75),
                        (13.75, 5.0),
                        (13.75, 11.0),
                        (8.0, 14.25),
                        (2.25, 11.0),
                        (2.25, 5.0),
                    ],
                    true,
                );
                self.polyline(frame, &[(2.25, 5.0), (8.0, 8.25), (13.75, 5.0)], false);
                self.line(frame, (8.0, 8.25), (8.0, 14.25));
            }
            Icon::Layers => {
                self.polyline(
                    frame,
                    &[(8.0, 1.75), (14.25, 5.25), (8.0, 8.75), (1.75, 5.25)],
                    true,
                );
                self.polyline(frame, &[(1.75, 8.25), (8.0, 11.75), (14.25, 8.25)], false);
                self.polyline(frame, &[(1.75, 11.25), (8.0, 14.75), (14.25, 11.25)], false);
            }
            Icon::Info => {
                self.circle(frame, (8.0, 8.0), 6.25);
                self.dot(frame, (8.0, 5.0), 0.85);
                self.line(frame, (8.0, 7.25), (8.0, 11.25));
            }
            Icon::Success => {
                self.circle(frame, (8.0, 8.0), 6.25);
                self.polyline(frame, &[(5.25, 8.25), (7.25, 10.25), (10.75, 6.0)], false);
            }
            Icon::Error => {
                self.circle(frame, (8.0, 8.0), 6.25);
                self.line(frame, (5.75, 5.75), (10.25, 10.25));
                self.line(frame, (10.25, 5.75), (5.75, 10.25));
            }
            Icon::Stop => {
                self.polyline(
                    frame,
                    &[(4.25, 4.25), (11.75, 4.25), (11.75, 11.75), (4.25, 11.75)],
                    true,
                );
            }
            Icon::Retry => {
                // Saat yönünde dönen ok: boşluk sol üstte, ok ucu sonunda.
                let (from, to) = (PI * 1.2, PI * 2.85);
                let arc = Path::new(|builder| {
                    builder.move_to(self.p(8.0 + 5.5 * from.cos(), 8.0 + 5.5 * from.sin()));
                    self.arc(builder, (8.0, 8.0), 5.5, from, to);
                });
                frame.stroke(&arc, self.stroke());
                self.arrow_head(
                    frame,
                    (8.0 + 5.5 * to.cos(), 8.0 + 5.5 * to.sin()),
                    Vector::new(-to.sin(), to.cos()),
                );
            }
            Icon::Import => {
                self.polyline(
                    frame,
                    &[(2.25, 9.75), (2.25, 13.75), (13.75, 13.75), (13.75, 9.75)],
                    false,
                );
                self.line(frame, (8.0, 2.0), (8.0, 10.0));
                self.arrow_head(frame, (8.0, 10.25), Vector::new(0.0, 1.0));
            }
            Icon::Progress => {
                for (y, end) in [(5.0, 10.5), (11.0, 6.5)] {
                    self.polyline(
                        frame,
                        &[
                            (1.75, y - 2.0),
                            (14.25, y - 2.0),
                            (14.25, y + 2.0),
                            (1.75, y + 2.0),
                        ],
                        true,
                    );
                    self.line(frame, (3.75, y), (end, y));
                }
            }
            Icon::Tabs => {
                self.polyline(
                    frame,
                    &[
                        (1.75, 13.25),
                        (1.75, 2.75),
                        (7.25, 2.75),
                        (7.25, 5.75),
                        (14.25, 5.75),
                        (14.25, 13.25),
                    ],
                    true,
                );
                self.polyline(frame, &[(7.25, 3.75), (12.25, 3.75), (12.25, 5.75)], false);
            }
            Icon::Maximize => {
                self.polyline(frame, &[(9.25, 2.25), (13.75, 2.25), (13.75, 6.75)], false);
                self.line(frame, (13.5, 2.5), (9.0, 7.0));
                self.polyline(frame, &[(6.75, 13.75), (2.25, 13.75), (2.25, 9.25)], false);
                self.line(frame, (2.5, 13.5), (7.0, 9.0));
            }
            Icon::Restore => {
                self.polyline(frame, &[(13.75, 6.75), (9.25, 6.75), (9.25, 2.25)], false);
                self.line(frame, (9.5, 6.5), (14.0, 2.0));
                self.polyline(frame, &[(2.25, 9.25), (6.75, 9.25), (6.75, 13.75)], false);
                self.line(frame, (6.5, 9.5), (2.0, 14.0));
            }
            Icon::ViewSingle
            | Icon::ViewColumns
            | Icon::ViewRows
            | Icon::ViewThree
            | Icon::ViewQuad => {
                self.polyline(
                    frame,
                    &[(1.75, 2.75), (14.25, 2.75), (14.25, 13.25), (1.75, 13.25)],
                    true,
                );

                if matches!(icon, Icon::ViewColumns | Icon::ViewThree | Icon::ViewQuad) {
                    self.line(frame, (8.0, 2.75), (8.0, 13.25));
                }

                match icon {
                    Icon::ViewRows => self.line(frame, (1.75, 8.0), (14.25, 8.0)),
                    Icon::ViewThree => self.line(frame, (8.0, 8.0), (14.25, 8.0)),
                    Icon::ViewQuad => self.line(frame, (1.75, 8.0), (14.25, 8.0)),
                    _ => {}
                }
            }
            Icon::ExpandAll => {
                for y in [3.5, 8.5] {
                    self.polyline(frame, &[(3.5, y), (8.0, y + 4.0), (12.5, y)], false);
                }
            }
            Icon::CollapseAll => {
                for y in [7.5, 12.5] {
                    self.polyline(frame, &[(3.5, y), (8.0, y - 4.0), (12.5, y)], false);
                }
            }
            Icon::More => {
                for x in [3.25, 8.0, 12.75] {
                    self.dot(frame, (x, 8.0), 1.25);
                }
            }
            // Üst kenarında uzun ve kısa çizgileri olan düz cetvel.
            Icon::Ruler => {
                self.polyline(
                    frame,
                    &[(1.75, 5.0), (14.25, 5.0), (14.25, 11.0), (1.75, 11.0)],
                    true,
                );

                for (x, length) in [(4.5, 3.0), (7.0, 1.75), (9.5, 3.0), (12.0, 1.75)] {
                    self.line(frame, (x, 5.0), (x, 5.0 + length));
                }
            }
            // Kuzey oku: yukarıyı gösteren, sol yarısı dolu ok ucu.
            Icon::North => {
                let left = Path::new(|builder| {
                    builder.move_to(self.p(8.0, 1.75));
                    builder.line_to(self.p(3.75, 14.25));
                    builder.line_to(self.p(8.0, 11.0));
                    builder.close();
                });

                frame.fill(&left, self.color);
                self.polyline(
                    frame,
                    &[(8.0, 1.75), (12.25, 14.25), (8.0, 11.0), (3.75, 14.25)],
                    true,
                );
            }
            // Lejant: üç satır; solda simge (kare, daire, çizgi), sağda ad.
            Icon::Legend => {
                frame.fill(
                    &Path::rectangle(
                        self.p(1.75, 2.25),
                        iced::Size::new(3.0 * self.unit, 3.0 * self.unit),
                    ),
                    self.color,
                );
                self.dot(frame, (3.25, 8.0), 1.6);
                self.line(frame, (1.75, 12.75), (4.75, 12.75));

                for y in [3.75, 8.0, 12.75] {
                    self.line(frame, (7.25, y), (14.25, y));
                }
            }
            // Oynatma: sağa bakan dolu üçgen.
            Icon::Play => self.triangle(frame, (4.5, 2.75), (4.5, 13.25), (13.0, 8.0)),
            Icon::Pause => {
                for x in [4.25, 9.25] {
                    let bar = Path::rounded_rectangle(
                        self.p(x, 2.75),
                        iced::Size::new(2.5 * self.unit, 10.5 * self.unit),
                        (0.6 * self.unit).into(),
                    );

                    frame.fill(&bar, self.color);
                }
            }
            // Başa: çizgi ve sola bakan üçgen.
            Icon::SkipBack => {
                self.line(frame, (3.25, 3.25), (3.25, 12.75));
                self.triangle(frame, (12.75, 3.25), (12.75, 12.75), (5.25, 8.0));
            }
            Icon::SkipForward => {
                self.line(frame, (12.75, 3.25), (12.75, 12.75));
                self.triangle(frame, (3.25, 3.25), (3.25, 12.75), (10.75, 8.0));
            }
            // Bir adım geri: iki sola bakan üçgen.
            Icon::StepBack => {
                self.triangle(frame, (8.0, 3.75), (8.0, 12.25), (1.75, 8.0));
                self.triangle(frame, (14.25, 3.75), (14.25, 12.25), (8.0, 8.0));
            }
            Icon::StepForward => {
                self.triangle(frame, (1.75, 3.75), (1.75, 12.25), (8.0, 8.0));
                self.triangle(frame, (8.0, 3.75), (8.0, 12.25), (14.25, 8.0));
            }
            // Drawn from its SVG before the pen is made (`icon`).
            Icon::Svg(_) => {}
            Icon::Measure => {
                self.line(frame, (1.75, 4.0), (1.75, 12.0));
                self.line(frame, (14.25, 4.0), (14.25, 12.0));
                self.line(frame, (2.0, 8.0), (14.0, 8.0));
                self.arrow_head(frame, (2.0, 8.0), Vector::new(-1.0, 0.0));
                self.arrow_head(frame, (14.0, 8.0), Vector::new(1.0, 0.0));
            }
            // Drawn by draw.
            Icon::ZoomIn
            | Icon::ZoomOut
            | Icon::ZoomExtents
            | Icon::Home
            | Icon::Target
            | Icon::Eye
            | Icon::EyeOff
            | Icon::ClearSelection
            | Icon::Eraser
            | Icon::Contrast
            | Icon::Help
            | Icon::Terminal
            | Icon::Pan
            | Icon::Select
            | Icon::Document
            | Icon::DocumentNew
            | Icon::Folder
            | Icon::Save
            | Icon::SaveAs
            | Icon::Export
            | Icon::Print
            | Icon::Power
            | Icon::ChevronDown
            | Icon::ChevronRight
            | Icon::Caret
            | Icon::Line
            | Icon::Polyline
            | Icon::Polygon
            | Icon::Rectangle
            | Icon::Circle
            | Icon::Point
            | Icon::Drop
            | Icon::Type
            | Icon::Grid
            | Icon::Button
            | Icon::Table
            | Icon::Layout
            | Icon::Globe
            | Icon::Search
            | Icon::Filter
            | Icon::SelectAll
            | Icon::InvertSelection
            | Icon::Calendar
            | Icon::Clock
            | Icon::Link
            | Icon::ChevronUp => {}
        }
    }
}
