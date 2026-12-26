//! The command line's console: its state, its widget and its overlay (command_line.rs re-exports it).

use super::*;

/// Komut kutusunun iç durumu.
#[derive(Debug, Default)]
pub(super) struct State {
    /// Giriş kutusu odakta mı; olaylarla güncellenir.
    pub(super) focused: bool,
    /// Giriş kutusunun sınırları; öneri listesi yazıyla hizalanır.
    pub(super) input_bounds: Option<Rectangle>,
    /// Son görülen yazı; değişince liste başa döner.
    pub(super) value: String,
    /// Klavyeyle ya da imleçle vurgulanan öneri; yoksa ilki.
    pub(super) highlighted: Option<usize>,
    /// Listede görünen ilk öneri.
    pub(super) scroll: usize,
    /// Esc ile kapatıldı; yazı değişene kadar açılmaz.
    pub(super) dismissed: bool,
    /// Yazı boşken bütün komutlar listeleniyor.
    pub(super) browsing: bool,
    /// ↑ ile geri getirilen önceki komutun sırası.
    pub(super) recall: Option<usize>,
    /// Bileşenin kendi yazdığı metin (Tab, ↑); değişince geri getirme sürer.
    pub(super) expected: Option<String>,
    /// Uygulamaya en son bildirilen odak (`on_focus`).
    pub(super) reported: bool,
}

impl State {
    pub(super) fn close_list(&mut self) {
        self.browsing = false;
        self.dismissed = false;
        self.highlighted = None;
        self.scroll = 0;
    }
}

pub(super) struct Console<'a, Message> {
    pub(super) log: Element<'a, Message>,
    pub(super) input: Element<'a, Message>,
    pub(super) controls: Element<'a, Control>,
    pub(super) input_id: widget::Id,
    pub(super) value: &'a str,
    pub(super) suggestions: Vec<Suggestion<'a, Message>>,
    /// Öneri listesinde ad sütununun genişliği (bütün komutlara göre).
    pub(super) name_width: f32,
    pub(super) recall: Vec<&'a str>,
    pub(super) callbacks: Callbacks<'a, Message>,
    /// "Geçmiş" düğmesinin mesajı.
    pub(super) expand: Option<Message>,
    /// Çizim sırasında giriş işaretinin rengini belirleyen odak bilgisi.
    pub(super) focus: Rc<Cell<bool>>,
    /// Açık öneri listesinin bu kareki içeriği.
    pub(super) panel: Option<Element<'a, Message>>,
    /// Boşluk Enter gibidir.
    pub(super) space_submits: bool,
    /// Öneriler açıkken Esc yazılanı da siler.
    pub(super) escape_clears: bool,
    /// Yazılan tam bir addır (`CommandLine::exact`).
    pub(super) exact: bool,
}

