//! The dock model: sides, slots, stacks, floats and the docks' state with its moves (docking.rs re-exports it).

use super::*;

/// Yuvanın kenarı.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Side {
    Left,
    Right,
    Bottom,
}

impl Side {
    pub const ALL: [Side; 3] = [Side::Left, Side::Right, Side::Bottom];

    pub(super) fn index(self) -> usize {
        match self {
            Side::Left => 0,
            Side::Right => 1,
            Side::Bottom => 2,
        }
    }

    /// Alandaki yığınlar alt alta mı (yan alanlar), yan yana mı (alt alan).
    pub(super) fn vertical(self) -> bool {
        self != Side::Bottom
    }

    /// Metindeki adı.
    pub(super) fn key(self) -> &'static str {
        match self {
            Side::Left => "sol",
            Side::Right => "sag",
            Side::Bottom => "alt",
        }
    }

    pub(super) fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|side| side.key() == text)
    }
}

/// Yığının yeri.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    /// Alandaki sırası.
    Docked(Side, usize),
    /// Yüzen pencereler arasındaki sırası; sonuncusu öndedir.
    Floating(usize),
}

/// Sürüklenen panelin bırakıldığı yer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Target {
    /// Yığına sekme olarak. Sıra, panel yerinden alınmadan önceki sıradır.
    Tab(Slot, usize),
    /// Alandaki yığının önüne ya da (`after`) ardına yeni yığın olarak.
    Split {
        side: Side,
        stack: usize,
        after: bool,
    },
    /// Alanın sonuna yeni yığın olarak; alan boşsa açılır.
    Edge(Side),
    /// Yüzen pencere olarak; sınır yuvanın sol üst köşesine göredir.
    Float(Rectangle),
}

/// Yuvanın bildirdiği değişiklik; [`Docks::update`] uygular.
#[derive(Debug, Clone, PartialEq)]
pub enum Event<K> {
    /// Panelin sekmesine tıklandı: yığınında öne gelir, yığın açılır.
    Selected(K),
    /// Panel kapatıldı.
    Closed(K),
    /// Panel sürüklenip bırakıldı ya da menüden yüzdürüldü.
    Moved(K, Target),
    /// Alanın kenarı sürüklendi; boyut 12 piksellik gövde metnine göre.
    Resized(Side, f32),
    /// Alanın kenarına çift tıklandı: alan ilk boyutuna döner (uygulama
    /// kendi ilk boyutunu verebilir). Yığınlar arasındaki tutamağa çift
    /// tıklamak payları eşitler ([`Event::Shared`]).
    Reset(Side),
    /// Alandaki yığınların payları değişti (yığınlar arasındaki tutamak).
    Shared(Side, Vec<f32>),
    /// Yığın başlığına daraltıldı ya da açıldı.
    Collapsed(Slot, bool),
    /// Yüzen pencere taşındı ya da boyutlandırıldı.
    Placed(usize, Rectangle),
    /// Yüzen pencere öne geldi.
    Raised(usize),
    /// Yüzen pencere yuvaya, geldiği kenara döndü.
    Docked(usize),
    /// Tutamak ya da yüzen pencere bırakıldı: sürüklerken bildirilen
    /// boyut ve konum son hâlini aldı (ör. yerleşimi saklamak için).
    /// Yerleşimi değiştirmez.
    Settled,
}

/// Yığın: aynı yeri sekmelerle paylaşan paneller.
#[derive(Debug, Clone, PartialEq)]
pub struct Stack<K> {
    pub tabs: Vec<K>,
    /// Öndeki sekmenin sırası.
    pub active: usize,
    /// Alandaki payı; alandaki yığınlar paylarıyla orantılı yer kaplar.
    pub weight: f32,
    /// Başlığına daraltılmış (yan alanlarda ve yüzen pencerede).
    pub collapsed: bool,
}

impl<K: Copy> Stack<K> {
    pub(super) fn new(key: K, weight: f32) -> Self {
        Self {
            tabs: vec![key],
            active: 0,
            weight,
            collapsed: false,
        }
    }

    /// Öndeki panel.
    pub fn active(&self) -> Option<K> {
        self.tabs.get(self.active).copied()
    }
}

