//! The dock space as a widget: its layout, events, drawing and overlays (docking.rs re-exports it).

use super::*;

impl<'a, K, Message> Widget<Message, Theme, Renderer> for DockSpace<'a, K, Message>
where
    K: Copy + PartialEq + 'static,
    Message: Clone + 'a,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<K>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::new(
            self.stacks.iter().map(|entry| entry.shown).collect(),
        ))
    }

    fn children(&self) -> Vec<Tree> {
        std::iter::once(Tree::new(&self.center))
            .chain(self.stacks.iter().map(Entry::tree))
            .collect()
    }

    /// Gövde ağaçları panellerine göre eşlenir: panel başka yığına taşınınca
    /// ya da sekmesi arkaya geçip geri gelince durumu korunur.
    fn diff(&self, tree: &mut Tree) {
        let Tree {
            state, children, ..
        } = tree;
        let state = state.downcast_mut::<State<K>>();

        match children.first_mut() {
            Some(center) => center.diff(&self.center),
            None => children.push(Tree::new(&self.center)),
        }

        let mut bodies: Vec<(K, Tree)> = Vec::new();
        let mut shells: Vec<Tree> = Vec::new();

        for (key, mut shell) in state.shown.drain(..).zip(children.drain(1..)) {
            if let Some(key) = key
                && let Some(body) = shell.children.get_mut(BODY)
            {
                bodies.push((key, std::mem::replace(body, Tree::empty())));
            }

            shells.push(shell);
        }

        let mut shells = shells.into_iter();

        for entry in &self.stacks {
            let mut shell = shells.next().unwrap_or_else(Tree::empty);
            entry.diff(&mut shell);

            let taken = entry
                .shown
                .and_then(|key| take(&mut bodies, key).or_else(|| take(&mut state.stash, key)));

            shell.children[BODY] = match taken {
                Some(mut body) => {
                    body.diff(&entry.parts[BODY]);
                    body
                }
                None => Tree::new(&entry.parts[BODY]),
            };

            children.push(shell);
            state.shown.push(entry.shown);
        }

        // Görünmeyen panellerin gövdeleri saklanır.
        for (key, body) in bodies {
            state.stash.retain(|(stashed, _)| *stashed != key);
            state.stash.push((key, body));
        }

        let excess = state.stash.len().saturating_sub(STASH);
        state.stash.drain(..excess);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> Node {
        let size = limits.resolve(Length::Fill, Length::Fill, Size::ZERO);
        let header = tabs::height();
        let Tree {
            state, children, ..
        } = tree;
        let state = state.downcast_mut::<State<K>>();

        let docked: Vec<Docked> = self
            .stacks
            .iter()
            .filter_map(|entry| match entry.slot {
                Slot::Docked(side, _) => Some(Docked {
                    side,
                    weight: entry.weight,
                    collapsed: entry.collapsed,
                }),
                Slot::Floating(_) => None,
            })
            .collect();
        let plan = plan(
            size,
            self.sizes,
            &docked,
            header,
            Size::new(
                typography::scaled(MIN_CENTER.width),
                typography::scaled(MIN_CENTER.height),
            ),
        );

        let center = self
            .center
            .as_widget_mut()
            .layout(
                &mut children[0],
                renderer,
                &layout::Limits::new(Size::ZERO, plan.center.size()),
            )
            .move_to(plan.center.position());

        state.frames.resize_with(self.stacks.len(), Frame::default);

        let mut docked = plan.stacks.iter();
        let mut nodes = Vec::with_capacity(1 + self.stacks.len());
        nodes.push(center);

        for ((entry, tree), frame) in self
            .stacks
            .iter_mut()
            .zip(children.iter_mut().skip(1))
            .zip(state.frames.iter_mut())
        {
            let bounds = match entry.float {
                Some(bounds) => place(bounds, entry.collapsed, header, size),
                None => docked.next().copied().unwrap_or_default(),
            };

            nodes.push(entry.layout(tree, renderer, bounds, frame));
        }

        state.plan = plan;

        Node::with_children(size, nodes)
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &IcedEvent,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let origin = Vector::new(bounds.x, bounds.y);

        // Süren sürükleme fareyi tek başına kullanır.
        if let Some(gesture) = tree.state.downcast_ref::<State<K>>().gesture.clone() {
            let state = tree.state.downcast_mut::<State<K>>();

            if let IcedEvent::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(key::Named::Escape),
                ..
            }) = event
                && matches!(gesture, Gesture::Drag { .. })
            {
                state.gesture = None;
                shell.request_redraw();
                shell.capture_event();
                return;
            }

            if let IcedEvent::Mouse(mouse_event) = event {
                match (gesture, mouse_event) {
                    (
                        Gesture::Press {
                            key,
                            entry,
                            tab,
                            origin: start,
                        },
                        mouse::Event::CursorMoved { position },
                    ) => {
                        if position.distance(start) > tabs::DRAG {
                            let drop = self.drop(state, entry, tab, *position - origin);

                            state.gesture = Some(Gesture::Drag {
                                key,
                                entry,
                                tab,
                                cursor: *position,
                                drop,
                            });
                            state.hovered = None;
                            shell.request_redraw();
                        }
                    }
                    (
                        Gesture::Drag {
                            key, entry, tab, ..
                        },
                        mouse::Event::CursorMoved { position },
                    ) => {
                        let drop = self.drop(state, entry, tab, *position - origin);

                        state.gesture = Some(Gesture::Drag {
                            key,
                            entry,
                            tab,
                            cursor: *position,
                            drop,
                        });
                        shell.request_redraw();
                    }
                    (Gesture::Drag { key, drop, .. }, mouse::Event::ButtonReleased(_)) => {
                        state.gesture = None;

                        if let Some(drop) = drop {
                            shell.publish((self.on_event)(Event::Moved(key, drop.target)));
                        }

                        shell.request_redraw();
                    }
                    (
                        Gesture::Sash {
                            line,
                            origin: start,
                            sizes,
                        },
                        mouse::Event::CursorMoved { position },
                    ) => {
                        if let Some(event) = self.drag_sash(state, line, start, &sizes, *position) {
                            shell.publish((self.on_event)(event));
                        }
                    }
                    (
                        Gesture::Move {
                            float,
                            origin: start,
                            start: rect,
                        },
                        mouse::Event::CursorMoved { position },
                    ) => {
                        let moved = Rectangle {
                            x: rect.x + position.x - start.x,
                            y: rect.y + position.y - start.y,
                            ..rect
                        };
                        let placed = place(moved, false, tabs::height(), bounds.size());

                        shell.publish((self.on_event)(Event::Placed(
                            float,
                            Rectangle {
                                height: rect.height,
                                ..placed
                            },
                        )));
                    }
                    (
                        Gesture::Resize {
                            float,
                            right,
                            bottom,
                            origin: start,
                            start: rect,
                        },
                        mouse::Event::CursorMoved { position },
                    ) => {
                        let width = if right {
                            (rect.width + position.x - start.x)
                                .clamp(MIN_FLOAT.width, bounds.width - rect.x)
                        } else {
                            rect.width
                        };
                        let height = if bottom {
                            (rect.height + position.y - start.y)
                                .clamp(MIN_FLOAT.height, bounds.height - rect.y)
                        } else {
                            rect.height
                        };

                        shell.publish((self.on_event)(Event::Placed(
                            float,
                            Rectangle {
                                width: width.round(),
                                height: height.round(),
                                ..rect
                            },
                        )));
                    }
                    (_, mouse::Event::ButtonReleased(_)) => {
                        // Sürüklerken bildirilen boyut ya da konum son
                        // hâlini aldı.
                        if !matches!(state.gesture, Some(Gesture::Press { .. })) {
                            shell.publish((self.on_event)(Event::Settled));
                        }

                        state.gesture = None;
                        shell.request_redraw();
                    }
                    _ => {}
                }

                shell.capture_event();
                return;
            }
        }

        let hit = cursor
            .position()
            .and_then(|point| self.hit(tree.state.downcast_ref::<State<K>>(), point - origin));

        {
            let state = tree.state.downcast_mut::<State<K>>();

            if let IcedEvent::Mouse(mouse::Event::CursorMoved { .. } | mouse::Event::CursorLeft) =
                event
                && state.hovered != hit
            {
                state.hovered = hit;
                shell.request_redraw();
            }
        }

        if let Some(handled) = self.press(tree, event, hit, cursor, origin, shell)
            && handled
        {
            shell.capture_event();
            shell.request_redraw();
            return;
        }

        // Parçalar: yüzen pencereler önden arkaya, sonra yuvadaki yığınlar
        // ve orta. Gerçek imleci yalnızca imlecin üzerinde olduğu pencere
        // alır; yüzen pencerenin altında kalan içerik imleci görmez.
        let over = hit
            .and_then(Hit::entry)
            .filter(|index| self.stacks[*index].is_floating());
        let covered = if over.is_some() {
            cursor.levitate()
        } else {
            cursor
        };

        let Tree { children, .. } = tree;
        let mut layouts = layout.children();
        let Some(center_layout) = layouts.next() else {
            return;
        };
        let layouts: Vec<Layout<'_>> = layouts.collect();

        let order: Vec<usize> = (0..self.stacks.len())
            .rev()
            .filter(|index| self.stacks[*index].is_floating())
            .chain((0..self.stacks.len()).filter(|index| !self.stacks[*index].is_floating()))
            .collect();

        for index in order {
            let entry = &mut self.stacks[index];
            let (Some(tree), Some(entry_layout)) =
                (children.get_mut(index + 1), layouts.get(index))
            else {
                continue;
            };
            let entry_cursor = if entry.is_floating() {
                if over == Some(index) {
                    cursor
                } else {
                    cursor.levitate()
                }
            } else {
                covered
            };

            for (part, part_layout) in entry_layout.children().enumerate().take(TABS) {
                if matches!(part, CHEVRON | PREV | NEXT) || (part == BODY && entry.shown.is_none())
                {
                    continue;
                }

                entry.parts[part].as_widget_mut().update(
                    &mut tree.children[part],
                    event,
                    part_layout,
                    entry_cursor,
                    renderer,
                    clipboard,
                    shell,
                    viewport,
                );

                if shell.is_event_captured() {
                    return;
                }
            }
        }

        // Yüzen pencerenin üzerindeki basış ve tekerlek arkadaki içeriğe
        // geçmez.
        if over.is_some()
            && matches!(
                event,
                IcedEvent::Mouse(
                    mouse::Event::ButtonPressed(_) | mouse::Event::WheelScrolled { .. }
                )
            )
        {
            shell.capture_event();
            return;
        }

        self.center.as_widget_mut().update(
            &mut children[0],
            event,
            center_layout,
            covered,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let state = tree.state.downcast_ref::<State<K>>();
        let bounds = layout.bounds();
        let origin = Vector::new(bounds.x, bounds.y);

        match &state.gesture {
            Some(Gesture::Drag { .. } | Gesture::Move { .. }) => {
                return mouse::Interaction::Grabbing;
            }
            Some(Gesture::Sash { line, .. }) => {
                if let Some(sash) = state.plan.lines.get(*line).and_then(|line| line.sash) {
                    return sash.interaction();
                }
            }
            Some(Gesture::Resize { right, bottom, .. }) => {
                return resize_interaction(*right, *bottom);
            }
            Some(Gesture::Press { .. }) | None => {}
        }

        let hit = cursor
            .position()
            .and_then(|point| self.hit(state, point - origin));
        let mut layouts = layout.children();
        let center_layout = layouts.next();
        let layouts: Vec<Layout<'_>> = layouts.collect();

        let child = |index: usize, part: usize| {
            let (Some(entry), Some(entry_layout)) = (self.stacks.get(index), layouts.get(index))
            else {
                return mouse::Interaction::None;
            };
            let Some(part_layout) = entry_layout.children().nth(part) else {
                return mouse::Interaction::None;
            };

            entry.parts[part].as_widget().mouse_interaction(
                &tree.children[index + 1].children[part],
                part_layout,
                cursor,
                viewport,
                renderer,
            )
        };

        match hit {
            Some(Hit::Line(line)) => state.plan.lines[line]
                .sash
                .map_or(mouse::Interaction::None, Sash::interaction),
            Some(Hit::Resize(_, right, bottom)) => resize_interaction(right, bottom),
            Some(Hit::Close(..) | Hit::Chevron(_)) => mouse::Interaction::Pointer,
            Some(Hit::Prev(index))
                if state
                    .frames
                    .get(index)
                    .is_some_and(|frame| frame.scroll.can_back()) =>
            {
                mouse::Interaction::Pointer
            }
            Some(Hit::Next(index))
                if state
                    .frames
                    .get(index)
                    .is_some_and(|frame| frame.scroll.can_forth()) =>
            {
                mouse::Interaction::Pointer
            }
            Some(Hit::Header(index)) if self.stacks[index].is_floating() => {
                mouse::Interaction::Grab
            }
            Some(Hit::Menu(index)) => child(index, MENU),
            Some(Hit::Actions(index)) => child(index, ACTIONS),
            Some(Hit::Body(index)) => match child(index, BODY) {
                mouse::Interaction::None if self.stacks[index].is_floating() => {
                    mouse::Interaction::Idle
                }
                interaction => interaction,
            },
            Some(Hit::Center) => center_layout.map_or(mouse::Interaction::None, |center| {
                self.center.as_widget().mouse_interaction(
                    &tree.children[0],
                    center,
                    cursor,
                    viewport,
                    renderer,
                )
            }),
            _ => mouse::Interaction::None,
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<State<K>>();
        let bounds = layout.bounds();
        let origin = Vector::new(bounds.x, bounds.y);
        let t = Tokens::of(theme);
        let Some(clip) = bounds.intersection(viewport) else {
            return;
        };

        let mut layouts = layout.children();
        let Some(center_layout) = layouts.next() else {
            return;
        };
        let layouts: Vec<Layout<'_>> = layouts.collect();

        let hit = cursor
            .position()
            .and_then(|point| self.hit(state, point - origin));
        let dragging =
            state.gesture.is_some() && !matches!(state.gesture, Some(Gesture::Press { .. }));
        let over = hit
            .and_then(Hit::entry)
            .filter(|index| self.stacks[*index].is_floating());
        let covered = if over.is_some() || dragging {
            cursor.levitate()
        } else {
            cursor
        };

        self.center.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            center_layout,
            covered,
            viewport,
        );

        // Alanların zemini ve çizgileri.
        for area in state.plan.areas.iter().flatten() {
            fill(renderer, *area + origin, t.surface);
        }

        for (index, line) in state.plan.lines.iter().enumerate() {
            let active = match &state.gesture {
                Some(Gesture::Sash { line: dragged, .. }) => *dragged == index,
                _ => state.gesture.is_none() && hit == Some(Hit::Line(index)),
            };

            fill(renderer, line.bounds + origin, t.border);

            if active && line.sash.is_some() {
                fill(renderer, line.grab() + origin, t.accent.scale_alpha(0.0));

                let bounds = line.bounds + origin;
                let thick = if line.sash.is_some_and(Sash::horizontal) {
                    Rectangle {
                        x: bounds.x - 1.0,
                        width: 3.0,
                        ..bounds
                    }
                } else {
                    Rectangle {
                        y: bounds.y - 1.0,
                        height: 3.0,
                        ..bounds
                    }
                };

                fill(renderer, thick, t.accent);
            }
        }

        // Yuvadaki yığınlar, sonra yüzen pencereler kendi katmanlarında.
        for (index, entry) in self.stacks.iter().enumerate() {
            if entry.is_floating() {
                continue;
            }

            let (Some(frame), Some(entry_layout)) = (state.frames.get(index), layouts.get(index))
            else {
                continue;
            };

            self.draw_stack(
                index,
                entry,
                &tree.children[index + 1],
                frame,
                *entry_layout,
                state,
                renderer,
                theme,
                &t,
                origin,
                covered,
                &clip,
                hit,
            );
        }

        for (index, entry) in self.stacks.iter().enumerate() {
            if !entry.is_floating() {
                continue;
            }

            let (Some(frame), Some(entry_layout)) = (state.frames.get(index), layouts.get(index))
            else {
                continue;
            };
            let entry_cursor = if over == Some(index) && !dragging {
                cursor
            } else {
                cursor.levitate()
            };

            renderer.with_layer(clip, |renderer| {
                let bounds = frame.bounds + origin;
                let lifted = matches!(state.gesture, Some(Gesture::Move { float, .. } | Gesture::Resize { float, .. }) if Slot::Floating(float) == entry.slot);

                renderer.fill_quad(
                    Quad {
                        bounds,
                        border: Border {
                            color: t.border,
                            width: 1.0,
                            radius: radius().into(),
                        },
                        shadow: Shadow {
                            color: t.shadow(),
                            offset: Vector::new(0.0, if lifted { 8.0 } else { 3.0 }),
                            blur_radius: if lifted { 24.0 } else { 12.0 },
                        },
                        ..Quad::default()
                    },
                    Background::Color(t.popover),
                );

                self.draw_stack(
                    index,
                    entry,
                    &tree.children[index + 1],
                    frame,
                    *entry_layout,
                    state,
                    renderer,
                    theme,
                    &t,
                    origin,
                    entry_cursor,
                    &clip,
                    hit,
                );

                if !entry.collapsed {
                    draw_grip(renderer, &t, bounds);
                }
            });
        }

        // Sürükleme: bırakılacak yer, sekmenin gireceği aralık ve imlecin
        // yanında sürüklenen sekme.
        if let Some(Gesture::Drag {
            entry,
            tab,
            cursor: position,
            drop,
            ..
        }) = &state.gesture
        {
            renderer.with_layer(clip, |renderer| {
                if let Some(drop) = drop {
                    renderer.fill_quad(
                        Quad {
                            bounds: drop.preview + origin,
                            border: Border {
                                color: t.accent,
                                width: 1.0,
                                radius: crate::theme::shape::radius(2.0).into(),
                            },
                            ..Quad::default()
                        },
                        Background::Color(t.accent.scale_alpha(0.16)),
                    );

                    if let Some(marker) = drop.marker {
                        renderer.fill_quad(
                            Quad {
                                bounds: marker + origin,
                                border: border::rounded(1.0),
                                ..Quad::default()
                            },
                            Background::Color(t.accent),
                        );
                    }
                }

                self.draw_ghost(*entry, *tab, *position, tree, &layouts, renderer, theme, &t);
            });
        }
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            let mut layouts = layout.children();
            let mut trees = tree.children.iter_mut();

            if let (Some(center_tree), Some(center_layout)) = (trees.next(), layouts.next()) {
                self.center.as_widget_mut().operate(
                    center_tree,
                    center_layout,
                    renderer,
                    operation,
                );
            }

            for ((entry, tree), entry_layout) in self.stacks.iter_mut().zip(trees).zip(layouts) {
                for (part, part_layout) in entry_layout.children().enumerate().take(TABS) {
                    if matches!(part, CHEVRON | PREV | NEXT)
                        || (part == BODY && entry.shown.is_none())
                    {
                        continue;
                    }

                    entry.parts[part].as_widget_mut().operate(
                        &mut tree.children[part],
                        part_layout,
                        renderer,
                        operation,
                    );
                }
            }
        });
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let Self { center, stacks, .. } = self;
        let mut layouts = layout.children();
        let mut trees = tree.children.iter_mut();
        let mut overlays = Vec::new();

        if let (Some(center_tree), Some(center_layout)) = (trees.next(), layouts.next())
            && let Some(overlay) = center.as_widget_mut().overlay(
                center_tree,
                center_layout,
                renderer,
                viewport,
                translation,
            )
        {
            overlays.push(overlay);
        }

        for ((entry, tree), entry_layout) in stacks.iter_mut().zip(trees).zip(layouts) {
            let shown = entry.shown.is_some();

            for ((part, element), (part_tree, part_layout)) in entry
                .parts
                .iter_mut()
                .enumerate()
                .zip(tree.children.iter_mut().zip(entry_layout.children()))
            {
                if part == CHEVRON || (part == BODY && !shown) {
                    continue;
                }

                if let Some(overlay) = element.as_widget_mut().overlay(
                    part_tree,
                    part_layout,
                    renderer,
                    viewport,
                    translation,
                ) {
                    overlays.push(overlay);
                }
            }
        }

        (!overlays.is_empty()).then(|| overlay::Group::with_children(overlays).overlay())
    }
}
