//! The layer tree: groups and
//! layers, their visibility, lock and fold, and the active layer.
//!
//! Visibility and lock are inherited: a layer is shown only when it and every
//! group above it are shown, and locked when it or a group above it is. The
//! tree is kept exactly as the file has it (`LayerNode`), so a drawing writes
//! back what it read.

use std::collections::{HashMap, HashSet};

use kentos_contracts::{
    LayerField, LayerNode, LayerNodeType, LayerSnap, LayerStyle, LineType, layer_name,
};

#[derive(Clone, Debug)]
pub struct LayerTree {
    roots: Vec<LayerNode>,
    active: String,
    /// Where each node is: child indices from the roots. An id a file repeats
    /// resolves to its last node in tree order.
    paths: HashMap<String, Vec<usize>>,
    /// The number in the last `layer-N` id given or read: new layers count on
    /// from it, so an id is never given twice.
    counter: u64,
    /// The nodes the last Katmanı yalıt hid (docs/adr/0311 §2): the
    /// session's, never the file's; Yalıtımı kaldır shows them again.
    isolated: Vec<String>,
}

/// A layer or group to add.
#[derive(Clone, Debug, PartialEq)]
pub struct NewLayer {
    /// The node's id (an import's `import-parsel`); the document refuses one
    /// the tree already has. None gives the next `layer-N`.
    pub id: Option<String>,
    pub name: String,
    pub kind: LayerNodeType,
    pub visible: bool,
    pub locked: bool,
    pub style: LayerStyle,
    /// A layer's own snapping (docs/adr/0163 §4), kept by the node it makes
    /// (Başka çizimden al's layers, docs/adr/0193 §2); a group keeps none.
    pub snap: Option<LayerSnap>,
    /// A layer's fields: an import's file gives them
    /// (§6), Başka çizimden al keeps them; a group keeps none.
    pub fields: Vec<LayerField>,
    /// Yazdır (docs/adr/0260 §4): `Some(false)` not printed.
    pub plot: Option<bool>,
    /// Dondur (docs/adr/0311 §1): `Some(true)` frozen (a DXF's frozen layer).
    pub frozen: Option<bool>,
    /// Frozen in new viewports, and what is written about it (docs/adr/9507 §7).
    pub viewport_frozen: Option<bool>,
    pub description: Option<String>,
    /// What a layer holds (docs/adr/0622 §5); a group keeps none.
    pub geometry: Option<kentos_contracts::LayerGeometry>,
}

impl NewLayer {
    /// A shown, unlocked layer in the default style.
    pub fn layer(name: impl Into<String>) -> Self {
        Self {
            viewport_frozen: None,
            description: None,
            plot: None,
            frozen: None,
            id: None,
            name: name.into(),
            kind: LayerNodeType::Layer,
            visible: true,
            locked: false,
            style: default_style(),
            snap: None,
            fields: Vec::new(),
            geometry: None,
        }
    }

    /// An empty, shown group.
    pub fn group(name: impl Into<String>) -> Self {
        Self {
            kind: LayerNodeType::Group,
            ..Self::layer(name)
        }
    }
}

/// A new node's style when none is given.
pub fn default_style() -> LayerStyle {
    LayerStyle {
        line_pattern: None,
        color: "fg".into(),
        line_type: LineType::Continuous,
        line_weight: 0.18,
        line_weight_default: false,
        transparency: None,
        fill: None,
        point: None,
        pick_interior: None,
    }
}

/// `N` of a `layer-N` id.
fn counted(id: &str) -> Option<u64> {
    id.strip_prefix("layer-")
        .filter(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|n| n.parse().ok())
}