/// Yüzen pencere.
#[derive(Debug, Clone, PartialEq)]
pub struct Float<K> {
    pub stack: Stack<K>,
    /// Yuvanın sol üst köşesine göre sınırı.
    pub bounds: Rectangle,
    /// Yuvaya geri konunca gideceği kenar.
    pub home: Side,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Area<K> {
    /// Genişlik ya da yükseklik, 12 piksellik gövde metnine göre.
    pub(super) size: f32,
    pub(super) stacks: Vec<Stack<K>>,
}

/// Yuvanın yerleşimi: alanlar, yığınlar ve yüzen pencereler.
#[derive(Debug, Clone, PartialEq)]
pub struct Docks<K> {
    pub(super) areas: [Area<K>; 3],
    pub(super) floats: Vec<Float<K>>,
    /// Kapanan panellerin son yeri; yeniden açılınca oraya döner.
    pub(super) closed: Vec<Closed<K>>,
}

/// Kapanan panelin yeri: kenarı ve yığınındaki komşusu (tek başınaysa
/// yok).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Closed<K> {
    pub(super) key: K,
    pub(super) side: Side,
    pub(super) neighbour: Option<K>,
}

impl<K: Copy + PartialEq> Default for Docks<K> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Copy + PartialEq> Docks<K> {
    /// Boş yuva; alanlar açılınca varsayılan boyutlarındadır.
    pub fn new() -> Self {
        Self {
            areas: SIZES.map(|size| Area {
                size,
                stacks: Vec::new(),
            }),
            floats: Vec::new(),
            closed: Vec::new(),
        }
    }

    /// Alanın genişliği ya da yüksekliği, 12 piksellik gövde metnine göre.
    pub fn size(&self, side: Side) -> f32 {
        self.areas[side.index()].size
    }

    pub fn set_size(&mut self, side: Side, size: f32) {
        if size.is_finite() {
            self.areas[side.index()].size = size.clamp(MIN_AREA, MAX_AREA);
        }
    }

    /// Alandaki yığınlar, sırasıyla.
    pub fn stacks(&self, side: Side) -> &[Stack<K>] {
        &self.areas[side.index()].stacks
    }

    /// Yüzen pencereler, arkadan öne.
    pub fn floats(&self) -> &[Float<K>] {
        &self.floats
    }

    /// Panel yuvada mı (görünür ya da arkada).
    pub fn contains(&self, key: K) -> bool {
        self.locate(key).is_some()
    }

    /// Panel görünür mü: yığınında öndedir ve yığın daraltılmamıştır.
    pub fn is_shown(&self, key: K) -> bool {
        self.locate(key).is_some_and(|(slot, index)| {
            self.stack(slot)
                .is_some_and(|stack| stack.active == index && !stack.collapsed)
        })
    }

    /// Panelin yığını.
    pub fn slot(&self, key: K) -> Option<Slot> {
        self.locate(key).map(|(slot, _)| slot)
    }

    /// Paneli alanın son yığınına sekme olarak ekler (alan boşsa yeni yığın)
    /// ve öne getirir. Panel başka yerdeyse oradan alınır.
    pub fn dock(&mut self, key: K, side: Side) {
        self.remove(key);

        let stacks = &mut self.areas[side.index()].stacks;

        match stacks.last_mut() {
            Some(stack) => {
                stack.tabs.push(key);
                stack.active = stack.tabs.len() - 1;
                stack.collapsed = false;
            }
            None => stacks.push(Stack::new(key, 1.0)),
        }
    }

    /// Paneli alanın sonuna yeni yığın olarak ekler.
    pub fn split(&mut self, key: K, side: Side) {
        self.remove(key);
        self.put(key, Target::Edge(side), side);
    }

    /// Paneli yüzen pencere olarak açar; sınır yuvanın sol üst köşesine
    /// göredir.
    pub fn float(&mut self, key: K, bounds: Rectangle) {
        let home = self.home(key).unwrap_or(Side::Right);

        self.remove(key);
        self.put(key, Target::Float(bounds), home);
    }

    /// Paneli gösterir, sekmesini öne getirir, yığınını açar. Kapalıysa
    /// kapandığı yere döner: yığınındaki komşusu hâlâ açıksa onun yanına,
    /// yığınında tek başınaysa kenarının sonuna yeni yığın olarak. Hiç
    /// açılmadıysa `side`'ın son yığınına katılır.
    pub fn show(&mut self, key: K, side: Side) {
        if !self.contains(key) {
            let closed = self
                .closed
                .iter()
                .rev()
                .find(|closed| closed.key == key)
                .copied();

            match closed {
                Some(closed) => {
                    let beside = closed
                        .neighbour
                        .and_then(|neighbour| self.locate(neighbour))
                        .and_then(|(slot, _)| {
                            self.stack(slot).map(|stack| (slot, stack.tabs.len()))
                        });

                    match beside {
                        Some((slot, end)) => self.put(key, Target::Tab(slot, end), closed.side),
                        None => self.put(key, Target::Edge(closed.side), closed.side),
                    }
                }
                None => self.dock(key, side),
            }
        }

        self.select(key);
    }

