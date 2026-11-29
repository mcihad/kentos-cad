//! The dock space's layout: frames, sashes, the plan of its areas, hits, drops and gestures (docking.rs re-exports it).

use super::*;

/// Yığının yerleşimden okunan bölgeleri; yuvanın sol üst köşesine göre.
#[derive(Debug, Clone, Default)]
pub(super) struct Frame {
    pub(super) bounds: Rectangle,
    pub(super) header: Rectangle,
    pub(super) body: Rectangle,
    /// Sekmelerin yeri; şeridin dışında kalanlar yok.
    pub(super) tabs: Vec<Option<Rectangle>>,
    /// Başlığı sığmayan sekmeler; başlığın sonu solar.
    pub(super) clipped: Vec<bool>,
    /// Sekmelerin göründüğü şerit ve kayması.
    pub(super) strip: Rectangle,
    pub(super) scroll: tabs::Scroll,
    /// Şeridin okları: sekmeler sığmıyorsa.
    pub(super) arrows: Option<(Rectangle, Rectangle)>,
    pub(super) menu: Rectangle,
    pub(super) chevron: Option<Rectangle>,
    pub(super) actions: Rectangle,
    /// Eylemlerin kendi satırı: sekmelerin yanına sığmadılarsa.
    pub(super) toolbar: Option<Rectangle>,
}

/// Tutamak.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Sash {
    /// Alanın ortaya bakan kenarı.
    Area(Side),
    /// Alandaki iki yığın arası: öndeki yığının alandaki sırası.
    Between(Side, usize),
}

impl Sash {
    pub(super) fn side(self) -> Side {
        match self {
            Sash::Area(side) | Sash::Between(side, _) => side,
        }
    }

    /// Tutamak yatay mı sürüklenir.
    pub(super) fn horizontal(self) -> bool {
        match self {
            Sash::Area(side) => side.vertical(),
            Sash::Between(side, _) => !side.vertical(),
        }
    }

    pub(super) fn interaction(self) -> mouse::Interaction {
        if self.horizontal() {
            mouse::Interaction::ResizingHorizontally
        } else {
            mouse::Interaction::ResizingVertically
        }
    }
}

/// Bölücü çizgi; sürüklenebiliyorsa tutamağı.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Line {
    pub(super) bounds: Rectangle,
    pub(super) sash: Option<Sash>,
}

impl Line {
    /// Tutamağın tutulan bölgesi: çizginin iki yanı.
    pub(super) fn grab(&self) -> Rectangle {
        let horizontal = self.sash.is_some_and(Sash::horizontal);

        if horizontal {
            Rectangle {
                x: self.bounds.x - GRAB,
                width: self.bounds.width + 2.0 * GRAB,
                ..self.bounds
            }
        } else {
            Rectangle {
                y: self.bounds.y - GRAB,
                height: self.bounds.height + 2.0 * GRAB,
                ..self.bounds
            }
        }
    }
}

/// Yuvadaki bir yığının yerleşime giren bilgisi.
#[derive(Debug, Clone, Copy)]
pub(super) struct Docked {
    pub(super) side: Side,
    pub(super) weight: f32,
    pub(super) collapsed: bool,
}

/// Ortanın, alanların ve yuvadaki yığınların yeri.
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct Plan {
    pub(super) center: Rectangle,
    pub(super) areas: [Option<Rectangle>; 3],
    /// Yuvadaki yığınlar, verildikleri sırayla.
    pub(super) stacks: Vec<Rectangle>,
    pub(super) lines: Vec<Line>,
}

