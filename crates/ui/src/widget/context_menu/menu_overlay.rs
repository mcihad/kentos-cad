//! The context menu's overlay (context_menu.rs re-exports it).

use super::*;

/// Açık menü: ana kutu ve varsa alt menü kutusu.
pub(super) struct Overlay<'a, 'b, Message> {
    /// Menünün yanında açıldığı alan: sağ tıklanan nokta ya da menü
    /// düğmesinin sınırları (penceredeki konumuyla).
    pub(super) anchor: Rectangle,
    /// Menüyle alan arasındaki yatay ve dikey boşluk.
    pub(super) gap: Vector,
    pub(super) menu: &'b Menu<Message>,
    pub(super) main: &'b mut Element<'a, Message>,
    /// The open submenus' panels, the first's first, and their trees.
    pub(super) subs: Vec<&'b mut Element<'a, Message>>,
    pub(super) main_tree: &'b mut Tree,
    pub(super) sub_trees: &'b mut [Tree],
    pub(super) state: &'b mut State,
    /// The app's menu tells it when it closes ([`ContextMenu::controlled`]).
    pub(super) on_close: Option<Message>,
    /// A long menu: what is typed narrows it (usage review G30-45).
    pub(super) searchable: bool,
}

impl<'b, Message: Clone> Overlay<'_, 'b, Message> {
    pub(super) fn close(&mut self, shell: &mut Shell<'_, Message>) {
        if let Some(message) = &self.menu.unhighlight {
            shell.publish(message.clone());
        }
        *self.state = State {
            over: self.state.over,
            modifiers: self.state.modifiers,
            // Closed: not opened again until the app gives another place.
            synced: self.state.synced,
            ..State::default()
        };
        if let Some(message) = &self.on_close {
            shell.publish(message.clone());
        }
        shell.invalidate_layout();
        shell.request_redraw();
    }

    pub(super) fn set_hovered(&mut self, hovered: Option<Target>, shell: &mut Shell<'_, Message>) {
        if self.state.hovered != hovered {
            self.state.hovered = hovered;
            // What a command says as it is highlighted, or that none is (docs/adr/0187 §1).
            let highlight = match hovered {
                Some(Target::Main(index)) => match self.menu.items.get(index) {
                    Some(Item::Command(command)) => command.highlight.clone(),
                    _ => None,
                },
                _ => None,
            };
            if let Some(message) = highlight.or_else(|| self.menu.unhighlight.clone()) {
                shell.publish(message);
            }
            shell.request_redraw();
        }
    }

    /// The submenu at `level` opened from row `submenu` of the one above it (none: closed), the deeper ones closed.
    pub(super) fn set_submenu(
        &mut self,
        level: usize,
        submenu: Option<usize>,
        shell: &mut Shell<'_, Message>,
    ) {
        let mut next = self.state.submenu;
        next[level] = submenu;
        for deeper in next.iter_mut().skip(level + 1) {
            *deeper = None;
        }
        if self.state.submenu != next {
            self.state.submenu = next;
            shell.invalidate_layout();
            shell.request_redraw();
        }
    }

    /// The open submenus, the first's first: each from its row in the one above.
    pub(super) fn open_menus(&self) -> Vec<&'b Menu<Message>> {
        let mut out = Vec::new();
        let mut above: &'b Menu<Message> = self.menu;
        for index in self.state.submenu {
            let Some(sub) = index.and_then(|index| above.submenu_of(index)) else {
                break;
            };
            out.push(sub);
            above = sub;
        }
        out
    }

    /// The open submenu at `level`.
    pub(super) fn menu_at(&self, level: usize) -> Option<&'b Menu<Message>> {
        self.open_menus().get(level).copied()
    }

    /// A target's item.
    pub(super) fn item_of(&self, target: Target) -> Option<&'b Item<Message>> {
        match target {
            Target::Main(index) => self.menu.items.get(index),
            Target::Sub(level, index) => self.menu_at(level).and_then(|m| m.items.get(index)),
        }
    }

    /// The row a submenu opened from: the main menu's or the level above's.
    pub(super) fn parent_of(level: usize, index: usize) -> Target {
        if level == 0 {
            Target::Main(index)
        } else {
            Target::Sub(level - 1, index)
        }
    }

    /// İmlecin altındaki komut.
    pub(super) fn target_at(&self, layout: Layout<'_>, position: Point) -> Option<Target> {
        let mut layouts = layout.children();
        let main = layouts.next()?.bounds();
        let subs: Vec<Layout<'_>> = layouts.collect();

        // The deepest submenu over the others.
        for (level, sub) in subs.iter().enumerate().rev() {
            if sub.bounds().contains(position) {
                return row_at(*sub, position).map(|index| Target::Sub(level, index));
            }
        }

        main.contains(position)
            .then(|| row_at(layout.children().next()?.children().next()?, position))
            .flatten()
            .map(Target::Main)
    }

    /// The mark of row `target` under `position` ([`Menu::mark`]) and what it sends.
    fn mark_under(
        &self,
        layout: Layout<'_>,
        target: Target,
        position: Point,
    ) -> Option<Option<Message>> {
        let (panel, menu, index) = match target {
            Target::Main(index) => (
                layout.children().next()?.children().next()?,
                self.menu,
                index,
            ),
            Target::Sub(level, index) => (
                layout.children().nth(level + 1)?,
                self.menu_at(level)?,
                index,
            ),
        };
        let row = rows(panel).nth(index)?.bounds();
        menu.mark_at(index, position.x - row.x)
    }

    /// The highlighted command of a scrolled menu stays in view (the arrows).
    pub(super) fn keep_in_view(&mut self, layout: Layout<'_>, shell: &mut Shell<'_, Message>) {
        let Some(Target::Main(index)) = self.state.hovered else {
            return;
        };
        let Some(visible) = layout.children().next() else {
            return;
        };
        let window = visible.bounds();
        let Some(row) = visible
            .children()
            .next()
            .and_then(|panel| rows(panel).nth(index))
            .map(|row| row.bounds())
        else {
            return;
        };
        let before = self.state.scroll;
        if row.y < window.y {
            self.state.scroll -= window.y - row.y;
        } else if row.y + row.height > window.y + window.height {
            self.state.scroll += row.y + row.height - (window.y + window.height);
        }
        if self.state.scroll != before {
            shell.invalidate_layout();
            shell.request_redraw();
        }
    }

    pub(super) fn is_over(&self, layout: Layout<'_>, cursor: mouse::Cursor) -> bool {
        cursor.position().is_some_and(|position| {
            layout
                .children()
                .any(|layout| layout.bounds().contains(position))
        })
    }

    /// Komutu çalıştırır: alt menüyü açar ya da mesajı yayınlayıp kapatır
    /// ([`Menu::stay`] komutunda açık kalır).
    pub(super) fn activate(&mut self, target: Target, shell: &mut Shell<'_, Message>) {
        let item = self.item_of(target);

        match item {
            Some(Item::Command(Command {
                on_press: Some(message),
                stay: true,
                ..
            })) => {
                // The menu stays: it is built again from the app's new state (its ticks).
                shell.publish(message.clone());
                shell.invalidate_layout();
                shell.request_redraw();
            }
            Some(Item::Command(Command {
                on_press: Some(message),
                ..
            })) => {
                shell.publish(message.clone());
                self.close(shell);
            }
            Some(Item::Submenu { menu, .. }) if !menu.is_empty() => {
                let first = menu.step(None, true);
                let (level, index) = match target {
                    Target::Main(index) => (0, index),
                    Target::Sub(level, index) if level + 1 < DEPTH => (level + 1, index),
                    Target::Sub(..) => return,
                };
                self.set_submenu(level, Some(index), shell);
                self.set_hovered(first.map(|i| Target::Sub(level, i)), shell);
            }
            _ => {}
        }
    }

    pub(super) fn key(&mut self, key: keyboard::Key<&str>, shell: &mut Shell<'_, Message>) -> bool {
        use keyboard::Key;
        use keyboard::key::Named;

        match key {
            Key::Named(Named::Escape) => {
                if !self.back(shell) {
                    self.close(shell);
                }
            }
            Key::Named(Named::ArrowDown | Named::ArrowUp) => {
                let forward = key == Key::Named(Named::ArrowDown);

                let hovered = match self.state.hovered {
                    Some(Target::Sub(level, index)) => {
                        if level + 1 < DEPTH {
                            self.set_submenu(level + 1, None, shell);
                        }
                        self.menu_at(level)
                            .and_then(|menu| menu.step(Some(index), forward))
                            .map(|i| Target::Sub(level, i))
                    }
                    Some(Target::Main(index)) => {
                        self.set_submenu(0, None, shell);
                        self.menu.step(Some(index), forward).map(Target::Main)
                    }
                    None => self.menu.step(None, forward).map(Target::Main),
                };

                self.set_hovered(hovered, shell);
            }
            // The arrow opens a submenu; on a command it does nothing (Enter runs it).
            Key::Named(Named::ArrowRight) => {
                if let Some(target) = self.state.hovered
                    && matches!(self.item_of(target), Some(Item::Submenu { .. }))
                {
                    self.activate(target, shell);
                }
            }
            Key::Named(Named::ArrowLeft) => {
                self.back(shell);
            }
            Key::Named(Named::Enter | Named::Space) => {
                if let Some(target) = self.state.hovered {
                    self.activate(target, shell);
                }
            }
            _ => return false,
        }

        true
    }
}