    /// Paneli kapatır; yeniden açılınca kapandığı yere döner.
    pub fn close(&mut self, key: K) -> bool {
        let (Some(side), Some((slot, index))) = (self.home(key), self.locate(key)) else {
            return false;
        };
        let neighbour = self.stack(slot).and_then(|stack| {
            index
                .checked_sub(1)
                .and_then(|left| stack.tabs.get(left))
                .or_else(|| stack.tabs.get(index + 1))
                .copied()
        });

        self.remove(key);
        self.closed.retain(|closed| closed.key != key);
        self.closed.push(Closed {
            key,
            side,
            neighbour,
        });
        true
    }

    /// Görünen paneli kapatır, görünmeyeni gösterir; panel sonunda
    /// görünüyorsa `true`.
    pub fn toggle(&mut self, key: K, side: Side) -> bool {
        if self.is_shown(key) {
            self.close(key);
            false
        } else {
            self.show(key, side);
            true
        }
    }

    /// Yuvanın bildirdiği değişikliği uygular.
    pub fn update(&mut self, event: Event<K>) {
        match event {
            Event::Selected(key) => self.select(key),
            Event::Closed(key) => {
                self.close(key);
            }
            Event::Moved(key, target) => self.move_to(key, target),
            Event::Resized(side, size) => self.set_size(side, size),
            Event::Reset(side) => self.set_size(side, SIZES[side.index()]),
            Event::Shared(side, weights) => {
                for (stack, weight) in self.areas[side.index()].stacks.iter_mut().zip(weights) {
                    if weight.is_finite() {
                        stack.weight = weight.max(MIN_WEIGHT);
                    }
                }
            }
            Event::Collapsed(slot, collapsed) => {
                if let Some(stack) = self.stack_mut(slot) {
                    stack.collapsed = collapsed;
                }
            }
            Event::Placed(index, bounds) => {
                if let Some(float) = self.floats.get_mut(index) {
                    float.bounds = bounds;
                }
            }
            Event::Raised(index) => self.raise(index),
            Event::Settled => {}
            Event::Docked(index) => {
                if index < self.floats.len() {
                    let float = self.floats.remove(index);
                    let mut stack = float.stack;

                    stack.collapsed = false;
                    stack.weight = self.new_weight(float.home);
                    self.areas[float.home.index()].stacks.push(stack);
                }
            }
        }
    }

    /// Yerleşimi tek satırlık metne yazar (ör. ayar dosyasına). `name`
    /// panelin metindeki adıdır; boşluk ve `;:/*@` içermemelidir.
    ///
    /// ```text
    /// sol 260: katmanlar* stiller @0.60 / gorevler* @0.40 -; sag 300: ; alt 220: tablo*;
    /// yuzen sag 900,120,320,260: olcum* @1.00
    /// ```
    pub fn save(&self, name: impl Fn(K) -> String) -> String {
        let stack = |stack: &Stack<K>| {
            let mut words: Vec<String> = stack
                .tabs
                .iter()
                .enumerate()
                .map(|(index, key)| {
                    let mut word = name(*key);

                    if index == stack.active {
                        word.push('*');
                    }

                    word
                })
                .collect();

            words.push(format!("@{:.2}", stack.weight));

            if stack.collapsed {
                words.push("-".to_owned());
            }

            words.join(" ")
        };

        let areas = Side::ALL.into_iter().map(|side| {
            let area = &self.areas[side.index()];
            let stacks: Vec<String> = area.stacks.iter().map(stack).collect();

            format!(
                "{} {}: {}",
                side.key(),
                area.size.round(),
                stacks.join(" / ")
            )
        });

        let floats = self.floats.iter().map(|float| {
            let bounds = float.bounds;

            format!(
                "yuzen {} {},{},{},{}: {}",
                float.home.key(),
                bounds.x.round(),
                bounds.y.round(),
                bounds.width.round(),
                bounds.height.round(),
                stack(&float.stack)
            )
        });

        areas.chain(floats).collect::<Vec<_>>().join("; ")
    }