/// Alanları ve yığınları yerleştirir. `sizes` alanların piksel boyutudur;
/// yığını olmayan alan açılmaz. Orta en az `min_center` kadar kalır; yan
/// alanlar gerekirse orantılı daralır.
pub(super) fn plan(
    size: Size,
    sizes: [f32; 3],
    stacks: &[Docked],
    header: f32,
    min_center: Size,
) -> Plan {
    let open = |side: Side| stacks.iter().any(|stack| stack.side == side);
    let [mut left, mut right, mut bottom] = Side::ALL.map(|side| {
        if open(side) {
            sizes[side.index()].max(0.0)
        } else {
            0.0
        }
    });

    let room = (size.width - min_center.width).max(0.0);

    if left + right > room {
        let scale = room / (left + right);
        left = (left * scale).floor();
        right = (right * scale).floor();
    }

    bottom = bottom
        .min((size.height - min_center.height).max(0.0))
        .floor();

    let middle = (size.width - left - right).max(0.0);
    let areas = [
        (left > 0.0).then(|| Rectangle::new(Point::ORIGIN, Size::new(left, size.height))),
        (right > 0.0).then(|| {
            Rectangle::new(
                Point::new(size.width - right, 0.0),
                Size::new(right, size.height),
            )
        }),
        (bottom > 0.0).then(|| {
            Rectangle::new(
                Point::new(left, size.height - bottom),
                Size::new(middle, bottom),
            )
        }),
    ];
    let center = Rectangle::new(
        Point::new(left, 0.0),
        Size::new(middle, (size.height - bottom).max(0.0)),
    );

    let mut rects = vec![Rectangle::default(); stacks.len()];
    let mut lines = Vec::new();

    for side in Side::ALL {
        let Some(area) = areas[side.index()] else {
            continue;
        };

        // Ortaya bakan kenar çizgisi alanın içindedir.
        let (edge, inner) = match side {
            Side::Left => (
                Rectangle::new(
                    Point::new(area.x + area.width - 1.0, area.y),
                    Size::new(1.0, area.height),
                ),
                Rectangle {
                    width: area.width - 1.0,
                    ..area
                },
            ),
            Side::Right => (
                Rectangle::new(area.position(), Size::new(1.0, area.height)),
                Rectangle {
                    x: area.x + 1.0,
                    width: area.width - 1.0,
                    ..area
                },
            ),
            Side::Bottom => (
                Rectangle::new(area.position(), Size::new(area.width, 1.0)),
                Rectangle {
                    y: area.y + 1.0,
                    height: area.height - 1.0,
                    ..area
                },
            ),
        };

        lines.push(Line {
            bounds: edge,
            sash: Some(Sash::Area(side)),
        });

        let members: Vec<usize> = stacks
            .iter()
            .enumerate()
            .filter(|(_, stack)| stack.side == side)
            .map(|(index, _)| index)
            .collect();
        let vertical = side.vertical();
        let length = if vertical { inner.height } else { inner.width };
        let folded = |index: usize| vertical && stacks[index].collapsed;

        // Daraltılmış yığınlar başlık kadar yer tutar; kalan yer açık
        // yığınlara paylarıyla bölünür, yuvarlama artığı sonuncuya kalır.
        let dividers = members.len().saturating_sub(1) as f32;
        let collapsed = members.iter().filter(|index| folded(**index)).count() as f32;
        let free = (length - dividers - collapsed * header).max(0.0);
        let open: Vec<usize> = members
            .iter()
            .copied()
            .filter(|index| !folded(*index))
            .collect();
        let total: f32 = open
            .iter()
            .map(|index| stacks[*index].weight.max(MIN_WEIGHT))
            .sum();

        let mut given = 0.0;
        let mut position = if vertical { inner.y } else { inner.x };

        for (order, &index) in members.iter().enumerate() {
            let extent = if folded(index) {
                header
            } else if open.last() == Some(&index) {
                free - given
            } else {
                let extent = (free * stacks[index].weight.max(MIN_WEIGHT) / total).floor();
                given += extent;
                extent
            };

            rects[index] = if vertical {
                Rectangle::new(
                    Point::new(inner.x, position),
                    Size::new(inner.width, extent),
                )
            } else {
                Rectangle::new(
                    Point::new(position, inner.y),
                    Size::new(extent, inner.height),
                )
            };
            position += extent;

            if let Some(&next) = members.get(order + 1) {
                let bounds = if vertical {
                    Rectangle::new(Point::new(inner.x, position), Size::new(inner.width, 1.0))
                } else {
                    Rectangle::new(Point::new(position, inner.y), Size::new(1.0, inner.height))
                };

                // Daraltılmış yığının yanındaki çizgi sürüklenmez.
                lines.push(Line {
                    bounds,
                    sash: (!folded(index) && !folded(next)).then_some(Sash::Between(side, order)),
                });
                position += 1.0;
            }
        }
    }

    Plan {
        center,
        areas,
        stacks: rects,
        lines,
    }
}