impl LayerTree {
    /// A tree read from a file. The active layer is kept when it is a layer,
    /// else the first layer is active.
    pub(crate) fn new(roots: Vec<LayerNode>, active: &str) -> Self {
        let mut paths = HashMap::new();
        index(&roots, &mut Vec::new(), &mut paths);
        // Ids read from a file (`layer-12`) keep the counter ahead of them (web `build`).
        let counter = paths.keys().filter_map(|id| counted(id)).max().unwrap_or(0);
        let mut tree = Self {
            roots,
            active: String::new(),
            paths,
            counter,
            isolated: Vec::new(),
        };
        tree.active = match tree.get(active) {
            Some(node) if node.kind == LayerNodeType::Layer => active.to_owned(),
            _ => tree
                .leaves()
                .first()
                .map_or_else(|| active.to_owned(), |node| node.id.clone()),
        };
        tree
    }

    /// The top of the tree, as a file writes it.
    pub fn nodes(&self) -> &[LayerNode] {
        &self.roots
    }

    /// The layer new objects go to.
    pub fn active(&self) -> &str {
        &self.active
    }

    pub fn get(&self, id: &str) -> Option<&LayerNode> {
        self.paths.get(id).and_then(|path| node(&self.roots, path))
    }

    /// The group a node is in; `None` at the top of the tree or for an unknown id.
    pub fn parent(&self, id: &str) -> Option<&LayerNode> {
        let path = self.paths.get(id)?;
        node(&self.roots, path.get(..path.len().checked_sub(1)?)?)
    }

    /// A node's names from the top of the tree down:
    /// “Mimari / Duvar”; empty for an unknown id.
    pub fn path(&self, id: &str) -> String {
        let Some(path) = self.paths.get(id) else {
            return String::new();
        };
        (1..=path.len())
            .filter_map(|n| node(&self.roots, &path[..n]))
            .map(|n| n.name.as_str())
            .collect::<Vec<_>>()
            .join(" / ")
    }

    /// Layers (not groups) in tree order.
    pub fn leaves(&self) -> Vec<&LayerNode> {
        let mut out = Vec::new();
        leaves(&self.roots, &mut out);
        out
    }

    /// The layers under a node, in tree order: the node itself when it is a
    /// layer; none for an unknown id.
    pub fn leaves_of(&self, id: &str) -> Vec<&LayerNode> {
        let mut out = Vec::new();
        if let Some(node) = self.get(id) {
            leaves(std::slice::from_ref(node), &mut out);
        }
        out
    }

    /// Where a node sits: its group (none at the top of the tree) and its
    /// place among the group's nodes.
    pub fn place_of(&self, id: &str) -> Option<(Option<String>, usize)> {
        let (&index, above) = self.paths.get(id)?.split_last()?;
        Some((
            node(&self.roots, above).map(|group| group.id.clone()),
            index,
        ))
    }

    /// Whether the node and every group above it are shown and none of them
    /// frozen (docs/adr/0311 §1): what is drawn, picked and snapped to. An
    /// unknown id is shown (web).
    pub fn is_visible(&self, id: &str) -> bool {
        self.along(id)
            .all(|node| node.visible && node.frozen != Some(true))
    }

    /// Whether the node and every group above it have their eyes open,
    /// frozen or not (the Katmanlar panel's eye, `cad.layers.find`'s `on`).
    pub fn is_on(&self, id: &str) -> bool {
        self.along(id).all(|node| node.visible)
    }

    /// Whether the node or a group above it is frozen (docs/adr/0311 §1).
    /// An unknown id is not.
    pub fn is_frozen(&self, id: &str) -> bool {
        self.along(id).any(|node| node.frozen == Some(true))
    }

    /// The nodes the last Katmanı yalıt hid, for Yalıtımı kaldır.
    pub fn isolated(&self) -> &[String] {
        &self.isolated
    }

    /// Whether the node or a group above it is locked. An unknown id is not (web).
    pub fn is_locked(&self, id: &str) -> bool {
        self.along(id).any(|node| node.locked)
    }

    /// The node and the groups above it.
    fn along(&self, id: &str) -> impl Iterator<Item = &LayerNode> {
        let path = self.paths.get(id).map_or(&[][..], Vec::as_slice);
        (1..=path.len()).filter_map(|n| node(&self.roots, path.get(..n)?))
    }