impl<'a, Message: Clone + 'a> Console<'a, Message> {
    pub(super) fn is_open(&self, state: &State) -> bool {
        state.focused
            && !state.dismissed
            && state.recall.is_none()
            && (state.browsing || !self.value.trim().is_empty())
            && !self.suggestions.is_empty()
    }

    pub(super) fn highlighted(&self, state: &State) -> usize {
        state
            .highlighted
            .unwrap_or(0)
            .min(self.suggestions.len().saturating_sub(1))
    }

    /// Girişe metin yazar; değişiklik bileşenin kendisindendir.
    pub(super) fn set_value(
        &self,
        state: &mut State,
        value: String,
        shell: &mut Shell<'_, Message>,
    ) {
        if let Some(on_input) = &self.callbacks.on_input {
            state.expected = Some(value.clone());
            shell.publish(on_input(value));
        }
    }

    /// Giriş kutusunun odağını ve sınırlarını okur.
    pub(super) fn probe(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer) {
        let mut probe = Probe {
            target: self.input_id.clone(),
            focused: false,
            bounds: None,
        };

        self.input
            .as_widget_mut()
            .operate(&mut tree.children[1], layout, renderer, &mut probe);

        let state = tree.state.downcast_mut::<State>();
        state.focused = probe.focused;
        state.input_bounds = probe.bounds;
    }

    /// Odak, uygulamaya son bildirilenden farklıysa `on_focus` ile bildirir.
    pub(super) fn report_focus(&self, state: &mut State, shell: &mut Shell<'_, Message>) {
        if state.reported != state.focused {
            state.reported = state.focused;

            if let Some(on_focus) = &self.callbacks.on_focus {
                shell.publish(on_focus(state.focused));
            }
        }
    }

    /// Giriş odaktayken basılan tuş; ele alındıysa `true`.
    pub(super) fn key(
        &self,
        key: Named,
        state: &mut State,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let open = self.is_open(state);
        // The name as typed, not the row the list put first.
        let as_typed = self.exact && state.highlighted.is_none();

        match key {
            Named::ArrowDown | Named::ArrowUp if open => {
                let count = self.suggestions.len();
                let current = self.highlighted(state);
                let next = if key == Named::ArrowDown {
                    (current + 1) % count
                } else {
                    (current + count - 1) % count
                };

                state.highlighted = Some(next);

                if next < state.scroll {
                    state.scroll = next;
                } else if next >= state.scroll + VISIBLE_ROWS {
                    state.scroll = next + 1 - VISIBLE_ROWS;
                }
            }
            Named::ArrowUp
                if !self.recall.is_empty() && (self.value.is_empty() || state.recall.is_some()) =>
            {
                let next = state
                    .recall
                    .map_or(0, |index| (index + 1).min(self.recall.len() - 1));

                state.recall = Some(next);
                self.set_value(state, self.recall[next].to_owned(), shell);
            }
            Named::ArrowDown if state.recall.is_some() => {
                let next = state.recall.and_then(|index| index.checked_sub(1));

                state.recall = next;
                self.set_value(
                    state,
                    next.map_or_else(String::new, |index| self.recall[index].to_owned()),
                    shell,
                );
            }
            Named::ArrowDown if self.value.trim().is_empty() => {
                state.browsing = true;
                state.dismissed = false;
            }
            Named::Tab if open => {
                let text = self.suggestions[self.highlighted(state)].text();
                self.set_value(state, text, shell);
            }
            Named::Enter if open && !as_typed => {
                accept(
                    &self.suggestions[self.highlighted(state)],
                    &self.callbacks,
                    shell,
                );
                state.close_list();
            }
            Named::Space if open && self.space_submits && !as_typed => {
                accept(
                    &self.suggestions[self.highlighted(state)],
                    &self.callbacks,
                    shell,
                );
                state.close_list();
            }
            Named::Space if self.space_submits => {
                if let Some(on_submit) = &self.callbacks.on_submit {
                    shell.publish(on_submit.clone());
                }
            }
            Named::Escape if open && self.escape_clears => {
                state.close_list();
                self.set_value(state, String::new(), shell);
            }
            Named::Escape if open => {
                state.dismissed = true;
                state.browsing = false;
            }
            Named::Escape if !self.value.is_empty() => {
                state.recall = None;
                self.set_value(state, String::new(), shell);
            }
            _ => return false,
        }

        true
    }
}

