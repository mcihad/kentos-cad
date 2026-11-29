//! docking.rs's `tests` (kept in their own file; plan/bakim.md BK-40).

use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum P {
    A,
    B,
    C,
    D,
    E,
}

const ALL: [P; 5] = [P::A, P::B, P::C, P::D, P::E];

fn name(panel: P) -> String {
    format!("{panel:?}").to_lowercase()
}

fn key(name: &str) -> Option<P> {
    ALL.into_iter().find(|panel| self::name(*panel) == name)
}

/// Sol: [A, B]; sağ: [C] / [D]; alt: [E].
fn sample() -> Docks<P> {
    let mut docks = Docks::new();
    docks.dock(P::A, Side::Left);
    docks.dock(P::B, Side::Left);
    docks.dock(P::C, Side::Right);
    docks.split(P::D, Side::Right);
    docks.dock(P::E, Side::Bottom);
    docks
}

fn tabs(docks: &Docks<P>, side: Side) -> Vec<Vec<P>> {
    docks
        .stacks(side)
        .iter()
        .map(|stack| stack.tabs.clone())
        .collect()
}

#[test]
fn panels_are_docked_split_shown_and_closed() {
    let mut docks = sample();

    assert_eq!(tabs(&docks, Side::Left), [vec![P::A, P::B]]);
    assert_eq!(tabs(&docks, Side::Right), [vec![P::C], vec![P::D]]);
    assert!(docks.is_shown(P::B));
    assert!(!docks.is_shown(P::A));
    assert_eq!(docks.slot(P::D), Some(Slot::Docked(Side::Right, 1)));

    // Arkadaki panel gösterilince öne gelir.
    docks.show(P::A, Side::Bottom);
    assert!(docks.is_shown(P::A));
    assert_eq!(tabs(&docks, Side::Left), [vec![P::A, P::B]]);

    // Kapanan panel yeniden açılınca kapandığı yere döner: tek
    // başınaysa kendi yığınına, değilse komşusunun yanına.
    assert!(docks.close(P::D));
    assert_eq!(tabs(&docks, Side::Right), [vec![P::C]]);
    docks.show(P::D, Side::Bottom);
    assert_eq!(tabs(&docks, Side::Right), [vec![P::C], vec![P::D]]);

    assert!(docks.close(P::A));
    docks.update(Event::Moved(P::B, Target::Edge(Side::Bottom)));
    docks.show(P::A, Side::Right);
    assert_eq!(tabs(&docks, Side::Bottom), [vec![P::E], vec![P::B, P::A]]);
    assert!(docks.stacks(Side::Left).is_empty());

    // Görünen panel kapanır, görünmeyen gösterilir.
    assert!(!docks.toggle(P::D, Side::Left));
    assert!(docks.toggle(P::D, Side::Left));
    assert!(docks.is_shown(P::D));

    // Öndeki panel kapanınca solundaki öne gelir.
    docks.dock(P::D, Side::Right);
    docks.close(P::D);
    assert_eq!(docks.stacks(Side::Right)[0].active(), Some(P::C));
    assert!(!docks.close(P::D));
}

#[test]
fn dragged_panels_join_split_and_float() {
    let mut docks = sample();

    // Yığın içinde sıralama: sıra, panel alınmadan önceki sıradır.
    docks.update(Event::Moved(
        P::A,
        Target::Tab(Slot::Docked(Side::Left, 0), 2),
    ));
    assert_eq!(tabs(&docks, Side::Left), [vec![P::B, P::A]]);
    assert_eq!(docks.stacks(Side::Left)[0].active(), Some(P::A));

    // Tek panelli yığın başka yığına katılınca yığın kalkar; sonraki
    // yığınların sırası kayar.
    docks.update(Event::Moved(
        P::C,
        Target::Tab(Slot::Docked(Side::Right, 1), 0),
    ));
    assert_eq!(tabs(&docks, Side::Right), [vec![P::C, P::D]]);

    // Yığını bölme: yeni yığın komşusunun payının yarısını alır.
    docks.update(Event::Moved(
        P::A,
        Target::Split {
            side: Side::Right,
            stack: 0,
            after: false,
        },
    ));
    assert_eq!(tabs(&docks, Side::Right), [vec![P::A], vec![P::C, P::D]]);
    let weights: Vec<f32> = docks
        .stacks(Side::Right)
        .iter()
        .map(|stack| stack.weight)
        .collect();
    assert_eq!(weights, [0.5, 0.5]);

    // Tek panelli yığın kendini bölemez.
    let before = docks.clone();
    docks.update(Event::Moved(
        P::A,
        Target::Split {
            side: Side::Right,
            stack: 0,
            after: true,
        },
    ));
    assert_eq!(docks, before);

    // Boş alana: alan açılır.
    docks.update(Event::Moved(P::E, Target::Edge(Side::Left)));
    assert_eq!(tabs(&docks, Side::Left), [vec![P::B], vec![P::E]]);
    assert!(docks.stacks(Side::Bottom).is_empty());

    // Yüzdürülen panel geldiği kenara döner.
    let bounds = Rectangle::new(Point::new(40.0, 50.0), Size::new(300.0, 200.0));
    docks.update(Event::Moved(P::D, Target::Float(bounds)));
    assert_eq!(docks.floats().len(), 1);
    assert_eq!(docks.floats()[0].home, Side::Right);
    assert_eq!(docks.slot(P::D), Some(Slot::Floating(0)));

    docks.update(Event::Moved(P::B, Target::Tab(Slot::Floating(0), 0)));
    assert_eq!(docks.floats()[0].stack.tabs, [P::B, P::D]);
    assert_eq!(tabs(&docks, Side::Left), [vec![P::E]]);

    docks.update(Event::Docked(0));
    assert!(docks.floats().is_empty());
    assert_eq!(
        tabs(&docks, Side::Right),
        [vec![P::A], vec![P::C], vec![P::B, P::D]]
    );
}