    fn node_mut(&mut self, id: &str) -> Option<&mut LayerNode> {
        let path = self.paths.get(id)?;
        node_mut(&mut self.roots, path)
    }

    // ── Changes; whether anything happened (the document decides what is an edit) ──

    pub(crate) fn set_visible(&mut self, id: &str, visible: bool) -> bool {
        match self.node_mut(id) {
            Some(node) if node.visible != visible => {
                node.visible = visible;
                true
            }
            _ => false,
        }
    }

    /// A node's freeze set (docs/adr/0311 §1): only `true` is kept; whether it changed.
    pub(crate) fn set_frozen(&mut self, id: &str, frozen: bool) -> bool {
        let want = frozen.then_some(true);
        match self.node_mut(id) {
            Some(node) if node.frozen != want => {
                node.frozen = want;
                true
            }
            _ => false,
        }
    }

    /// Thaws every node; whether one was frozen.
    pub(crate) fn thaw_all(&mut self) -> bool {
        let mut changed = false;
        visit_mut(&mut self.roots, &mut Vec::new(), &mut |_, node| {
            changed |= node.frozen.is_some();
            node.frozen = None;
        });
        changed
    }

    /// Yalıtımı kaldır: the nodes the last isolation hid that are still
    /// hidden shown again, the memory forgotten; whether one was.
    pub(crate) fn unisolate(&mut self) -> bool {
        let remembered = std::mem::take(&mut self.isolated);
        let mut changed = false;
        for id in remembered {
            changed |= self.set_visible(&id, true);
        }
        changed
    }

    pub(crate) fn set_plot(&mut self, id: &str, plot: bool) -> bool {
        let want = (!plot).then_some(false);
        match self.node_mut(id) {
            Some(node) if node.plot != want => {
                node.plot = want;
                true
            }
            _ => false,
        }
    }

    /// Whether a viewport added later starts with the node frozen; whether it changed.
    pub(crate) fn set_viewport_frozen(&mut self, id: &str, frozen: bool) -> bool {
        let want = frozen.then_some(true);
        match self.node_mut(id) {
            Some(node) if node.viewport_frozen != want => {
                node.viewport_frozen = want;
                true
            }
            _ => false,
        }
    }

    /// What is written about the node; whether it changed.
    pub(crate) fn describe(&mut self, id: &str, text: Option<&str>) -> bool {
        match self.node_mut(id) {
            Some(node) if node.description.as_deref() != text => {
                node.description = text.map(str::to_owned);
                true
            }
            _ => false,
        }
    }

    /// Whether a node and every group above it are printed; the defining points' layer never is (docs/adr/9507 §14).
    pub fn printed(&self, id: &str) -> bool {
        fn walk(nodes: &[kentos_contracts::LayerNode], id: &str) -> Option<bool> {
            for n in nodes {
                if n.id == id {
                    let never = n.kind == LayerNodeType::Layer && layer_name::is_defpoints(&n.name);
                    return Some(n.plot != Some(false) && !never);
                }
                if let Some(below) = walk(&n.children, id) {
                    return Some(below && n.plot != Some(false));
                }
            }
            None
        }
        walk(self.nodes(), id).unwrap_or(true)
    }

    /// A node's own lock set; whether it changed (`cad.layers.set`, docs/adr/0248 §2).
    pub(crate) fn set_locked(&mut self, id: &str, locked: bool) -> bool {
        match self.node_mut(id) {
            Some(node) if node.locked != locked => {
                node.locked = locked;
                true
            }
            _ => false,
        }
    }

