//! A layer's right-click menu (docs/adr/0213), each entry placed by module and by layer kind (layer_entries.rs,
//! docs/adr/9195 §5); its Görünüş ▸ and Veri ▸ are submenus.rs's.

use super::*;

impl App {
    /// A row's context menu: what is done most at its top (make active, hide, lock, isolate, select, zoom), the rest
    /// in submenus by what it is about (Görünürlük, Görünüş, Veri, Kenet, Senaryo, Sıra), then the node itself
    /// (rename, add, copy, merge) and Sil. Each entry shows where the active module has it and the layer's kind is one
    /// it is about (layer_entries.rs, docs/adr/9195 §5): a data layer has no freeze, a service its own items, a raster's
    /// and a cloud's look is their tab's. A data layer's edit session is Düzenle's Düzenleme panel's (docs/adr/9301).
    pub fn layer_menu(&self, node: &LayerNode, active: bool) -> Menu<Message> {
        let id = node.id.clone();
        let event = |e: Event| Message::Cad(crate::cad::Event::Layer(e));
        let is_layer = node.kind == LayerNodeType::Layer;
        let icon = |name: &str| crate::icons::from_web(Some(name));
        let kind = self.layer_kind(node);
        let has = |entry| self.layer_entry_on(entry, kind);
        let mut menu = Menu::new();
        if has(LayerEntry::Activate) {
            menu = menu
                .item(
                    "Etkin katman yap",
                    (!active).then(|| event(Event::Activate(id.clone()))),
                )
                .icon(Icon::Check);
        }
        if has(LayerEntry::Visibility) {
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
        }
        if has(LayerEntry::Lock) {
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
        }
        if has(LayerEntry::Visibility) {
            menu = menu
                .item("Yalnızca bunu göster", event(Event::Isolate(id.clone())))
                .icon(icon("layerIsolate"));
        }
        menu = menu.separator();
        // Görünürlük ▸: the whole tree's visibility, the freeze and printing (docs/adr/0311 §1, 0260 §4).
        let mut visibility = Menu::new();
        if has(LayerEntry::Visibility) {
            visibility = visibility
                .item("Tüm katmanları göster", Message::Run("layer.showAll"))
                .icon(icon("layersShowAll"))
                .separator();
        }
        if has(LayerEntry::Freeze) {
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
                .item("Bütün katmanları çöz", Message::Run("layer.thawAll"))
                .icon(icon("layersThawAll"))
                .separator();
        }
        if has(LayerEntry::Plot) {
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
        }
        // Mobilde ▸ (docs/adr/9198): shown read only, edited by the mobile app (a CBS data layer's alone) or left out.
        if has(LayerEntry::Mobile) {
            let current = node.mobile.unwrap_or(kentos_commands::LayerMobile::Show);
            let mobile = self
                .mobile_choices(node)
                .iter()
                .fold(Menu::new(), |menu, m| {
                    let choice = match m {
                        kentos_launch::Mobile::Show => kentos_commands::LayerMobile::Show,
                        kentos_launch::Mobile::Edit => kentos_commands::LayerMobile::Edit,
                        kentos_launch::Mobile::Hide => kentos_commands::LayerMobile::Hide,
                    };
                    menu.radio(
                        m.title(),
                        choice == current,
                        event(Event::Mobile(id.clone(), choice)),
                    )
                });
            visibility = visibility.submenu("Mobilde", mobile);
        }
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
        if has(LayerEntry::SelectObjects) {
            menu = menu
                .item("Nesnelerini seç", event(Event::SelectObjects(id.clone())))
                .icon(icon("select"));
        }
        if has(LayerEntry::ZoomTo) {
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
        }
        menu = menu.separator();
        if !visibility.is_empty() {
            menu = menu.submenu("Görünürlük", visibility).icon(Icon::Eye);
        }
        let look = self.layer_look_menu(node, kind);
        if !look.is_empty() {
            menu = menu.submenu("Görünüş", look).icon(icon("layerStyle"));
        }
        // Kenet ▸ (layer_snap.rs, docs/adr/0163 §4).
        if has(LayerEntry::Snap)
            && let Some(doc) = &self.document
        {
            menu = menu
                .submenu("Kenet", self.layer_snap_menu(doc.model.layers(), node))
                .icon(icon("magnet"));
        }
        if has(LayerEntry::Order) {
            menu = menu.submenu("Sıra", order_menu).icon(icon("layerOrder"));
        }
        menu = menu.separator();
        if has(LayerEntry::Rename) {
            menu = menu
                .item("Yeniden adlandır", event(Event::Rename(id.clone())))
                .icon(icon("edit"))
                .shortcut("F2");
        }
        if has(LayerEntry::Add) {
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
        }
        // Kopyasını oluştur and Başka katmanlarla birleştir… (docs/adr/0177 §3).
        if has(LayerEntry::Duplicate) {
            menu = menu
                .item("Kopyasını oluştur", event(Event::Duplicate(id.clone())))
                .icon(icon("layerDuplicate"));
        }
        if has(LayerEntry::Merge) {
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
        if has(LayerEntry::Remove) {
            menu = menu
                .separator()
                // Always offered: what cannot go says why.
                .item("Sil", event(Event::Remove(id)))
                .icon(icon("trash"))
                // The web's `formatChord`: Delete is “Del”, Space “Boşluk”.
                .shortcut("Del");
        }
        menu
    }
}