impl<'a, Message: Clone + 'a> Widget<Message, Theme, Renderer> for Console<'a, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![
            Tree::new(&self.log),
            Tree::new(&self.input),
            Tree::new(&self.controls),
            Tree::empty(),
        ]
    }

    fn diff(&self, tree: &mut Tree) {
        if tree.children.len() == 4 {
            tree.children[0].diff(&self.log);
            tree.children[1].diff(&self.input);
            tree.children[2].diff(&self.controls);
        } else {
            tree.children = self.children();
        }

        let state = tree.state.downcast_mut::<State>();

        if state.value != self.value {
            let own = state.expected.take().as_deref() == Some(self.value);

            state.value = self.value.to_owned();
            state.highlighted = None;
            state.scroll = 0;
            state.dismissed = false;

            if !own {
                state.recall = None;
            }
        }

        let count = self.suggestions.len();

        if state.highlighted.is_some_and(|index| index >= count) {
            state.highlighted = None;
        }

        state.scroll = state.scroll.min(count.saturating_sub(VISIBLE_ROWS));
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let width = limits.max().width;

        let log = self.log.as_widget_mut().layout(
            &mut tree.children[0],
            renderer,
            &layout::Limits::new(Size::ZERO, Size::new(width, limits.max().height)),
        );
        let log_height = log.size().height;

        let controls = self.controls.as_widget_mut().layout(
            &mut tree.children[2],
            renderer,
            &layout::Limits::new(Size::ZERO, Size::new(width, input_height())),
        );
        let controls_size = controls.size();

        let input = self.input.as_widget_mut().layout(
            &mut tree.children[1],
            renderer,
            &layout::Limits::new(
                Size::ZERO,
                Size::new(
                    (width - controls_size.width - PADDING_X).max(0.0),
                    input_height(),
                ),
            ),
        );

        // Üstte ve geçmişle giriş arasında birer piksellik çizgi; geçmiş
        // yoksa yalnız üstteki.
        let input_y = 1.0 + log_height + if log_height > 0.0 { 1.0 } else { 0.0 };

        layout::Node::with_children(
            Size::new(width, input_y + input_height()),
            vec![
                log.move_to(Point::new(0.0, 1.0)),
                input.move_to(Point::new(0.0, input_y)),
                controls.move_to(Point::new(
                    width - controls_size.width - PADDING_X,
                    input_y + (input_height() - controls_size.height) / 2.0,
                )),
            ],
        )
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let mut layouts = layout.children();
        let (Some(log_layout), Some(input_layout), Some(controls_layout)) =
            (layouts.next(), layouts.next(), layouts.next())
        else {
            return;
        };

        // Iced 0.14 accepts printable `text` even on Cmd-S. Do not let the
        // focused input consume host chords; keep its A/C/X/V editing keys.
        if super::super::key_focus::host_character_chord(event) {
            self.probe(tree, input_layout, renderer);
            self.report_focus(tree.state.downcast_mut::<State>(), shell);
            return;
        }

        // Öneri listesi ve geçmiş tuşları yazı kutusundan önce ele alınır.
        if let Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(named),
            modifiers,
            ..
        }) = event
        {
            self.probe(tree, input_layout, renderer);

            let state = tree.state.downcast_mut::<State>();

            // Son olaydan bu yana bir görevle gelen odak tuştan önce bildirilir.
            self.report_focus(state, shell);

            // Boş satırda, liste kapalıyken Esc: uygulamanın vazgeçme
            // mesajı gider, giriş odağı bırakır.
            if state.focused
                && *named == Named::Escape
                && !modifiers.command()
                && !modifiers.alt()
                && !self.is_open(state)
                && self.value.is_empty()
                && let Some(cancel) = self.callbacks.on_cancel.clone()
            {
                state.recall = None;
                state.close_list();
                shell.publish(cancel);
                self.input.as_widget_mut().operate(
                    &mut tree.children[1],
                    input_layout,
                    renderer,
                    &mut operation::focusable::unfocus(),
                );
                self.probe(tree, input_layout, renderer);
                self.report_focus(tree.state.downcast_mut::<State>(), shell);
                shell.capture_event();
                shell.request_redraw();
                return;
            }

            if state.focused
                && !modifiers.command()
                && !modifiers.alt()
                && self.key(*named, state, shell)
            {
                // Programla değişen yazıda imleç sona geçer.
                self.input.as_widget_mut().operate(
                    &mut tree.children[1],
                    input_layout,
                    renderer,
                    &mut operation::text_input::move_cursor_to_end(self.input_id.clone()),
                );

                shell.capture_event();
                shell.request_redraw();
                return;
            }
        }

        self.log.as_widget_mut().update(
            &mut tree.children[0],
            event,
            log_layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );

        let modifiers = super::super::key_focus::text_modifiers(event);
        for event in modifiers.iter().chain(std::iter::once(event)) {
            self.input.as_widget_mut().update(
                &mut tree.children[1],
                event,
                input_layout,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }

        let mut pressed = Vec::new();
        let mut local = Shell::new(&mut pressed);

        self.controls.as_widget_mut().update(
            &mut tree.children[2],
            event,
            controls_layout,
            cursor,
            renderer,
            clipboard,
            &mut local,
            viewport,
        );

        propagate(&local, shell);
        drop(local);

        for control in pressed {
            match control {
                Control::Browse => {
                    let state = tree.state.downcast_mut::<State>();
                    state.browsing = true;
                    state.dismissed = false;
                    state.recall = None;

                    self.input.as_widget_mut().operate(
                        &mut tree.children[1],
                        input_layout,
                        renderer,
                        &mut operation::focusable::focus(self.input_id.clone()),
                    );
                    shell.request_redraw();
                }
                Control::Expand => {
                    if let Some(message) = self.expand.clone() {
                        shell.publish(message);
                    }
                }
            }
        }

        if !matches!(event, Event::Mouse(mouse::Event::CursorMoved { .. })) {
            let before = tree.state.downcast_ref::<State>().focused;
            self.probe(tree, input_layout, renderer);

            let state = tree.state.downcast_mut::<State>();

            if state.focused != before {
                if !state.focused {
                    state.close_list();
                    state.recall = None;
                }

                shell.request_redraw();
            }

            self.report_focus(state, shell);
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let mut layouts = layout.children();

        [
            layouts.next().map(|layout| {
                self.log.as_widget().mouse_interaction(
                    &tree.children[0],
                    layout,
                    cursor,
                    viewport,
                    renderer,
                )
            }),
            layouts.next().map(|layout| {
                self.input.as_widget().mouse_interaction(
                    &tree.children[1],
                    layout,
                    cursor,
                    viewport,
                    renderer,
                )
            }),
            layouts.next().map(|layout| {
                self.controls.as_widget().mouse_interaction(
                    &tree.children[2],
                    layout,
                    cursor,
                    viewport,
                    renderer,
                )
            }),
        ]
        .into_iter()
        .flatten()
        .max()
        .unwrap_or_default()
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
        let state = tree.state.downcast_ref::<State>();
        let t = Tokens::of(theme);
        let bounds = layout.bounds();

        self.focus.set(state.focused);

        let mut layouts = layout.children();
        let (Some(log_layout), Some(input_layout), Some(controls_layout)) =
            (layouts.next(), layouts.next(), layouts.next())
        else {
            return;
        };

        let input_y = input_layout.bounds().y;
        let fill = |renderer: &mut Renderer, bounds: Rectangle, color: Color| {
            renderer::Renderer::fill_quad(
                renderer,
                renderer::Quad {
                    bounds,
                    ..renderer::Quad::default()
                },
                Background::Color(color),
            );
        };

        // Zemin, üst kenar ve geçmişle giriş arasındaki çizgi.
        fill(renderer, bounds, t.field);
        fill(
            renderer,
            Rectangle {
                height: 1.0,
                ..bounds
            },
            t.border,
        );
        if log_layout.bounds().height > 0.0 {
            fill(
                renderer,
                Rectangle {
                    y: input_y - 1.0,
                    height: 1.0,
                    ..bounds
                },
                t.border.scale_alpha(0.55),
            );
        }

        // Odaktaki giriş satırı hafifçe aydınlanır; solunda vurgu çizgisi.
        if state.focused {
            let row = Rectangle {
                y: input_y,
                height: input_height(),
                ..bounds
            };

            fill(renderer, row, t.layer(0.035));
            fill(renderer, Rectangle { width: 2.0, ..row }, t.accent);
        }

        self.log.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            log_layout,
            cursor,
            viewport,
        );
        self.input.as_widget().draw(
            &tree.children[1],
            renderer,
            theme,
            style,
            input_layout,
            cursor,
            viewport,
        );
        self.controls.as_widget().draw(
            &tree.children[2],
            renderer,
            theme,
            style,
            controls_layout,
            cursor,
            viewport,
        );
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.custom(
            Some(&self.input_id),
            layout.bounds(),
            tree.state.downcast_mut::<State>(),
        );

        let mut layouts = layout.children();
        let (Some(log_layout), Some(input_layout), Some(controls_layout)) =
            (layouts.next(), layouts.next(), layouts.next())
        else {
            return;
        };

        operation.traverse(&mut |operation| {
            self.log.as_widget_mut().operate(
                &mut tree.children[0],
                log_layout,
                renderer,
                operation,
            );
            self.input.as_widget_mut().operate(
                &mut tree.children[1],
                input_layout,
                renderer,
                operation,
            );
            self.controls.as_widget_mut().operate(
                &mut tree.children[2],
                controls_layout,
                renderer,
                operation,
            );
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
        let Tree {
            state, children, ..
        } = tree;
        let state = state.downcast_mut::<State>();

        if !self.is_open(state) {
            self.panel = None;
            // The input row's own: a prompt chip's menu (Nokta hesabı).
            let row = layout.children().nth(1)?;
            return self.input.as_widget_mut().overlay(
                &mut children[1],
                row,
                renderer,
                viewport,
                translation,
            );
        }

        let row = layout.children().nth(1)?.bounds() + translation;
        let text_x = state
            .input_bounds
            .map_or(row.x + PADDING_X + GLYPH_COLUMN + GAP, |bounds| {
                bounds.x + translation.x
            });

        let highlighted = self.highlighted(state);
        let panel = self.panel.insert(panel(
            &self.suggestions,
            highlighted,
            state.scroll,
            self.name_width,
        ));
        let panel_tree = &mut children[3];

        panel_tree.diff(&*panel);

        Some(overlay::Element::new(Box::new(Suggestions {
            row,
            text_x,
            panel,
            tree: panel_tree,
            state,
            suggestions: &self.suggestions,
            callbacks: &self.callbacks,
        })))
    }
}

/// Açık öneri listesi.
pub(super) struct Suggestions<'a, 'b, Message> {
    /// Giriş satırının penceredeki sınırları; liste üstüne açılır.
    pub(super) row: Rectangle,
    /// Yazının başladığı yer; listedeki komut adları bununla hizalanır.
    pub(super) text_x: f32,
    pub(super) panel: &'b mut Element<'a, Message>,
    pub(super) tree: &'b mut Tree,
    pub(super) state: &'b mut State,
    pub(super) suggestions: &'b [Suggestion<'a, Message>],
    pub(super) callbacks: &'b Callbacks<'a, Message>,
}

