//! İzleyerek nokta (docs/adr/9505 §2), typed as TK while a command waits for a point: from a first point, each next
//! one only moves along the drawing's X or Y axis, whichever the pointer went further along, and Enter gives the
//! place reached to the command. It runs over the command as the point calculator does
//! ([`Session::nest`](crate::Session::nest)).

use crate::Vec2;
use crate::format::Format;
use crate::log::Level;
use crate::prompt::Prompt;
use crate::tool::{Context, Flow, Marker, MarkerShape, Pointer, Preview, Stroke, Tone, Tool};

pub const LABEL: &str = "İzleyerek nokta";

/// What the command line says as it starts.
pub const STARTED: &str = "İzleyerek nokta: her nokta yalnız X ya da Y boyunca ilerler.";

#[derive(Default)]
pub struct PointTrack {
    pts: Vec<Vec2>,
    hover: Option<Vec2>,
    result: Option<Vec2>,
}

impl PointTrack {
    /// `at` moved onto the axis through the last point it is further along; the first point as it is.
    fn along_axis(&self, at: Vec2, cx: &Context<'_>) -> Vec2 {
        let Some(&last) = self.pts.last() else {
            return at;
        };
        let frame = cx.frame();
        let (from, to) = (frame.to_frame(last), frame.to_frame(at));
        frame.to_world(if (to.x - from.x).abs() >= (to.y - from.y).abs() {
            Vec2::new(to.x, from.y)
        } else {
            Vec2::new(from.x, to.y)
        })
    }

    fn take(&mut self, at: Vec2, cx: &mut Context<'_>) {
        crate::points::echo(at, cx);
        self.pts.push(at);
        self.hover = None;
    }
}

impl Tool for PointTrack {
    fn id(&self) -> &'static str {
        "pointTrack"
    }

    fn label(&self) -> &'static str {
        LABEL
    }

    fn prompt(&self) -> Prompt {
        if self.pts.is_empty() {
            return Prompt::new(LABEL, "izlemenin ilk noktasını belirtin");
        }
        Prompt::new(LABEL, "sonraki noktayı belirtin ya da mesafe yazın")
            .option("Geri", "G")
            .also("Undo")
            .option("Noktayı ver", "Enter")
    }

    fn point_count(&self) -> usize {
        self.pts.len()
    }

    fn accepts_points(&self) -> bool {
        true
    }

    fn accept_point(&mut self, p: Vec2, cx: &mut Context<'_>) -> bool {
        self.take(p, cx);
        true
    }

    fn snap_from(&self) -> Option<Vec2> {
        self.pts.last().copied()
    }

    fn pointer_move(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        self.hover = Some(self.along_axis(p.world, cx));
    }

    fn pointer_down(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        let at = self.along_axis(p.world, cx);
        self.take(at, cx);
    }

    /// A distance goes along the axis the pointer is on; a typed point is taken as it is.
    fn input(&mut self, text: &str, cx: &mut Context<'_>) -> bool {
        if crate::prompt::upper_tr(text.trim()) == "G" && !self.pts.is_empty() {
            self.pts.pop();
            return true;
        }
        let Some(at) = cx.typed_point(text, self.pts.last().copied(), self.hover) else {
            return false;
        };
        self.take(at, cx);
        true
    }

    fn confirm(&mut self, cx: &mut Context<'_>) -> Flow {
        let Some(&last) = self.pts.last() else {
            return Flow::Exit;
        };
        let text = format!("İzlenen nokta: {}", cx.format().point(last));
        cx.say(Level::Info, text);
        self.result = Some(last);
        Flow::Exit
    }

    /// The last point goes; with none, still nothing of the drawing under the suspended command.
    fn undo_step(&mut self, _cx: &mut Context<'_>) -> bool {
        self.pts.pop();
        true
    }

    fn finished(&self) -> bool {
        self.result.is_some()
    }

    fn computed(&self) -> Option<Vec2> {
        self.result
    }

    fn preview(&self, _format: &Format) -> Preview {
        let mut out = Preview::default();
        let way: Vec<Vec2> = self.pts.iter().copied().chain(self.hover).collect();
        if way.len() > 1 {
            out.strokes
                .push(Stroke::dashed(way, false, [4.0, 4.0]).tone(Tone::Snap));
        }
        out.markers.extend(self.pts.iter().map(|&at| Marker {
            at,
            shape: MarkerShape::Ring(4.0),
            tone: Tone::Snap,
        }));
        out
    }
}