impl<Message: Clone> Overlay<'_, '_, Message> {
    /// What is typed into a long menu's search (usage review G30-45): letters narrow it, Backspace takes one back,
    /// Esc clears it before it closes the menu, a space joins words once something is typed; the first row left is
    /// lit, so Enter runs it. False for a key the menu's other keys take.
    pub(super) fn typed(
        &mut self,
        key: keyboard::Key<&str>,
        text: Option<&str>,
        modifiers: keyboard::Modifiers,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        use keyboard::Key;
        use keyboard::key::Named;
        if modifiers.command() || modifiers.control() {
            return false;
        }
        let query = &mut self.state.query;
        let changed = match key {
            Key::Named(Named::Backspace) => query.pop(),
            Key::Named(Named::Escape) if !query.is_empty() => {
                *query = Query::default();
                true
            }
            Key::Named(Named::Space) if !query.is_empty() => query.push(" "),
            Key::Character(_) => text.is_some_and(|text| query.push(text)),
            _ => false,
        };
        if changed {
            self.state.hovered = None;
            self.state.from_keyboard = true;
            self.state.submenu = [None; DEPTH];
            self.state.scroll = 0.0;
            shell.invalidate_layout();
            shell.request_redraw();
        }
        changed
    }

    /// Back from a submenu to the row it opened from: false when none is lit.
    pub(super) fn back(&mut self, shell: &mut Shell<'_, Message>) -> bool {
        let Some(Target::Sub(level, _)) = self.state.hovered else {
            return false;
        };
        let Some(parent) = self.state.submenu[level] else {
            return false;
        };
        self.set_submenu(level, None, shell);
        self.set_hovered(Some(Self::parent_of(level, parent)), shell);
        true
    }