    /// Where [`LayerTree::move_node`] would put a node: its group (none: the
    /// top) and its place there once it left its own (past the end: last);
    /// none when it cannot go there: an unknown node, a `parent` that is not
    /// one of the tree's groups, or is the node or under it.
    pub fn move_place(
        &self,
        id: &str,
        parent: Option<&str>,
        index: Option<usize>,
    ) -> Option<(Option<String>, usize)> {
        let from = self.paths.get(id)?;
        let len = match parent {
            Some(group) => {
                let path = self.paths.get(group)?;
                let node = self.get(group)?;
                if node.kind != LayerNodeType::Group || path.starts_with(from) {
                    return None;
                }
                node.children.len()
            }
            None => self.roots.len(),
        };
        let (now, _) = self.place_of(id)?;
        // Leaving its own group makes that one a node shorter.
        let len = if now.as_deref() == parent {
            len - 1
        } else {
            len
        };
        Some((parent.map(str::to_owned), index.map_or(len, |i| i.min(len))))
    }

    /// Moves a node with everything under it to `index` among the nodes of
    /// `parent` (none: the top) as [`LayerTree::move_place`] gives it; the
    /// active layer stays (docs/adr/0248 §1). Whether it moved.
    pub(crate) fn move_node(&mut self, id: &str, parent: Option<&str>, index: usize) -> bool {
        let Some((to_parent, to_index)) = self.move_place(id, parent, Some(index)) else {
            return false;
        };
        if self.place_of(id) == Some((to_parent.clone(), to_index)) {
            return false;
        }
        let Some(from) = self.paths.get(id).cloned() else {
            return false;
        };
        let Some((&at, above)) = from.split_last() else {
            return false;
        };
        let Some(node) = list_mut(&mut self.roots, above)
            .filter(|list| at < list.len())
            .map(|list| list.remove(at))
        else {
            return false;
        };
        self.reindex();
        let group = to_parent
            .as_deref()
            .and_then(|g| self.paths.get(g).cloned())
            .unwrap_or_default();
        if let Some(list) = list_mut(&mut self.roots, &group) {
            let at = to_index.min(list.len());
            list.insert(at, node);
        }
        self.reindex();
        true
    }

    /// A layer's own snapping on the layer, or on every layer of the group (a
    /// group keeps none); `None` takes it off (docs/adr/0163 §4). Whether any changed.
    pub(crate) fn set_snap(&mut self, id: &str, snap: Option<LayerSnap>) -> bool {
        let ids: Vec<String> = self.leaves_of(id).iter().map(|n| n.id.clone()).collect();
        let mut changed = false;
        for leaf in ids {
            if let Some(node) = self.node_mut(&leaf)
                && node.snap != snap
            {
                node.snap = snap.clone();
                changed = true;
            }
        }
        changed
    }

    /// Shows the node, the groups above it and everything below it; hides the
    /// rest. An unknown id changes nothing.
    pub(crate) fn isolate(&mut self, id: &str) -> bool {
        let Some(target) = self.paths.get(id).cloned() else {
            return false;
        };
        visit_mut(&mut self.roots, &mut Vec::new(), &mut |path, node| {
            // The node's own path and its groups' are prefixes of the target's; the nodes below it extend it.
            node.visible = target.starts_with(path) || path.starts_with(&target);
        });
        true
    }

    /// Shows these nodes, the groups above them and everything below them;
    /// hides the rest (Katmanı yalıt, docs/adr/0177 §1). Unknown ids are left
    /// out; whether a node's visibility changed (none known, nothing did).
    pub(crate) fn isolate_many(&mut self, ids: &[String]) -> bool {
        let targets: Vec<Vec<usize>> = ids
            .iter()
            .filter_map(|id| self.paths.get(id).cloned())
            .collect();
        if targets.is_empty() {
            return false;
        }
        let mut changed = false;
        let mut hid = Vec::new();
        visit_mut(&mut self.roots, &mut Vec::new(), &mut |path, node| {
            let shown = targets
                .iter()
                .any(|target| target.starts_with(path) || path.starts_with(target));
            changed |= node.visible != shown;
            if node.visible && !shown {
                hid.push(node.id.clone());
            }
            node.visible = shown;
        });
        // A second isolation adds to what the first hid (docs/adr/0311 §2).
        for id in hid {
            if !self.isolated.contains(&id) {
                self.isolated.push(id);
            }
        }
        changed
    }