#[test]
fn stacks_collapse_share_and_floats_raise() {
    let mut docks = sample();

    docks.update(Event::Collapsed(Slot::Docked(Side::Right, 0), true));
    assert!(!docks.is_shown(P::C));

    // Daraltılmış yığındaki sekmeye tıklamak yığını açar.
    docks.update(Event::Selected(P::C));
    assert!(docks.is_shown(P::C));

    docks.update(Event::Shared(Side::Right, vec![0.7, 0.0]));
    let weights: Vec<f32> = docks
        .stacks(Side::Right)
        .iter()
        .map(|stack| stack.weight)
        .collect();
    assert_eq!(weights, [0.7, MIN_WEIGHT]);

    docks.update(Event::Resized(Side::Left, 5000.0));
    assert_eq!(docks.size(Side::Left), MAX_AREA);

    let at = |x: f32| Rectangle::new(Point::new(x, 0.0), Size::new(200.0, 150.0));
    docks.float(P::A, at(0.0));
    docks.float(P::E, at(100.0));
    docks.update(Event::Raised(0));
    assert_eq!(docks.floats()[1].stack.tabs, [P::A]);

    docks.update(Event::Placed(1, at(300.0)));
    assert_eq!(docks.floats()[1].bounds.x, 300.0);

    // Yüzen penceredeki panele tıklamak pencereyi öne getirir.
    docks.update(Event::Selected(P::E));
    assert_eq!(docks.floats()[1].stack.tabs, [P::E]);
}

#[test]
fn layouts_are_saved_and_loaded() {
    let mut docks = sample();
    docks.update(Event::Collapsed(Slot::Docked(Side::Right, 1), true));
    docks.update(Event::Resized(Side::Right, 340.0));
    docks.float(
        P::E,
        Rectangle::new(Point::new(900.0, 120.0), Size::new(320.0, 260.0)),
    );

    let text = docks.save(name);
    assert_eq!(
        text,
        "sol 260: a b* @1.00; sag 340: c* @1.00 / d* @1.00 -; alt 220: ; \
         yuzen alt 900,120,320,260: e* @1.00"
    );
    assert_eq!(Docks::load(&text, key), Some(docks));

    // Bilinmeyen adlar, bozuk parçalar ve yinelenen paneller atlanır.
    let loaded = Docks::load(
        "sol abc: a x* a @iki; orta 10: b; sag 99999: c / ; yuzen sag 1,2: d",
        key,
    )
    .expect("yerleşim");
    assert_eq!(tabs(&loaded, Side::Left), [vec![P::A]]);
    assert_eq!(loaded.size(Side::Left), SIZES[0]);
    assert_eq!(tabs(&loaded, Side::Right), [vec![P::C]]);
    assert_eq!(loaded.size(Side::Right), MAX_AREA);
    assert!(loaded.floats().is_empty());

    assert_eq!(Docks::load("bozuk", key), None);
}

fn docked(side: Side, weight: f32, collapsed: bool) -> Docked {
    Docked {
        side,
        weight,
        collapsed,
    }
}

#[test]
fn areas_leave_room_for_the_center() {
    let size = Size::new(1000.0, 600.0);
    let stacks = [
        docked(Side::Left, 1.0, false),
        docked(Side::Right, 1.0, false),
        docked(Side::Right, 3.0, false),
        docked(Side::Right, 1.0, true),
        docked(Side::Bottom, 1.0, false),
    ];
    let wide = plan(
        size,
        [250.0, 300.0, 200.0],
        &stacks,
        28.0,
        Size::new(200.0, 120.0),
    );

    assert_eq!(
        wide.center,
        Rectangle::new(Point::new(250.0, 0.0), Size::new(450.0, 400.0))
    );
    assert_eq!(
        wide.areas[2],
        Some(Rectangle::new(
            Point::new(250.0, 400.0),
            Size::new(450.0, 200.0)
        ))
    );

    // Sağ alan: çizgi kenarda, daraltılmış yığın başlık kadar, kalan
    // yer paylara göre; aralarda birer piksellik çizgi.
    let right: Vec<Rectangle> = wide.stacks[1..4].to_vec();
    assert_eq!(
        right[0],
        Rectangle::new(Point::new(701.0, 0.0), Size::new(299.0, 142.0))
    );
    assert_eq!(
        right[1],
        Rectangle::new(Point::new(701.0, 143.0), Size::new(299.0, 428.0))
    );
    assert_eq!(
        right[2],
        Rectangle::new(Point::new(701.0, 572.0), Size::new(299.0, 28.0))
    );

    let sashes: Vec<Sash> = wide.lines.iter().filter_map(|line| line.sash).collect();
    assert_eq!(
        sashes,
        [
            Sash::Area(Side::Left),
            Sash::Area(Side::Right),
            Sash::Between(Side::Right, 0),
            Sash::Area(Side::Bottom),
        ]
    );

    // Dar pencerede yan alanlar orantılı daralır, alt alan ortaya yer
    // bırakır.
    let narrow = plan(
        Size::new(500.0, 300.0),
        [250.0, 300.0, 400.0],
        &stacks,
        28.0,
        Size::new(200.0, 120.0),
    );
    assert_eq!(narrow.center.width, 200.0 + 1.0);
    assert_eq!(narrow.areas[2].map(|area| area.height), Some(180.0));

    // Yığını olmayan alan açılmaz.
    let empty = plan(size, [250.0, 300.0, 200.0], &[], 28.0, Size::ZERO);
    assert_eq!(empty.center, Rectangle::with_size(size));
    assert!(empty.lines.is_empty());
}
