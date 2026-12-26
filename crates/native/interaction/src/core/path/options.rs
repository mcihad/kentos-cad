//! The path tool's options (path.rs's Path).

use super::*;

impl Path {
    /// Option letters: Y, L, Ş, G and the arc options. False when the key is none of them now.
    pub(super) fn option(&mut self, key: &str, cx: &mut Context<'_>) -> bool {
        // Rays have no arcs and no direction to go on in: only Geri applies.
        if self.fixed() && key != "G" {
            return false;
        }
        // Biçim değiştir's line has straight edges only (docs/adr/0173 §6);
        // Geri before its first point lets the object go.
        if self.shape == Shape::Reshape {
            if matches!(key, "Y" | "İ" | "I") {
                return false;
            }
            if key == "G" && self.pts.is_empty() && self.reshape_target.is_some() {
                self.reshape_target = None;
                self.reshaped = None;
                cx.selection.set_hover(None);
                return true;
            }
        }
        // Dik kapat (docs/adr/0166 §4): a ring of three corners or more, its
        // last edge drawn straight, closes square on its first edge.
        if key == "D" && !self.arc_mode && self.shape.closed() && self.pts.len() >= 3 {
            self.square_close(cx);
            return true;
        }
        // Duvar (docs/adr/0339 §6): its values, Hiza turning round, Kapat writing it closed.
        if self.shape == Shape::Wall {
            if key == "G" && self.wall_ask.is_some() {
                self.wall_ask = None;
                return true;
            }
            if self.wall_ask.is_none() {
                if let Some(ask) = wall::ask_of(key, self.curtain) {
                    self.wall_ask = Some(ask);
                    return true;
                }
                if key == "H" {
                    wall::next_justify(cx);
                    self.see(cx);
                    self.redraw_wall(cx);
                    return true;
                }
                // Kapanınca mahal on or off (docs/adr/8022).
                if key == "M" {
                    cx.memory.wall_room = !cx.memory.wall_room;
                    self.see(cx);
                    return true;
                }
                if key == "K" && self.pts.len() >= 2 {
                    self.close_wall(cx);
                    return true;
                }
            }
        }
        // Çoklu çizgi (docs/adr/0258): Kapat closes it with a straight edge, a closed line and no
        // area; Genişlik asks for every edge's width, kept for the session.
        if self.shape == Shape::Open && !self.ask_width {
            if key == "K" && self.pts.len() >= 2 {
                self.close_line(cx);
                return true;
            }
            if key == "E" && self.takes_widths() {
                self.ask_width = true;
                return true;
            }
        }
        if key == "G" && self.ask_width {
            // Geri leaves the width as it was; the points stay.
            self.ask_width = false;
            self.width_start = None;
            return true;
        }
        // The arc pairs (docs/adr/0288): what follows an angle, a centre or a radius.
        if self.arc_mode && !self.pts.is_empty() {
            let pair = match (self.spec, key) {
                (Spec::Angle { sweep: Some(sweep) }, "M") => Some(Spec::AngleCentre { sweep }),
                (Spec::Angle { sweep: Some(sweep) }, "R") => Some(Spec::ChordBy {
                    sweep: Some(sweep),
                    r: None,
                }),
                (Spec::Centre { c: Some(c) }, "A") => Some(Spec::CentreAngle { c }),
                (Spec::Centre { c: Some(c) }, "L") => Some(Spec::CentreChord { c }),
                (Spec::Radius { r: Some(r) }, "A") => Some(Spec::ChordBy {
                    sweep: None,
                    r: Some(r),
                }),
                _ => None,
            };
            if let Some(spec) = pair {
                self.spec = spec;
                return true;
            }
        }
        // A chosen centre's options are the angle, the chord and Geri, which lets the centre go (docs/adr/9505 §3).
        if self.arc_mode && key == "G" && matches!(self.spec, Spec::Centre { c: Some(_) }) {
            self.spec = Spec::Tangent;
            return true;
        }
        let arc = match key {
            "A" => Some(Spec::Angle { sweep: None }),
            "M" => Some(Spec::Centre { c: None }),
            "R" => Some(Spec::Radius { r: None }),
            "İ" | "I" => Some(Spec::Second { via: None }),
            "T" => Some(Spec::Direction { dir: None }),
            _ => None,
        };
        if key == "Y" || (self.arc_mode && key == self.straight_key()) {
            self.arc_mode = key == "Y";
            self.arc_via = None;
            self.spec = Spec::Tangent;
            self.ask_length = false;
        } else if let (true, Some(arc), false) = (self.arc_mode, arc, self.pts.is_empty()) {
            self.spec = arc;
        } else if !self.arc_mode && key == self.length_key() && !self.pts.is_empty() {
            if self.tangent().is_none() {
                cx.say(
                    Level::Warn,
                    "Uzunlukla devam için önce bir parça çizin; ilk parçanın doğrultusu yok.",
                );
                return true;
            }
            self.ask_length = true;
        } else if !self.arc_mode && (key == "İ" || key == "I") && !self.pts.is_empty() {
            cx.memory.trace = !cx.memory.trace;
            self.memory.trace = cx.memory.trace;
            self.way = None;
        } else if !self.arc_mode && key == "Ş" && !self.pts.is_empty() {
            cx.memory.stream = !cx.memory.stream;
            self.memory.stream = cx.memory.stream;
        } else if !self.arc_mode && key == "B" && self.memory.stream && !self.pts.is_empty() {
            self.ask_step = true;
        } else if key == "G" && self.ask_step {
            // Geri leaves the step as it was; the points stay.
            self.ask_step = false;
        } else if key == "G" && self.arc_via.is_some() {
            self.arc_via = None;
        } else if key == "G" && self.shape == Shape::Continue && self.pts.len() == 1 {
            // Sürdür: the end alone goes back to picking the object.
            self.reset();
            cx.selection.set_hover(None);
        } else if key == "G" && !self.pts.is_empty() {
            self.pts.pop();
            self.bulges.pop();
            self.edge_widths.truncate(self.bulges.len());
            self.spec = Spec::Tangent;
            // A length waited for along the last direction is not waited for any more (docs/adr/0067).
            self.ask_length = false;
        } else {
            return false;
        }
        true
    }

    /// Dik kapat: the corner where the line through the last corner square
    /// to the last edge meets the line through the first corner square to
    /// the first edge (the edges' chords), then the shape closes. A shape
    /// already square there takes no corner; parallel edges, none at all.
    pub(super) fn square_close(&mut self, cx: &mut Context<'_>) {
        let n = self.pts.len();
        let (first, last) = (self.pts[0], self.pts[n - 1]);
        let Some(corner) = square_corner(first, self.pts[1], self.pts[n - 2], last) else {
            cx.say(Level::Warn, NO_SQUARE_CLOSE.to_owned());
            return;
        };
        if dist(corner, last) > SAME && dist(corner, first) > SAME {
            points::echo(corner, cx);
            self.pts.push(corner);
            self.bulges.push(0.0);
        }
        self.closing = 0.0;
        self.finish(cx);
    }
}