    /// Shows every node; false when all were shown already (nothing changed, docs/adr/0020).
    pub(crate) fn show_all(&mut self) -> bool {
        let mut changed = false;
        visit_mut(&mut self.roots, &mut Vec::new(), &mut |_, node| {
            changed |= !node.visible;
            node.visible = true;
        });
        changed
    }

    pub(crate) fn set_expanded(&mut self, id: &str, expanded: bool) -> bool {
        match self.node_mut(id) {
            Some(node) if node.expanded != expanded => {
                node.expanded = expanded;
                true
            }
            _ => false,
        }
    }

    /// Renames a node; the name is trimmed and an empty one refused. Giving
    /// the same name again still counts (web).
    pub(crate) fn rename(&mut self, id: &str, name: &str) -> bool {
        let name = name.trim();
        match self.node_mut(id) {
            // The same name again changes nothing (docs/adr/0020).
            Some(node) if !name.is_empty() && node.name != name => {
                name.clone_into(&mut node.name);
                true
            }
            _ => false,
        }
    }

    /// Makes a layer the active one; groups and unknown ids are refused.
    pub(crate) fn set_active(&mut self, id: &str) -> bool {
        if self
            .get(id)
            .is_some_and(|node| node.kind == LayerNodeType::Layer)
        {
            id.clone_into(&mut self.active);
            return true;
        }
        false
    }

    /// Takes a node out of the tree with everything under it (the document's
    /// undoable layer ops: a removal, and the undo of an addition; nothing
    /// else calls it). When the active layer goes with it, the first layer
    /// of the tree becomes active, as a new tree's does.
    /// An unknown id changes nothing.
    pub(crate) fn detach(&mut self, id: &str) {
        let Some(path) = self.paths.get(id).cloned() else {
            return;
        };
        let Some((&index, above)) = path.split_last() else {
            return;
        };
        if let Some(list) = list_mut(&mut self.roots, above)
            && index < list.len()
        {
            list.remove(index);
        }
        self.reindex();
        if self
            .get(&self.active)
            .is_none_or(|node| node.kind != LayerNodeType::Layer)
            && let Some(first) = self.leaves().first().map(|node| node.id.clone())
        {
            self.active = first;
        }
    }

    /// Puts a node where `detach` took it from (undo), or where the
    /// document's `add_layer` puts a new one: a copy of it with its
    /// children, flags and style, at `index` in `parent` (or last there); a
    /// group that is gone puts it at the top. A node
    /// whose id the tree already has is not put in twice.
    pub(crate) fn attach(&mut self, node: &LayerNode, parent: Option<&str>, index: usize) {
        if self.paths.contains_key(&node.id) {
            return;
        }
        let group = parent
            .and_then(|id| self.paths.get(id).cloned())
            .unwrap_or_default();
        if let Some(list) = list_mut(&mut self.roots, &group) {
            let at = index.min(list.len());
            list.insert(at, node.clone());
        }
        self.reindex();
    }

    fn reindex(&mut self) {
        self.paths.clear();
        index(&self.roots, &mut Vec::new(), &mut self.paths);
    }

    pub(crate) fn replace_style(&mut self, id: &str, style: &LayerStyle) {
        if let Some(node) = self.node_mut(id) {
            node.style.clone_from(style);
        }
    }

    /// A layer's fields, as an undo or a redo puts them.
    pub(crate) fn replace_fields(&mut self, id: &str, fields: &[LayerField]) {
        if let Some(node) = self.node_mut(id) {
            node.fields = fields.to_vec();
        }
    }

    /// A layer's derivation record, as an undo or a redo puts it.
    pub(crate) fn replace_derivation(
        &mut self,
        id: &str,
        derivation: Option<&kentos_contracts::LayerDerivation>,
    ) {
        if let Some(node) = self.node_mut(id) {
            node.derivation = derivation.cloned();
        }
    }

    /// A layer's type, as an undo or a redo puts it (docs/adr/0622 §5).
    pub(crate) fn replace_geometry(
        &mut self,
        id: &str,
        geometry: Option<kentos_contracts::LayerGeometry>,
    ) {
        if let Some(node) = self.node_mut(id) {
            node.geometry = geometry;
        }
    }