/// Yüzen pencereyi yuvanın içine yerleştirir: taşan kısmı içeri alınır,
/// daraltılmış pencere başlığı kadardır.
pub(super) fn place(bounds: Rectangle, collapsed: bool, header: f32, area: Size) -> Rectangle {
    let width = bounds.width.max(MIN_FLOAT.width).min(area.width);
    let height = if collapsed {
        header + 2.0
    } else {
        bounds.height.max(MIN_FLOAT.height).min(area.height)
    };

    Rectangle::new(
        Point::new(
            bounds.x.clamp(0.0, (area.width - width).max(0.0)).round(),
            bounds.y.clamp(0.0, (area.height - height).max(0.0)).round(),
        ),
        Size::new(width.round(), height.round()),
    )
}

/// İmlecin altındaki bölge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Hit {
    Tab(usize, usize),
    Close(usize, usize),
    Chevron(usize),
    Menu(usize),
    Actions(usize),
    /// Şeridin okları.
    Prev(usize),
    Next(usize),
    /// Başlığın boş yeri.
    Header(usize),
    Body(usize),
    /// Yüzen pencerenin sağ ve alt kenarı.
    Resize(usize, bool, bool),
    Line(usize),
    /// Alanın yığınlardan boş kalan yeri.
    Area(Side),
    Center,
}

impl Hit {
    pub(super) fn entry(self) -> Option<usize> {
        match self {
            Hit::Tab(entry, _)
            | Hit::Close(entry, _)
            | Hit::Chevron(entry)
            | Hit::Menu(entry)
            | Hit::Actions(entry)
            | Hit::Prev(entry)
            | Hit::Next(entry)
            | Hit::Header(entry)
            | Hit::Body(entry)
            | Hit::Resize(entry, ..) => Some(entry),
            Hit::Line(_) | Hit::Area(_) | Hit::Center => None,
        }
    }
}

/// Bırakılacak yer ve görünüşü.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Drop {
    pub(super) target: Target,
    /// Panelin gideceği yer.
    pub(super) preview: Rectangle,
    /// Sekme olarak katılacaksa sekmenin gireceği aralık.
    pub(super) marker: Option<Rectangle>,
}

/// Süren sürükleme.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Gesture<K> {
    /// Sekmeye basıldı; imleç eşiği aşınca sürüklenir.
    Press {
        key: K,
        entry: usize,
        tab: usize,
        origin: Point,
    },
    /// Sekme sürükleniyor.
    Drag {
        key: K,
        entry: usize,
        tab: usize,
        cursor: Point,
        drop: Option<Drop>,
    },
    /// Tutamak: başlangıçtaki imleç ve boyutlar.
    Sash {
        line: usize,
        origin: Point,
        sizes: Vec<f32>,
    },
    /// Yüzen pencere taşınıyor.
    Move {
        float: usize,
        origin: Point,
        start: Rectangle,
    },
    /// Yüzen pencere boyutlandırılıyor.
    Resize {
        float: usize,
        right: bool,
        bottom: bool,
        origin: Point,
        start: Rectangle,
    },
}

pub(super) struct State<K> {
    /// Yığınların gövdesi kurulan paneli; `tree.children[1..]` bu sırada.
    pub(super) shown: Vec<Option<K>>,
    /// Görünmeyen panellerin gövde ağaçları.
    pub(super) stash: Vec<(K, Tree)>,
    pub(super) frames: Vec<Frame>,
    pub(super) plan: Plan,
    pub(super) hovered: Option<Hit>,
    pub(super) pressed: Option<Hit>,
    pub(super) gesture: Option<Gesture<K>>,
    /// Son etkileşilen panel: yığınındaki etkin sekme vurgu çizgisi taşır.
    pub(super) focus: Option<K>,
    pub(super) last_press: Option<(Hit, Instant)>,
}

impl<K> State<K> {
    pub(super) fn new(shown: Vec<Option<K>>) -> Self {
        Self {
            shown,
            stash: Vec::new(),
            frames: Vec::new(),
            plan: Plan::default(),
            hovered: None,
            pressed: None,
            gesture: None,
            focus: None,
            last_press: None,
        }
    }
}
