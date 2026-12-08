//! The Zs of an import's explicit move into the project's system (docs/adr/9407 decision 32): the rule
//! [`crate::crs_heights`] holds for every move of objects, under the import inputs' names (`fromHeights`, `z`). A Z
//! passes as it is where its vertical datum stays; otherwise the import stops with the question (`vertical_datum`)
//! unless it is answered: turned by the heights' way (`geoid`) or dropped (`drop`). The DXF, GIS and GeoPackage
//! imports and a host's move off its UI thread ask it alike.

use kentos_commands::{
    CommandWarning, Entity, HeightReference, ImportResult, ProjectSettings, ZMove, ZWay, ZsMoved,
};
use kentos_formats::reproject::{self, Moved};
use kentos_geometry_core::crs::{Choice, System, Unreached};
use kentos_geometry_core::vec2::Vec2;

use crate::checks::Stop;
use crate::crs_heights::{self, Asking, Grids, Heights, ObjectZs};

/// What an import's input calls the rule's inputs: the objects' heights and the answer.
const NAMES: Asking<'static> = Asking {
    heights: "fromHeights",
    answer: "z",
};

/// The way of a plane move, for a rule that leaves the Zs as they are or drops them.
static UNCHANGED: Heights = Heights::Unchanged;

/// The rule's answer for one move of an import's objects, and what moves a position and its Z with it.
pub(crate) struct ImportZs {
    zs: ObjectZs,
    grids: Grids,
    choices: Vec<Choice>,
}

/// How many of `objects` have a Z a move asks about.
pub(crate) fn with_z<'a>(objects: impl Iterator<Item = &'a Entity>) -> u32 {
    u32::try_from(objects.filter(|e| reproject::has_z(e)).count()).unwrap_or(u32::MAX)
}

impl ImportZs {
    /// The rule for `with` objects with Zs moved from `from` into the project's `to`: the objects' heights `objects`
    /// (the input's `fromHeights`), the answer `answer` (its `z`). The question or the refusal when it stops the move.
    pub(crate) fn of(
        from: &System,
        to: &System,
        settings: &ProjectSettings,
        objects: Option<&HeightReference>,
        with: u32,
        answer: Option<ZMove>,
    ) -> Result<ImportZs, Stop> {
        let zs = crs_heights::rule(from, to, settings, objects, with, answer, &NAMES)?;
        let grids = Grids::of(heights_of(&zs), None);
        Ok(ImportZs {
            zs,
            grids,
            choices: kentos_project::systems::choices(settings),
        })
    }

    /// Whether the Zs pass as they are: none has one, or their heights stay (docs/adr/9407 decision 32).
    pub(crate) fn keeps(&self) -> bool {
        match &self.zs {
            ObjectZs::None => true,
            ObjectZs::Moved(_, way) => *way == ZWay::Kept,
            ObjectZs::Dropped => false,
        }
    }

    /// Whether the Zs are dropped (`z: drop`).
    pub(crate) fn drops(&self) -> bool {
        matches!(self.zs, ObjectZs::Dropped)
    }

    /// `at` and its Z moved from `from` into `to` the rule's way.
    pub(crate) fn move_point(
        &self,
        from: &System,
        to: &System,
        at: Vec2,
        z: Option<f64>,
    ) -> Result<(Vec2, Option<f64>), Unreached> {
        crs_heights::move_point(
            from,
            to,
            at,
            z,
            heights_of(&self.zs),
            &self.grids,
            &self.choices,
        )
    }

    /// The import's objects moved from `from` into `to` the rule's way; those not moved left out and said.
    pub(crate) fn reproject(&self, result: &mut ImportResult, from: &System, to: &System) -> Moved {
        let mut one = |at, z| self.move_point(from, to, at, z);
        reproject::reproject_with(result, from, to, &self.choices, &mut one, self.drops())
    }

    /// What became of the Zs of `with_z` objects moved that had one; none when none had.
    pub(crate) fn said(&self, with_z: u32) -> Option<ZsMoved> {
        self.zs.said(with_z).filter(|s| s.objects > 0)
    }
}

/// The heights' way the rule's answer moves a Z: a plane move when it keeps or drops them.
fn heights_of(zs: &ObjectZs) -> &Heights {
    match zs {
        ObjectZs::Moved(h, _) => h,
        ObjectZs::None | ObjectZs::Dropped => &UNCHANGED,
    }
}

/// The warning of Zs dropped, as an import says it.
pub(crate) fn dropped(said: Option<&ZsMoved>) -> Option<CommandWarning> {
    said.filter(|s| s.how == ZWay::Dropped && s.objects > 0)
        .and_then(|s| ObjectZs::Dropped.warning(s.objects, NAMES.answer))
}

/// Whether the Zs were changed (into the project's unit, turned, dropped): what the file says of its heights is then
/// no longer what they are, and it is not repeated.
pub(crate) fn changed(said: Option<&ZsMoved>) -> bool {
    said.is_some_and(|s| s.how != ZWay::Kept)
}