    /// A node as the document's `add_layer` makes it, not yet in the tree:
    /// open, with no children, its id the given one (the counter kept ahead
    /// of a `layer-N`) or the next `layer-N`.
    pub(crate) fn make(&mut self, new: NewLayer) -> LayerNode {
        let id = match new.id {
            Some(id) => {
                self.counter = self.counter.max(counted(&id).unwrap_or(0));
                id
            }
            None => self.next_id(),
        };
        LayerNode {
            viewport_frozen: new.viewport_frozen.filter(|v| *v),
            description: new.description,
            geometry: new.geometry.filter(|_| new.kind == LayerNodeType::Layer),
            plot: new.plot.filter(|p| !p),
            frozen: new.frozen.filter(|f| *f),
            id,
            name: new.name,
            kind: new.kind,
            visible: new.visible,
            locked: new.locked,
            expanded: true,
            snap: new.snap.filter(|_| new.kind == LayerNodeType::Layer),
            fields: if new.kind == LayerNodeType::Layer {
                new.fields
            } else {
                Vec::new()
            },
            style: new.style,
            children: Vec::new(),
            derivation: None,
        }
    }

    /// What [`LayerTree::make`] would give, the counter left as it is: a
    /// node without an id gets the next `layer-N`
    /// (a command's plan).
    pub fn preview(&self, new: NewLayer) -> LayerNode {
        let mut copy = Self {
            roots: Vec::new(),
            active: String::new(),
            paths: self.paths.clone(),
            counter: self.counter,
            isolated: Vec::new(),
        };
        copy.make(new)
    }

    /// The group a node added beside or into `parent` goes into: `parent`
    /// when it is a group, the group of `parent` when it is a layer, none
    /// (the top of the tree) for a top layer or an unknown id.
    pub(crate) fn container_for(&self, parent: Option<&str>) -> Option<String> {
        let node = self.get(parent?)?;
        match node.kind {
            LayerNodeType::Group => Some(node.id.clone()),
            LayerNodeType::Layer => self.parent(&node.id).map(|group| group.id.clone()),
        }
    }

    /// How many nodes a group has (the top of the tree for none): where a
    /// node added last goes.
    pub(crate) fn len_of(&self, container: Option<&str>) -> usize {
        match container.and_then(|id| self.get(id)) {
            Some(group) => group.children.len(),
            None => self.roots.len(),
        }
    }

    /// The next `layer-N` no node has.
    fn next_id(&mut self) -> String {
        loop {
            self.counter += 1;
            let id = format!("layer-{}", self.counter);
            if !self.paths.contains_key(&id) {
                return id;
            }
        }
    }

    /// `base` when no node (layer or group) has that name, else `base 2`,
    /// `base 3`… (web `LayerStore.uniqueName`).
    pub fn unique_name(&self, base: &str) -> String {
        let mut names = HashSet::new();
        names_of(&self.roots, &mut names);
        if !names.contains(&layer_name::key(base)) {
            return base.to_owned();
        }
        (2u64..)
            .map(|i| format!("{base} {i}"))
            .find(|name| !names.contains(&layer_name::key(name)))
            .unwrap_or_else(|| base.to_owned())
    }

    /// Whether it is one of the two layers a drawing keeps as they are, `0` and Defpoints: the outermost of its name, for
    /// an external reference brings its own `0` in its group and takes it back (docs/adr/9507 §14).
    pub(crate) fn is_fixed(&self, layer: &LayerNode) -> bool {
        if layer.kind != LayerNodeType::Layer
            || !(layer_name::is_zero(&layer.name) || layer_name::is_defpoints(&layer.name))
        {
            return false;
        }
        let key = layer_name::key(&layer.name);
        self.leaves()
            .into_iter()
            .filter(|l| layer_name::key(&l.name) == key)
            // The first of the least depth (`min_by_key` keeps the first of equals).
            .min_by_key(|l| self.paths.get(&l.id).map_or(usize::MAX, Vec::len))
            .is_some_and(|l| l.id == layer.id)
    }

