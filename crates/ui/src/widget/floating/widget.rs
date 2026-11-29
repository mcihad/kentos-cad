//! The floating windows as a widget (floating.rs re-exports it).

use super::*;

impl<'a, K, Message> Widget<Message, Theme, Renderer> for Floating<'a, K, Message>
where
    K: Copy + PartialEq + 'static,
    Message: 'a,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<K>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::new(
            self.windows.iter().map(|entry| entry.key).collect(),
        ))
    }

    fn children(&self) -> Vec<Tree> {
        iter::once(Tree::new(&self.base))
            .chain(self.windows.iter().map(Entry::tree))
            .collect()
    }

    /// Pencere ağaçları anahtarlarıyla eşlenir: pencereler öne gelince ya da
    /// biri kapanınca diğerlerinin durumu (ör. odaktaki metin girişi)
    /// karışmaz.
    fn diff(&self, tree: &mut Tree) {
        let Tree {
            state, children, ..
        } = tree;
        let state = state.downcast_mut::<State<K>>();

        match children.first_mut() {
            Some(base) => base.diff(&self.base),
            None => children.push(Tree::new(&self.base)),
        }

        let mut previous: Vec<(K, Tree)> = state.keys.drain(..).zip(children.drain(1..)).collect();

        for entry in &self.windows {
            let tree = match previous.iter().position(|(key, _)| *key == entry.key) {
                Some(index) => {
                    let (_, mut tree) = previous.swap_remove(index);
                    tree.diff_children(&entry.parts);
                    tree
                }
                None => entry.tree(),
            };

            children.push(tree);
            state.keys.push(entry.key);
        }
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.width, self.height)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> Node {
        let area = limits.resolve(self.width, self.height, Size::ZERO);
        let Tree {
            state, children, ..
        } = tree;
        let state = state.downcast_ref::<State<K>>();

        let base = self.base.as_widget_mut().layout(
            &mut children[0],
            renderer,
            &layout::Limits::new(area, area),
        );

        let windows = self
            .windows
            .iter_mut()
            .zip(children.iter_mut().skip(1))
            .map(|(entry, tree)| {
                let gesture = state
                    .gesture
                    .as_ref()
                    .filter(|gesture| gesture.key == entry.key);

                entry.layout(tree, renderer, area, gesture)
            });

        Node::with_children(area, iter::once(base).chain(windows).collect())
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
        let Self {
            base,
            windows: entries,
            on_event,
            ..
        } = self;
        let Tree {
            state, children, ..
        } = tree;
        let state = state.downcast_mut::<State<K>>();

        let bounds = layout.bounds();
        let area = bounds.size();
        let origin = Vector::new(bounds.x, bounds.y);
        let mut layouts = layout.children();
        let Some(base_layout) = layouts.next() else {
            return;
        };
        let windows: Vec<Layout<'_>> = layouts.collect();
        let geometries: Vec<Geometry> = windows
            .iter()
            .zip(entries.iter())
            .map(|(layout, entry)| Geometry::of(*layout, entry.closable))
            .collect();

        if let IcedEvent::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) = event {
            state.modifiers = *modifiers;
        }

        // Süren sürükleme ya da boyutlandırma fareyi tek başına kullanır.
        if let Some(mut gesture) = state.gesture
            && let IcedEvent::Mouse(mouse_event) = event
        {
            match mouse_event {
                mouse::Event::CursorMoved { position } => {
                    let others: Vec<Rectangle> = entries
                        .iter()
                        .zip(&geometries)
                        .filter(|(entry, _)| entry.key != gesture.key)
                        .map(|(_, geometry)| geometry.bounds - origin)
                        .collect();
                    let min_size = entries
                        .iter()
                        .find(|entry| entry.key == gesture.key)
                        .map_or(Size::ZERO, |entry| entry.min_size);

                    state.guides = gesture.follow(
                        *position,
                        area,
                        &others,
                        min_size,
                        !state.modifiers.command(),
                    );
                    state.gesture = Some(gesture);

                    shell.invalidate_layout();
                    shell.request_redraw();
                }
                mouse::Event::ButtonReleased(mouse::Button::Left) => {
                    state.gesture = None;
                    state.guides.clear();

                    if gesture.moved {
                        let placement = Placement::of(gesture.current, area);

                        shell.publish(on_event(match gesture.kind {
                            Kind::Move => Event::Moved {
                                key: gesture.key,
                                placement,
                            },
                            Kind::Resize(edges) => {
                                let explicit = entries.iter().any(|entry| {
                                    entry.key == gesture.key && entry.height.is_some()
                                });

                                Event::Resized {
                                    key: gesture.key,
                                    width: typography::unscaled(gesture.current.width),
                                    height: (edges.top || edges.bottom || explicit)
                                        .then(|| typography::unscaled(gesture.current.height)),
                                    placement,
                                }
                            }
                        }));
                    }

                    shell.invalidate_layout();
                    shell.request_redraw();
                }
                _ => {}
            }

            shell.capture_event();
            return;
        }

        let position = cursor.position();
        let hovered = position.and_then(|point| hit(entries, &geometries, point));

        if let IcedEvent::Mouse(mouse::Event::CursorMoved { .. } | mouse::Event::CursorLeft) = event
        {
            let now = hovered.map(|(index, part)| (entries[index].key, part));

            if now != state.hovered {
                state.hovered = now;
                shell.request_redraw();
            }
        }

        // Başlık, başlık düğmeleri ve kenarlar.
        match event {
            IcedEvent::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if let (Some((index, part)), Some(position)) = (hovered, position) {
                    let entry = &entries[index];
                    let geometry = &geometries[index];

                    if !entry.active {
                        shell.publish(on_event(Event::Raised(entry.key)));
                    }

                    let gesture = |kind| Gesture {
                        key: entry.key,
                        kind,
                        origin: position,
                        start: geometry.bounds - origin,
                        current: geometry.bounds - origin,
                        moved: false,
                    };

                    match part {
                        Part::Edge(edges) => {
                            state.gesture = Some(gesture(Kind::Resize(edges)));
                        }
                        Part::Title => {
                            let now = Instant::now();
                            let double = state.last_press.is_some_and(|(key, last)| {
                                key == entry.key && now.duration_since(last) <= DOUBLE_CLICK
                            });

                            if double {
                                state.last_press = None;
                                shell.publish(on_event(collapse(entry, geometry, origin, area)));
                            } else {
                                state.last_press = Some((entry.key, now));
                                state.gesture = Some(gesture(Kind::Move));
                            }
                        }
                        Part::Toggle | Part::Close => state.pressed = Some((entry.key, part)),
                        Part::Body => {}
                    }

                    if part != Part::Body {
                        shell.capture_event();
                        shell.request_redraw();
                        return;
                    }
                }
            }
            IcedEvent::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if let Some((key, part)) = state.pressed.take() {
                    let released = hovered.map(|(index, part)| (entries[index].key, part));

                    if released == Some((key, part))
                        && let Some(index) = entries.iter().position(|entry| entry.key == key)
                    {
                        shell.publish(on_event(match part {
                            Part::Close => Event::Closed(key),
                            _ => collapse(&entries[index], &geometries[index], origin, area),
                        }));
                    }

                    shell.capture_event();
                    shell.request_redraw();
                    return;
                }
            }
            _ => {}
        }

        // Pencerelerin içeriği, önden arkaya. Gerçek imleci yalnızca
        // imlecin üzerinde olduğu gövde alır.
        for (index, ((entry, tree), layout)) in entries
            .iter_mut()
            .zip(children.iter_mut().skip(1))
            .zip(&windows)
            .enumerate()
            .rev()
        {
            if entry.collapsed {
                continue;
            }

            let Some(body_layout) = layout.children().nth(BODY) else {
                continue;
            };
            let Some(body_viewport) = body_layout.bounds().intersection(viewport) else {
                continue;
            };

            let body_cursor = if hovered == Some((index, Part::Body)) {
                cursor
            } else {
                cursor.levitate()
            };

            entry.parts[BODY].as_widget_mut().update(
                &mut tree.children[BODY],
                event,
                body_layout,
                body_cursor,
                renderer,
                clipboard,
                shell,
                &body_viewport,
            );

            if shell.is_event_captured() {
                return;
            }
        }

        // Pencerenin üzerindeki basış ve tekerlek arkadaki içeriğe geçmez.
        // Bırakma geçer: haritada başlayan sürükleme pencerenin üstünde de
        // biter.
        if hovered.is_some()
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

        let base_cursor = if hovered.is_some() {
            cursor.levitate()
        } else {
            cursor
        };

        base.as_widget_mut().update(
            &mut children[0],
            event,
            base_layout,
            base_cursor,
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

        if let Some(gesture) = &state.gesture {
            return match gesture.kind {
                Kind::Move => mouse::Interaction::Grabbing,
                Kind::Resize(edges) => edges.interaction(),
            };
        }

        let mut layouts = layout.children();
        let Some(base_layout) = layouts.next() else {
            return mouse::Interaction::None;
        };
        let windows: Vec<Layout<'_>> = layouts.collect();
        let geometries: Vec<Geometry> = windows
            .iter()
            .zip(&self.windows)
            .map(|(layout, entry)| Geometry::of(*layout, entry.closable))
            .collect();

        let hovered = cursor
            .position()
            .and_then(|point| hit(&self.windows, &geometries, point));

        match hovered {
            Some((_, Part::Edge(edges))) => edges.interaction(),
            Some((_, Part::Title)) => mouse::Interaction::Grab,
            Some((_, Part::Toggle | Part::Close)) => mouse::Interaction::Pointer,
            Some((index, Part::Body)) => {
                let interaction = windows[index]
                    .children()
                    .nth(BODY)
                    .map(|body| {
                        self.windows[index].parts[BODY]
                            .as_widget()
                            .mouse_interaction(
                                &tree.children[index + 1].children[BODY],
                                body,
                                cursor,
                                viewport,
                                renderer,
                            )
                    })
                    .unwrap_or_default();

                match interaction {
                    mouse::Interaction::None => mouse::Interaction::Idle,
                    interaction => interaction,
                }
            }
            None => self.base.as_widget().mouse_interaction(
                &tree.children[0],
                base_layout,
                cursor,
                viewport,
                renderer,
            ),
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
        let mut layouts = layout.children();
        let Some(base_layout) = layouts.next() else {
            return;
        };
        let windows: Vec<Layout<'_>> = layouts.collect();
        let geometries: Vec<Geometry> = windows
            .iter()
            .zip(&self.windows)
            .map(|(layout, entry)| Geometry::of(*layout, entry.closable))
            .collect();

        let hovered = cursor
            .position()
            .and_then(|point| hit(&self.windows, &geometries, point));

        // Pencerenin altında kalan içerik imleci görmez (ör. model alanı
        // artı imlecini pencerenin altına çizmez).
        let base_cursor = if hovered.is_some() || state.gesture.is_some() {
            cursor.levitate()
        } else {
            cursor
        };

        self.base.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            base_layout,
            base_cursor,
            viewport,
        );

        let Some(clip) = bounds.intersection(viewport) else {
            return;
        };

        let t = Tokens::of(theme);

        for (index, ((entry, tree), layout)) in self
            .windows
            .iter()
            .zip(tree.children.iter().skip(1))
            .zip(&windows)
            .enumerate()
        {
            let geometry = &geometries[index];
            let lifted = state
                .gesture
                .is_some_and(|gesture| gesture.key == entry.key);
            let body_cursor = if hovered == Some((index, Part::Body)) && state.gesture.is_none() {
                cursor
            } else {
                cursor.levitate()
            };

            // Her pencere kendi katmanındadır: arkadaki pencerenin ve
            // haritanın yazıları öndeki pencerenin üstüne çıkmaz.
            renderer.with_layer(clip, |renderer| {
                draw_frame(renderer, &t, geometry, entry, lifted);

                let mut parts = layout.children();

                if let Some(title) = parts.next() {
                    entry.parts[TITLE].as_widget().draw(
                        &tree.children[TITLE],
                        renderer,
                        theme,
                        &renderer::Style { text_color: t.text },
                        title,
                        mouse::Cursor::Unavailable,
                        &clip,
                    );
                }

                for (part, square) in [(TOGGLE, Some(geometry.toggle)), (CLOSE, geometry.close)] {
                    let (Some(glyph), Some(square)) = (parts.next(), square) else {
                        continue;
                    };

                    let which = if part == TOGGLE {
                        Part::Toggle
                    } else {
                        Part::Close
                    };
                    let pressed = state.pressed == Some((entry.key, which));
                    let hot = pressed || state.hovered == Some((entry.key, which));

                    if hot {
                        renderer.fill_quad(
                            Quad {
                                bounds: square,
                                border: border::rounded(crate::theme::shape::radius(3.0)),
                                ..Quad::default()
                            },
                            Background::Color(t.layer(if pressed { 0.12 } else { 0.07 })),
                        );
                    }

                    entry.parts[part].as_widget().draw(
                        &tree.children[part],
                        renderer,
                        theme,
                        &renderer::Style {
                            text_color: if hot { t.text } else { t.muted },
                        },
                        glyph,
                        mouse::Cursor::Unavailable,
                        &clip,
                    );
                }

                if entry.collapsed {
                    return;
                }

                if let (Some(body), Some(body_clip)) =
                    (parts.next(), geometry.body.intersection(&clip))
                {
                    renderer.with_layer(body_clip, |renderer| {
                        entry.parts[BODY].as_widget().draw(
                            &tree.children[BODY],
                            renderer,
                            theme,
                            &renderer::Style { text_color: t.text },
                            body,
                            body_cursor,
                            &body_clip,
                        );
                    });
                }

                if entry.resizable {
                    // Çekilebildiğini çerçevesi söyler, iletişim kutusunda olduğu gibi (docs/adr/0804).
                    let e = state
                        .gesture
                        .filter(|gesture| gesture.key == entry.key)
                        .and_then(|gesture| match gesture.kind {
                            Kind::Resize(edges) => Some(edges),
                            _ => None,
                        })
                        .or(match state.hovered {
                            Some((key, Part::Edge(edges))) if key == entry.key => Some(edges),
                            _ => None,
                        })
                        .unwrap_or_default();
                    crate::widget::sizable::frame_mark(
                        renderer,
                        &t,
                        geometry.bounds,
                        radius(),
                        (e.left, e.right, e.top, e.bottom),
                    );
                }
            });
        }

        if !state.guides.is_empty() {
            let origin = Vector::new(bounds.x, bounds.y);

            renderer.with_layer(clip, |renderer| {
                for guide in &state.guides {
                    draw_guide(renderer, *guide, origin, t.snap());
                }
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

            if let (Some(base_tree), Some(base_layout)) = (trees.next(), layouts.next()) {
                self.base
                    .as_widget_mut()
                    .operate(base_tree, base_layout, renderer, operation);
            }

            for ((entry, tree), layout) in self.windows.iter_mut().zip(trees).zip(layouts) {
                if entry.collapsed {
                    continue;
                }

                if let Some(body) = layout.children().nth(BODY) {
                    entry.parts[BODY].as_widget_mut().operate(
                        &mut tree.children[BODY],
                        body,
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
        let Self { base, windows, .. } = self;
        let mut layouts = layout.children();
        let mut trees = tree.children.iter_mut();
        let mut overlays = Vec::new();

        if let (Some(base_tree), Some(base_layout)) = (trees.next(), layouts.next())
            && let Some(overlay) = base.as_widget_mut().overlay(
                base_tree,
                base_layout,
                renderer,
                viewport,
                translation,
            )
        {
            overlays.push(overlay);
        }

        for ((entry, tree), layout) in windows.iter_mut().zip(trees).zip(layouts) {
            if entry.collapsed {
                continue;
            }

            let Some(body) = layout.children().nth(BODY) else {
                continue;
            };

            if let Some(overlay) = entry.parts[BODY].as_widget_mut().overlay(
                &mut tree.children[BODY],
                body,
                renderer,
                viewport,
                translation,
            ) {
                overlays.push(overlay);
            }
        }

        (!overlays.is_empty()).then(|| overlay::Group::with_children(overlays).overlay())
    }
}

impl<'a, K, Message> From<Floating<'a, K, Message>> for Element<'a, Message>
where
    K: Copy + PartialEq + 'static,
    Message: 'a,
{
    fn from(floating: Floating<'a, K, Message>) -> Self {
        Element::new(floating)
    }
}