    /// [`save`](Self::save) ile yazılan yerleşimi okur. `key` metindeki adın
    /// panelidir; bilinmeyen adlar ve bozuk parçalar atlanır, aynı panel
    /// ikinci kez geçerse yok sayılır. Okunacak alan yoksa `None`.
    pub fn load(text: &str, key: impl Fn(&str) -> Option<K>) -> Option<Self> {
        let mut docks = Self::new();
        let mut seen: Vec<K> = Vec::new();
        let mut found = false;

        let mut stack = |text: &str| {
            let mut stack = Stack {
                tabs: Vec::new(),
                active: 0,
                weight: 1.0,
                collapsed: false,
            };

            for word in text.split_whitespace() {
                if word == "-" {
                    stack.collapsed = true;
                } else if let Some(weight) = word.strip_prefix('@') {
                    if let Ok(weight) = weight.parse::<f32>()
                        && weight.is_finite()
                    {
                        stack.weight = weight.max(MIN_WEIGHT);
                    }
                } else {
                    let (name, active) = match word.strip_suffix('*') {
                        Some(name) => (name, true),
                        None => (word, false),
                    };

                    if let Some(panel) = key(name)
                        && !seen.contains(&panel)
                    {
                        if active {
                            stack.active = stack.tabs.len();
                        }

                        stack.tabs.push(panel);
                        seen.push(panel);
                    }
                }
            }

            (!stack.tabs.is_empty()).then_some(stack)
        };

        for part in text.split(';') {
            let Some((head, body)) = part.split_once(':') else {
                continue;
            };
            let mut words = head.split_whitespace();

            match words.next() {
                Some("yuzen") => {
                    let home = words.next().and_then(Side::parse).unwrap_or(Side::Right);
                    let numbers: Vec<f32> = words
                        .next()
                        .unwrap_or_default()
                        .split(',')
                        .filter_map(|number| number.trim().parse().ok())
                        .filter(|number: &f32| number.is_finite())
                        .collect();

                    if let [x, y, width, height] = numbers[..]
                        && let Some(stack) = stack(body)
                    {
                        docks.floats.push(Float {
                            stack,
                            bounds: Rectangle::new(
                                Point::new(x, y),
                                Size::new(width.max(MIN_FLOAT.width), height.max(MIN_FLOAT.height)),
                            ),
                            home,
                        });
                        found = true;
                    }
                }
                Some(side) => {
                    let Some(side) = Side::parse(side) else {
                        continue;
                    };

                    if let Some(size) = words.next().and_then(|size| size.parse().ok()) {
                        docks.set_size(side, size);
                    }

                    docks.areas[side.index()]
                        .stacks
                        .extend(body.split('/').filter_map(&mut stack));
                    found = true;
                }
                None => {}
            }
        }

        found.then_some(docks)
    }

    pub(super) fn stack(&self, slot: Slot) -> Option<&Stack<K>> {
        match slot {
            Slot::Docked(side, index) => self.areas[side.index()].stacks.get(index),
            Slot::Floating(index) => self.floats.get(index).map(|float| &float.stack),
        }
    }

    pub(super) fn stack_mut(&mut self, slot: Slot) -> Option<&mut Stack<K>> {
        match slot {
            Slot::Docked(side, index) => self.areas[side.index()].stacks.get_mut(index),
            Slot::Floating(index) => self.floats.get_mut(index).map(|float| &mut float.stack),
        }
    }

    /// Panelin yığını ve yığındaki sırası.
    pub(super) fn locate(&self, key: K) -> Option<(Slot, usize)> {
        let docked = Side::ALL.into_iter().flat_map(|side| {
            self.areas[side.index()]
                .stacks
                .iter()
                .enumerate()
                .map(move |(index, stack)| (Slot::Docked(side, index), stack))
        });
        let floating = self
            .floats
            .iter()
            .enumerate()
            .map(|(index, float)| (Slot::Floating(index), &float.stack));

        docked.chain(floating).find_map(|(slot, stack)| {
            stack
                .tabs
                .iter()
                .position(|tab| *tab == key)
                .map(|index| (slot, index))
        })
    }

    /// Panelin kenarı: yuvadaysa alanı, yüzüyorsa döneceği kenar.
    pub(super) fn home(&self, key: K) -> Option<Side> {
        self.locate(key).map(|(slot, _)| match slot {
            Slot::Docked(side, _) => side,
            Slot::Floating(index) => self.floats[index].home,
        })
    }