impl<Message> Suggestions<'_, '_, Message> {
    /// İmlecin altındaki öneri.
    pub(super) fn row_at(&self, panel: Rectangle, cursor: mouse::Cursor) -> Option<usize> {
        let position = cursor.position_over(panel)?;
        let offset = position.y - panel.y - PANEL_PADDING;
        let visible = self.suggestions.len().min(VISIBLE_ROWS);

        (offset >= 0.0 && offset < visible as f32 * row_height())
            .then(|| self.state.scroll + (offset / row_height()) as usize)
            .filter(|&index| index < self.suggestions.len())
    }
}

impl<Message: Clone> overlay::Overlay<Message, Theme, Renderer> for Suggestions<'_, '_, Message> {
    fn layout(&mut self, renderer: &Renderer, bounds: Size) -> layout::Node {
        let node = self.panel.as_widget_mut().layout(
            self.tree,
            renderer,
            &layout::Limits::new(Size::ZERO, bounds),
        );
        let size = node.size();

        // Komut adları yazının başladığı yere hizalanır.
        let x = (self.text_x - PANEL_PADDING - ROW_PADDING - ROW_ICON - ROW_SPACING)
            .min(bounds.width - size.width)
            .max(0.0);

        // Giriş satırının üstüne, sığmazsa altına açılır.
        let above = self.row.y - PANEL_GAP - size.height;
        let y = if above >= 0.0 {
            above
        } else {
            (self.row.y + self.row.height + PANEL_GAP).min((bounds.height - size.height).max(0.0))
        };

        layout::Node::with_children(bounds, vec![node.move_to(Point::new(x, y))])
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        let Some(panel) = layout.children().next() else {
            return;
        };

        self.panel.as_widget().draw(
            self.tree,
            renderer,
            theme,
            style,
            panel,
            cursor,
            &layout.bounds(),
        );

        // Liste kayıyorsa sağ kenarda konumu gösteren ince çubuk.
        let count = self.suggestions.len();

        if count > VISIBLE_ROWS {
            let bounds = panel.bounds();
            let track = VISIBLE_ROWS as f32 * row_height();
            let thumb = Rectangle {
                x: bounds.x + bounds.width - 3.5,
                y: bounds.y + PANEL_PADDING + track * self.state.scroll as f32 / count as f32,
                width: 2.0,
                height: track * VISIBLE_ROWS as f32 / count as f32,
            };

            renderer::Renderer::fill_quad(
                renderer,
                renderer::Quad {
                    bounds: thumb,
                    border: border::rounded(1.0),
                    ..renderer::Quad::default()
                },
                Background::Color(Tokens::of(theme).muted.scale_alpha(0.6)),
            );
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
        let Some(panel) = layout.children().next() else {
            return;
        };
        let bounds = panel.bounds();
        let over = cursor.is_over(bounds);

        match event {
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                if let Some(index) = self.row_at(bounds, cursor)
                    && self.state.highlighted != Some(index)
                {
                    self.state.highlighted = Some(index);
                    shell.request_redraw();
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if let Some(suggestion) = self
                    .row_at(bounds, cursor)
                    .and_then(|index| self.suggestions.get(index))
                {
                    accept(suggestion, self.callbacks, shell);
                    self.state.close_list();
                    shell.request_redraw();
                }
            }
            Event::Mouse(mouse::Event::WheelScrolled { delta }) if over => {
                let rows = match delta {
                    mouse::ScrollDelta::Lines { y, .. } => y.round(),
                    mouse::ScrollDelta::Pixels { y, .. } => (y / row_height()).round(),
                };
                let limit = self.suggestions.len().saturating_sub(VISIBLE_ROWS);
                let scroll = (self.state.scroll as f32 - rows).clamp(0.0, limit as f32) as usize;

                if scroll != self.state.scroll {
                    self.state.scroll = scroll;
                    shell.request_redraw();
                }
            }
            _ => {}
        }

        // Listenin üzerindeki fare olayları alttaki öğelere geçmez; böylece
        // tıklamak giriş kutusunun odağını da bozmaz.
        if over && matches!(event, Event::Mouse(_)) {
            shell.capture_event();
        }
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        let Some(panel) = layout.children().next() else {
            return mouse::Interaction::None;
        };

        if self.row_at(panel.bounds(), cursor).is_some() {
            mouse::Interaction::Pointer
        } else if cursor.is_over(panel.bounds()) {
            mouse::Interaction::Idle
        } else {
            mouse::Interaction::None
        }
    }
}
