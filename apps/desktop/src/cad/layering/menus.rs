//! A layer's and a group's right-click menu; its Görünüş ▸ is submenus.rs's.

use super::*;

impl App {
    /// A row's context menu: what is done most at its top (make active, hide, lock, isolate, select, zoom), the rest
    /// in submenus by what it is about (Görünürlük, Görünüş, Kenet, Sıra), then the node itself (rename, add, copy,
    /// merge) and Sil. A group has no look of its own and is neither made active, copied nor merged.
    pub fn layer_menu(&self, node: &LayerNode, active: bool) -> Menu<Message> {
        let id = node.id.clone();
        let event = |e: Event| Message::Cad(crate::cad::Event::Layer(e));
        let is_layer = node.kind == LayerNodeType::Layer;
        let icon = |name: &str| crate::icons::from_web(Some(name));
        let mut menu = Menu::new();
        if is_layer {
            menu = menu
                .item(
                    "Etkin katman yap",
                    (!active).then(|| event(Event::Activate(id.clone()))),
                )
                .icon(Icon::Check);
        }
        menu = menu
            .item(
                if node.visible { "Gizle" } else { "Göster" },
                Message::LayerVisible(id.clone()),
            )
            .icon(if node.visible {
                Icon::EyeOff
            } else {
                Icon::Eye
            })
            .shortcut("Boşluk");
        menu = menu
            .item(
                if node.locked { "Kilidi aç" } else { "Kilitle" },
                Message::LayerLocked(id.clone()),
            )
            .icon(if node.locked {
                Icon::Unlock
            } else {
                Icon::Lock
            });
        menu = menu
            .item("Yalnızca bunu göster", event(Event::Isolate(id.clone())))
            .icon(icon("layerIsolate"));
        menu = menu.separator();
        // Görünürlük ▸: the whole tree's visibility, the freeze and printing (docs/adr/0311 §1, 0260 §4).
        let mut visibility = Menu::new();
        visibility = visibility
            .item("Tüm katmanları göster", Message::Run("layer.showAll"))
            .icon(icon("layersShowAll"))
            .separator();
        visibility = visibility
            .item(
                if node.frozen == Some(true) {
                    "Çöz"
                } else {
                    "Dondur"
                },
                // The active layer is never frozen.
                (node.frozen == Some(true) || !self.holds_active(node))
                    .then(|| Message::LayerFrozen(id.clone())),
            )
            .icon(icon(if node.frozen == Some(true) {
                "sun"
            } else {
                "freeze"
            }))
            .check(
                "Yeni görünüm pencerelerinde dondur",
                node.viewport_frozen == Some(true),
                {
                    let mut input =
                        LayersSet::new(LayerSetOperation::ViewportFrozen, Some(id.clone()));
                    input.value = Some(node.viewport_frozen != Some(true));
                    event(Event::Set(input))
                },
            )
            .item("Bütün katmanları çöz", Message::Run("layer.thawAll"))
            .icon(icon("layersThawAll"))
            .item("Önceki katman durumu", Message::Run("layer.previous"))
            .icon(icon("layerPrevious"))
            .separator();
        visibility = visibility
            .item(
                if node.plot == Some(false) {
                    "Yazdır"
                } else {
                    "Yazdırma"
                },
                Message::LayerPlot(id.clone()),
            )
            .icon(Icon::Print);
        // Sıra ▸ (layer_order.rs): the node among its siblings, or out of its group.
        let in_group = self
            .document
            .as_ref()
            .and_then(|d| d.model.layers().place_of(&id))
            .is_some_and(|(parent, _)| parent.is_some());
        let order = |step| event(Event::Order(id.clone(), step));
        use crate::layer_order::Step;
        let order_menu = Menu::new()
            .item("Yukarı taşı", order(Step::Up))
            .icon(icon("moveUp"))
            .item("Aşağı taşı", order(Step::Down))
            .icon(icon("moveDown"))
            .item("En üste taşı", order(Step::Top))
            .icon(icon("bringToFront"))
            .item("En alta taşı", order(Step::Bottom))
            .icon(icon("sendToBack"))
            .separator()
            .item("Gruptan çıkar", in_group.then(|| order(Step::Out)))
            .icon(icon("layerOut"));
        menu = menu
            .item("Nesnelerini seç", event(Event::SelectObjects(id.clone())))
            .icon(icon("select"));
        menu = menu
            .item(
                if is_layer {
                    "Katmana yakınlaştır"
                } else {
                    "Gruba yakınlaştır"
                },
                (self.objects_below(node) > 0).then(|| event(Event::ZoomTo(id.clone()))),
            )
            .icon(icon("zoomSelection"));
        menu = menu.separator();
        menu = menu.submenu("Görünürlük", visibility).icon(Icon::Eye);
        if is_layer {
            menu = menu
                .submenu("Görünüş", self.layer_look_menu(node))
                .icon(icon("layerStyle"));
        }
        // Kenet ▸ (layer_snap.rs, docs/adr/0163 §4).
        if let Some(doc) = &self.document {
            menu = menu
                .submenu("Kenet", self.layer_snap_menu(doc.model.layers(), node))
                .icon(icon("magnet"));
        }
        menu = menu.submenu("Sıra", order_menu).icon(icon("layerOrder"));
        // Tümünü seç…, and the group of the chosen layers (layer_table.rs).
        menu = self.layer_choice_menu(node, menu);
        menu = menu.separator();
        menu = menu
            .item("Yeniden adlandır", event(Event::Rename(id.clone())))
            .icon(icon("edit"))
            .shortcut("F2");
        menu = menu
            .item(
                if is_layer {
                    "Yanına yeni katman"
                } else {
                    "İçine yeni katman"
                },
                event(Event::AddBeside(id.clone())),
            )
            .icon(icon("layerAdd"));
        // Kopyasını oluştur and Başka katmanlarla birleştir… (docs/adr/0177 §3).
        if is_layer {
            menu = menu
                .item("Kopyasını oluştur", event(Event::Duplicate(id.clone())))
                .icon(icon("layerDuplicate"));
        }
        if is_layer {
            menu = menu
                .item(
                    "Başka katmanlarla birleştir…",
                    event(Event::MergeInto(id.clone())),
                )
                .icon(icon("layerMerge"));
        }
        // What the extensions add to a layer's menu (extensions/ribbon.rs, docs/adr/8057 §3): their manifests place
        // them. A group's menu gives its commands no layer.
        let mut menu = self.extension_menu(
            kentos_extensions::manifest::MenuTarget::Layer,
            is_layer.then_some(node.id.as_str()),
            menu,
        );
        menu = menu
            .separator()
            // Always offered: what cannot go says why.
            .item("Sil", event(Event::Remove(id)))
            .icon(icon("trash"))
            // The web's `formatChord`: Delete is “Del”, Space “Boşluk”.
            .shortcut("Del");
        menu
    }
}