    pub(super) fn select(&mut self, key: K) {
        let Some((slot, index)) = self.locate(key) else {
            return;
        };

        if let Some(stack) = self.stack_mut(slot) {
            stack.active = index;
            stack.collapsed = false;
        }

        if let Slot::Floating(index) = slot {
            self.raise(index);
        }
    }

    pub(super) fn raise(&mut self, index: usize) {
        if index + 1 < self.floats.len() {
            let float = self.floats.remove(index);
            self.floats.push(float);
        }
    }

    /// Paneli yığınından alır; yığın boşalırsa kaldırılır. Panelin yeri ve
    /// yığının kalkıp kalkmadığı döner.
    pub(super) fn remove(&mut self, key: K) -> Option<(Slot, usize, bool)> {
        let (slot, index) = self.locate(key)?;
        let stack = self.stack_mut(slot)?;

        stack.tabs.remove(index);

        // Öndeki panel kapanınca solundaki öne gelir.
        if index < stack.active || (index == stack.active && stack.active > 0) {
            stack.active -= 1;
        }

        let empty = stack.tabs.is_empty();

        if empty {
            match slot {
                Slot::Docked(side, index) => {
                    self.areas[side.index()].stacks.remove(index);
                }
                Slot::Floating(index) => {
                    self.floats.remove(index);
                }
            }
        }

        Some((slot, index, empty))
    }

    pub(super) fn move_to(&mut self, key: K, target: Target) {
        let Some((slot, index)) = self.locate(key) else {
            return;
        };

        // Tek panelli yığın kendine katılamaz, kendini bölemez.
        let own = match target {
            Target::Tab(to, _) => to == slot,
            Target::Split { side, stack, .. } => slot == Slot::Docked(side, stack),
            Target::Edge(_) | Target::Float(_) => false,
        };

        if own && self.stack(slot).is_some_and(|stack| stack.tabs.len() == 1) {
            return;
        }

        let home = self.home(key).unwrap_or(Side::Right);

        let Some((_, _, removed)) = self.remove(key) else {
            return;
        };

        // Kalkan yığından sonraki yığınların sırası bir azalır.
        let shift = |to: Slot| match (slot, to) {
            (Slot::Docked(side, from), Slot::Docked(other, to))
                if removed && side == other && from < to =>
            {
                Slot::Docked(side, to - 1)
            }
            (Slot::Floating(from), Slot::Floating(to)) if removed && from < to => {
                Slot::Floating(to - 1)
            }
            (_, to) => to,
        };

        let target = match target {
            Target::Tab(to, position) => {
                let position = if to == slot && index < position {
                    position - 1
                } else {
                    position
                };

                Target::Tab(shift(to), position)
            }
            Target::Split { side, stack, after } => match shift(Slot::Docked(side, stack)) {
                Slot::Docked(side, stack) => Target::Split { side, stack, after },
                Slot::Floating(_) => Target::Edge(side),
            },
            other => other,
        };

        self.put(key, target, home);
    }

    pub(super) fn put(&mut self, key: K, target: Target, home: Side) {
        match target {
            Target::Tab(slot, position) => {
                if let Some(stack) = self.stack_mut(slot) {
                    let position = position.min(stack.tabs.len());

                    stack.tabs.insert(position, key);
                    stack.active = position;
                    stack.collapsed = false;
                } else {
                    self.put(key, Target::Edge(home), home);
                }
            }
            Target::Split { side, stack, after } => {
                let stacks = &mut self.areas[side.index()].stacks;

                // Yeni yığın komşusunun yerini yarı yarıya paylaşır.
                if let Some(neighbour) = stacks.get_mut(stack) {
                    neighbour.weight /= 2.0;

                    let weight = neighbour.weight;
                    stacks.insert(stack + usize::from(after), Stack::new(key, weight));
                } else {
                    self.put(key, Target::Edge(side), side);
                }
            }
            Target::Edge(side) => {
                let weight = self.new_weight(side);
                self.areas[side.index()]
                    .stacks
                    .push(Stack::new(key, weight));
            }
            Target::Float(bounds) => self.floats.push(Float {
                stack: Stack::new(key, 1.0),
                bounds,
                home,
            }),
        }
    }

    /// Alana eklenen yığının payı: öbür yığınların ortalaması.
    pub(super) fn new_weight(&self, side: Side) -> f32 {
        let stacks = &self.areas[side.index()].stacks;

        if stacks.is_empty() {
            1.0
        } else {
            stacks.iter().map(|stack| stack.weight).sum::<f32>() / stacks.len() as f32
        }
    }
}