    /// Why the layer `id` (none: a new one) cannot have this name, in its words (docs/adr/9507 §14): the files refuse
    /// it, another layer has it, or the layer's own name stays.
    pub fn name_refused(&self, id: Option<&str>, name: &str) -> Option<String> {
        let own = id.and_then(|id| self.get(id));
        if own.is_some_and(|n| n.name == name.trim()) {
            return None;
        }
        if let Some(n) = own
            && self.is_fixed(n)
        {
            return Some(format!(
                "“{}” katmanının adı değişmez: DWG ve DXF onu bu adla tanır.",
                n.name
            ));
        }
        if let Some(problem) = layer_name::problem(name) {
            return Some(problem);
        }
        let key = layer_name::key(name);
        self.leaves()
            .into_iter()
            .find(|l| Some(l.id.as_str()) != id && layer_name::key(&l.name) == key)
            .map(|taken| {
                format!(
                    "“{}” adlı bir katman zaten var; büyük ve küçük harf ayrı ad yapmaz. Başka bir ad yazın.",
                    taken.name
                )
            })
    }
}

fn names_of(nodes: &[LayerNode], out: &mut HashSet<String>) {
    for node in nodes {
        out.insert(layer_name::key(&node.name));
        names_of(&node.children, out);
    }
}

fn index(nodes: &[LayerNode], prefix: &mut Vec<usize>, paths: &mut HashMap<String, Vec<usize>>) {
    for (i, node) in nodes.iter().enumerate() {
        prefix.push(i);
        paths.insert(node.id.clone(), prefix.clone());
        index(&node.children, prefix, paths);
        prefix.pop();
    }
}

fn node<'a>(roots: &'a [LayerNode], path: &[usize]) -> Option<&'a LayerNode> {
    let (first, rest) = path.split_first()?;
    rest.iter()
        .try_fold(roots.get(*first)?, |node, i| node.children.get(*i))
}

fn node_mut<'a>(roots: &'a mut [LayerNode], path: &[usize]) -> Option<&'a mut LayerNode> {
    let (first, rest) = path.split_first()?;
    rest.iter()
        .try_fold(roots.get_mut(*first)?, |node, i| node.children.get_mut(*i))
}

/// The nodes of the group at `path`, or the top of the tree for an empty path.
fn list_mut<'a>(roots: &'a mut Vec<LayerNode>, path: &[usize]) -> Option<&'a mut Vec<LayerNode>> {
    if path.is_empty() {
        return Some(roots);
    }
    node_mut(roots, path).map(|group| &mut group.children)
}

fn leaves<'a>(nodes: &'a [LayerNode], out: &mut Vec<&'a LayerNode>) {
    for node in nodes {
        match node.kind {
            LayerNodeType::Layer => out.push(node),
            LayerNodeType::Group => leaves(&node.children, out),
        }
    }
}

/// Calls `f` with every node and its path, in tree order.
fn visit_mut(
    nodes: &mut [LayerNode],
    prefix: &mut Vec<usize>,
    f: &mut impl FnMut(&[usize], &mut LayerNode),
) {
    for (i, node) in nodes.iter_mut().enumerate() {
        prefix.push(i);
        f(prefix, node);
        visit_mut(&mut node.children, prefix, f);
        prefix.pop();
    }
}

/// A node's own flags (docs/adr/9507 §11): its visibility, lock, freeze,
/// printing, name and snapping, and its fold, which is a view state.
#[derive(Clone, Debug, PartialEq)]
struct NodeFlags {
    visible: bool,
    locked: bool,
    expanded: bool,
    name: String,
    snap: Option<LayerSnap>,
    frozen: Option<bool>,
    plot: Option<bool>,
    viewport_frozen: Option<bool>,
    description: Option<String>,
}