    /// Whether a target's row can be chosen.
    pub(super) fn selectable(&self, target: Target) -> bool {
        self.item_of(target).is_some_and(Item::is_selectable)
    }
}

impl<Message: Clone> overlay::Overlay<Message, Theme, Renderer> for Overlay<'_, '_, Message> {
    /// The panels' rows to an operation: their texts can be found (a test
    /// presses a row by its caption).
    fn operate(
        &mut self,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        let mut children = layout.children();
        // The main panel sits in its window (moved by the scroll), the submenu beside it.
        if let Some(panel) = children.next().and_then(|window| window.children().next()) {
            self.main
                .as_widget_mut()
                .operate(self.main_tree, panel, renderer, operation);
        }
        for (level, panel) in children.enumerate() {
            if let Some(sub) = self.subs.get_mut(level) {
                sub.as_widget_mut()
                    .operate(&mut self.sub_trees[level], panel, renderer, operation);
            }
        }
    }

    fn layout(&mut self, renderer: &Renderer, bounds: Size) -> layout::Node {
        // Opened from the keyboard: its first command is lit.
        if self.state.from_keyboard {
            self.state.from_keyboard = false;
            self.state.hovered = self
                .menu
                .items
                .iter()
                .position(Item::is_selectable)
                .map(Target::Main);
        }
        // The panel as tall as its rows: a menu taller than the window scrolls.
        let limits = layout::Limits::new(Size::ZERO, Size::new(bounds.width, f32::INFINITY));

        let main = self
            .main
            .as_widget_mut()
            .layout(self.main_tree, renderer, &limits);
        let size = main.size();
        let room = (bounds.height - 2.0 * MARGIN).max(0.0);
        let height = size.height.min(room);

        // Sağa ya da aşağı sığmazsa alanın soluna ya da üstüne açılır;
        // hiçbir yana sığmayan menü pencerenin boyunca kaydırılır.
        let anchor = self.anchor;
        let x = if anchor.x + self.gap.x + size.width <= bounds.width {
            anchor.x + self.gap.x
        } else {
            anchor.x + anchor.width - size.width
        };
        let below = anchor.y + anchor.height + self.gap.y;
        let y = if size.height > room {
            MARGIN
        } else if below + size.height <= bounds.height {
            below
        } else {
            anchor.y - self.gap.y - size.height
        };
        // Off the window's edges where there is room for it.
        let low = (bounds.height - height - MARGIN).max(0.0);
        let origin = Point::new(
            x.clamp(0.0, (bounds.width - size.width).max(0.0)),
            y.clamp(MARGIN.min(low), low),
        );

        let scroll = self
            .state
            .scroll
            .clamp(0.0, (size.height - height).max(0.0));
        self.state.scroll = scroll;
        let main_node = main.clone();
        // The window onto the panel, and in it the panel moved up by the scroll.
        let visible = layout::Node::with_children(
            Size::new(size.width, height),
            vec![main.move_to(Point::new(0.0, -scroll))],
        );
        let mut children = vec![visible.move_to(origin)];

        // Each submenu beside the row it opened from: the main menu's (moved by its scroll), then the one above's.
        let mut above = main_node;
        let mut above_at = origin;
        let mut above_scroll = scroll;
        let mut above_menu: &Menu<Message> = self.menu;
        let mut leftward = false;
        for level in 0..self.subs.len() {
            let Some(index) = self.state.submenu[level] else {
                break;
            };
            let node = self.subs[level].as_widget_mut().layout(
                &mut self.sub_trees[level],
                renderer,
                &limits,
            );
            let sub_size = node.size();

            // Alt menünün ilk komutu üst komutla aynı hizada; sağa sığmazsa
            // sola açılır. Sola açılmış bir alt menünün altındakiler de sola
            // açılır: üstteki panellerin üstüne binmesinler.
            // Beside its row: every menu is one column, its rows reach its sides (docs/adr/9391).
            let right = above_at.x + above.size().width - SUBMENU_OVERLAP;
            let left = above_at.x - sub_size.width + SUBMENU_OVERLAP;
            let fits_right = right + sub_size.width <= bounds.width;
            leftward = if leftward {
                left >= 0.0 || !fits_right
            } else {
                !fits_right
            };
            let x = if leftward { left.max(0.0) } else { right };
            // The row's own top in the panel as laid out (rows with a detail
            // line are as tall as their text).
            let top = row_top(&above, index).unwrap_or_else(|| above_menu.offset(index));
            let y = (above_at.y + top - PADDING - above_scroll)
                .min(bounds.height - sub_size.height)
                .max(0.0);
            let at = Point::new(x, y);

            children.push(node.clone().move_to(at));
            match above_menu.submenu_of(index) {
                Some(menu) => above_menu = menu,
                None => break,
            }
            above = node;
            above_at = at;
            above_scroll = 0.0;
        }

        layout::Node::with_children(bounds, children)
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        let viewport = layout.bounds();
        let mut layouts = layout.children();

        if let Some(visible) = layouts.next()
            && let Some(main) = visible.children().next()
        {
            let window = visible.bounds();
            let content = main.bounds();
            let clipped = content.height > window.height + 0.5;
            // The box's shadow, under the layer that clips the box to the window.
            let t = Tokens::of(theme);
            renderer.fill_quad(
                renderer::Quad {
                    bounds: window,
                    border: border::rounded(crate::theme::shape::md()),
                    shadow: crate::theme::shape::shadow(crate::theme::shape::Level::Pop, &t),
                    ..renderer::Quad::default()
                },
                Background::Color(t.popover),
            );
            renderer.with_layer(window, |renderer| {
                self.main.as_widget().draw(
                    self.main_tree,
                    renderer,
                    theme,
                    style,
                    main,
                    cursor,
                    &window,
                );
            });
            if clipped {
                // Over the panel's own layer: drawn in the one under it, the
                // panel's ground would hide the edge and the scroll thumb.
                renderer.with_layer(window, |renderer| {
                    // The box closed where the panel is cut, and where the window is on it.
                    renderer.fill_quad(
                        renderer::Quad {
                            bounds: window,
                            border: iced::Border {
                                color: t.border_strong(),
                                width: 1.0,
                                radius: crate::theme::shape::md().into(),
                            },
                            ..renderer::Quad::default()
                        },
                        Background::Color(Color::TRANSPARENT),
                    );
                    let track = window.height - 2.0 * SCROLLBAR_INSET;
                    let thumb = (track * window.height / content.height)
                        .max(24.0)
                        .min(track);
                    let travel = (content.height - window.height).max(1.0);
                    let offset = (window.y - content.y) / travel;
                    renderer.fill_quad(
                        renderer::Quad {
                            bounds: Rectangle {
                                x: window.x + window.width - SCROLLBAR - SCROLLBAR_INSET,
                                y: window.y + SCROLLBAR_INSET + (track - thumb) * offset,
                                width: SCROLLBAR,
                                height: thumb,
                            },
                            border: border::rounded(SCROLLBAR / 2.0),
                            ..renderer::Quad::default()
                        },
                        Background::Color(t.muted.scale_alpha(0.55)),
                    );
                });
            }
        }

        // Each submenu in a layer of its own, over the panel it opened from.
        for (level, layout) in layouts.enumerate() {
            if let Some(sub) = self.subs.get(level) {
                renderer.with_layer(viewport, |renderer| {
                    sub.as_widget().draw(
                        &self.sub_trees[level],
                        renderer,
                        theme,
                        style,
                        layout,
                        cursor,
                        &viewport,
                    );
                });
            }
        }
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let over = self.is_over(layout, cursor);
        let target = cursor
            .position()
            .and_then(|position| self.target_at(layout, position));

        match event {
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                match target {
                    Some(Target::Main(index)) => {
                        let submenu = self.menu.submenu_of(index).map(|_| index);
                        self.set_submenu(0, submenu, shell);
                    }
                    Some(Target::Sub(level, index)) if level + 1 < DEPTH => {
                        let submenu = self
                            .menu_at(level)
                            .and_then(|menu| menu.submenu_of(index))
                            .map(|_| index);
                        self.set_submenu(level + 1, submenu, shell);
                    }
                    _ => {}
                }

                let selectable = target.filter(|target| self.selectable(*target));

                // Menünün dışına çıkınca vurgu kalkar; alt menü açık kalır.
                if over || self.state.hovered.is_some() {
                    self.set_hovered(selectable, shell);
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(button)) => {
                if over {
                    if *button == mouse::Button::Left {
                        self.state.pressed_inside = true;
                    }
                    shell.capture_event();
                } else {
                    let secondary = *button == mouse::Button::Right
                        || is_control_click(event, self.state.modifiers);

                    self.close(shell);

                    // Sağ tık (macOS'ta Control + tık) alttaki öğeye geçer ve
                    // menüyü orada açar; diğer tıklamalar yalnızca menüyü
                    // kapatır.
                    if !secondary {
                        shell.capture_event();
                    }
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                // Only a click begun in the menu runs a command: the release
                // of the press that opened it may fall on a row.
                let pressed = std::mem::take(&mut self.state.pressed_inside);
                if over {
                    shell.capture_event();

                    if let (true, Some(target)) = (pressed, target) {
                        match cursor
                            .position()
                            .and_then(|position| self.mark_under(layout, target, position))
                        {
                            Some(message) => {
                                // The menu stays, built again from the app's new state.
                                if let Some(message) = message {
                                    shell.publish(message);
                                }
                                shell.invalidate_layout();
                                shell.request_redraw();
                            }
                            None => self.activate(target, shell),
                        }
                    }
                }
            }
            // Menü açıkken tekerlek menüyü kapatmaz ve alttaki öğelere geçmez
            // (çizim yakınlaşmaz): macOS'ta iki parmakla tıklamanın ardından
            // izleme yüzeyi hemen küçük kaydırma olayları üretir; bunlar
            // menüyü açılır açılmaz kapatıyordu. Yerel menüler de böyledir.
            Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                // A menu taller than the window scrolls under the pointer.
                if let Some(visible) = layout.children().next()
                    && cursor.is_over(visible.bounds())
                {
                    let dy = match delta {
                        mouse::ScrollDelta::Lines { y, .. } => y * item_height(),
                        mouse::ScrollDelta::Pixels { y, .. } => *y,
                    };
                    let before = self.state.scroll;
                    self.state.scroll = (before - dy).max(0.0);
                    if self.state.scroll != before {
                        shell.invalidate_layout();
                        shell.request_redraw();
                    }
                }
                shell.capture_event();
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key,
                text,
                modifiers,
                ..
            }) => {
                if self.searchable && self.typed(key.as_ref(), text.as_deref(), *modifiers, shell) {
                    shell.capture_event();
                } else if self.key(key.as_ref(), shell) {
                    shell.capture_event();
                    self.keep_in_view(layout, shell);
                }
            }
            Event::Window(window::Event::Unfocused) => self.close(shell),
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        let Some(position) = cursor.position() else {
            return mouse::Interaction::None;
        };

        let selectable = self
            .target_at(layout, position)
            .is_some_and(|target| self.selectable(target));

        if selectable {
            mouse::Interaction::Pointer
        } else if self.is_over(layout, cursor) {
            mouse::Interaction::Idle
        } else {
            mouse::Interaction::None
        }
    }
}

/// macOS'un ikincil tıkı: Control basılıyken sol tık. Diğer sistemlerde
/// Control + tık seçime ekleme gibi işlerde kullanıldığı için sağ tık
/// sayılmaz.
pub(super) fn is_control_click(event: &Event, modifiers: keyboard::Modifiers) -> bool {
    control_click(event, modifiers, cfg!(target_os = "macos"))
}

pub(super) fn control_click(event: &Event, modifiers: keyboard::Modifiers, macos: bool) -> bool {
    macos
        && modifiers.control()
        && matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
        )
}

/// A row's mark in the icon column.
#[derive(Clone, Copy)]
pub(super) enum Mark {
    Icon(Icon),
    None,
}