/// Every node's flags, by id: what a failed command's step puts back, and,
/// of the nodes a change touched, the two sides of an undo step.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LayerFlags(HashMap<String, NodeFlags>);

impl LayerFlags {
    /// The nodes whose flags `now` has otherwise, before and after; none
    /// when nothing but a fold differs.
    pub(crate) fn changed_to(&self, now: &LayerFlags) -> Option<(LayerFlags, LayerFlags)> {
        let mut before = HashMap::new();
        let mut after = HashMap::new();
        for (id, a) in &now.0 {
            let Some(b) = self.0.get(id) else { continue };
            let same = NodeFlags {
                expanded: a.expanded,
                ..b.clone()
            };
            if same != *a {
                before.insert(id.clone(), b.clone());
                after.insert(id.clone(), a.clone());
            }
        }
        (!after.is_empty()).then_some((LayerFlags(before), LayerFlags(after)))
    }

    /// The same with every node's name as `names` has it: what puts a look
    /// and the flags back but leaves a renamed layer its name.
    pub(crate) fn named_as(mut self, names: &LayerFlags) -> LayerFlags {
        for (id, f) in &mut self.0 {
            if let Some(n) = names.0.get(id) {
                n.name.clone_into(&mut f.name);
            }
        }
        self
    }
}

impl LayerTree {
    /// Every node's flags now.
    pub(crate) fn flags(&self) -> LayerFlags {
        fn walk(nodes: &[LayerNode], out: &mut HashMap<String, NodeFlags>) {
            for node in nodes {
                out.insert(
                    node.id.clone(),
                    NodeFlags {
                        visible: node.visible,
                        locked: node.locked,
                        expanded: node.expanded,
                        name: node.name.clone(),
                        snap: node.snap.clone(),
                        frozen: node.frozen,
                        plot: node.plot,
                        viewport_frozen: node.viewport_frozen,
                        description: node.description.clone(),
                    },
                );
                walk(&node.children, out);
            }
        }
        let mut out = HashMap::new();
        walk(&self.roots, &mut out);
        LayerFlags(out)
    }

    /// Gives the nodes the flags `flags` has for them; a node it does not
    /// know keeps its own.
    pub(crate) fn restore_flags(&mut self, flags: &LayerFlags) {
        visit_mut(&mut self.roots, &mut Vec::new(), &mut |_, node| {
            if let Some(f) = flags.0.get(&node.id) {
                node.visible = f.visible;
                node.locked = f.locked;
                node.expanded = f.expanded;
                f.name.clone_into(&mut node.name);
                node.snap = f.snap.clone();
                node.frozen = f.frozen;
                node.plot = f.plot;
                node.viewport_frozen = f.viewport_frozen;
                node.description.clone_from(&f.description);
            }
        });
    }

    /// Writes what `after` has other than `before`, flag by flag: what
    /// changed in between by other means stays (a fold, another flag).
    pub(crate) fn apply_flags(&mut self, before: &LayerFlags, after: &LayerFlags) {
        visit_mut(&mut self.roots, &mut Vec::new(), &mut |_, node| {
            let (Some(b), Some(a)) = (before.0.get(&node.id), after.0.get(&node.id)) else {
                return;
            };
            if b.visible != a.visible {
                node.visible = a.visible;
            }
            if b.locked != a.locked {
                node.locked = a.locked;
            }
            if b.name != a.name {
                a.name.clone_into(&mut node.name);
            }
            if b.snap != a.snap {
                node.snap = a.snap.clone();
            }
            if b.frozen != a.frozen {
                node.frozen = a.frozen;
            }
            if b.plot != a.plot {
                node.plot = a.plot;
            }
            if b.viewport_frozen != a.viewport_frozen {
                node.viewport_frozen = a.viewport_frozen;
            }
            if b.description != a.description {
                node.description.clone_from(&a.description);
            }
        });
    }

    /// Makes `id` the active layer again when it is still one of the tree's layers.
    pub(crate) fn restore_active(&mut self, id: &str) {
        let _ = self.set_active(id);
    }
}
