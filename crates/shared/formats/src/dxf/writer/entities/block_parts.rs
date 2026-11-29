//! A dimension's or a table's block parts written (entities.rs's Writer).

use super::*;

impl Writer<'_> {
    /// A block entity's head: on layer 0, owned by the block, colour BYBLOCK
    /// unless the pen has one (and its line type and weight, docs/adr/0205 §6).
    pub(super) fn block_head(&mut self, kind: &str, record: u64) {
        let h = self.handles.take();
        let pen = self.pen;
        let o = &mut *self.blocks;
        o.str(0, kind);
        o.handle(5, h);
        o.handle(330, record);
        o.str(100, "AcDbEntity");
        o.str(8, "0");
        if let Some(name) = pen.ltype {
            o.str(6, name);
        }
        match pen.color {
            Some(c) => {
                o.int(62, i64::from(c.aci));
                if let Some(rgb) = c.rgb {
                    o.int(420, rgb);
                }
            }
            None => o.int(62, 0),
        }
        if let Some(w) = pen.weight {
            o.int(370, w);
        }
    }

    /// An anonymous block's BLOCK (a dimension's, a table's).
    pub(super) fn block_begin(&mut self, record: u64, name: &str) {
        // 1: anonymous.
        self.block_begin_flags(record, name, 1);
    }

    pub(super) fn block_begin_flags(&mut self, record: u64, name: &str, flags: i64) {
        let h = self.handles.take();
        let o = &mut *self.blocks;
        o.str(0, "BLOCK");
        o.handle(5, h);
        o.handle(330, record);
        o.str(100, "AcDbEntity");
        o.str(8, "0");
        o.str(100, "AcDbBlockBegin");
        o.str(2, name);
        o.int(70, flags);
        o.xyz(10, v(0.0, 0.0));
        o.str(3, name);
        o.str(1, "");
    }

    pub(super) fn block_end(&mut self, record: u64) {
        let h = self.handles.take();
        let o = &mut *self.blocks;
        o.str(0, "ENDBLK");
        o.handle(5, h);
        o.handle(330, record);
        o.str(100, "AcDbEntity");
        o.str(8, "0");
        o.str(100, "AcDbBlockEnd");
    }

    pub(super) fn block_line(&mut self, record: u64, a: Vec2, b: Vec2) {
        self.block_head("LINE", record);
        self.blocks.str(100, "AcDbLine");
        self.blocks.xyz(10, a);
        self.blocks.xyz(11, b);
    }

    /// A filled triangle (a dimension's filled arrowhead, docs/adr/0183 §3).
    pub(super) fn block_solid(&mut self, record: u64, p: [Vec2; 3]) {
        self.block_head("SOLID", record);
        let o = &mut *self.blocks;
        o.str(100, "AcDbTrace");
        o.xyz(10, p[0]);
        o.xyz(11, p[1]);
        o.xyz(12, p[2]);
        o.xyz(13, p[2]);
    }

    /// A filled four-cornered strip (a table's frame band, docs/adr/0184 §7),
    /// its corners in order round it: SOLID runs 1 2 4 3.
    pub(super) fn block_quad(&mut self, record: u64, p: [Vec2; 4]) {
        self.block_head("SOLID", record);
        let o = &mut *self.blocks;
        o.str(100, "AcDbTrace");
        o.xyz(10, p[0]);
        o.xyz(11, p[1]);
        o.xyz(12, p[3]);
        o.xyz(13, p[2]);
    }

    /// A filled disc of radius `r` about `c` (a dimension's dot): a closed
    /// polyline of two half circles of radius r/2, r wide (a DONUT).
    pub(super) fn block_dot(&mut self, record: u64, c: Vec2, r: f64) {
        self.block_head("LWPOLYLINE", record);
        let o = &mut *self.blocks;
        o.str(100, "AcDbPolyline");
        o.int(90, 2);
        o.int(70, 1);
        o.real(43, r);
        o.real(10, c.x - r / 2.0);
        o.real(20, c.y);
        o.real(42, 1.0);
        o.real(10, c.x + r / 2.0);
        o.real(20, c.y);
        o.real(42, 1.0);
    }

    /// A circle of radius `r` about `c` (a blank dot's).
    pub(super) fn block_circle(&mut self, record: u64, c: Vec2, r: f64) {
        self.block_head("CIRCLE", record);
        let o = &mut *self.blocks;
        o.str(100, "AcDbCircle");
        o.xyz(10, c);
        o.real(40, r);
    }

    /// A polyline through `pts`, closed back to its first when `closed`.
    pub(super) fn block_polyline(&mut self, record: u64, pts: &[Vec2], closed: bool) {
        self.block_head("LWPOLYLINE", record);
        let o = &mut *self.blocks;
        o.str(100, "AcDbPolyline");
        o.int(90, pts.len() as i64);
        o.int(70, i64::from(closed));
        for p in pts {
            o.real(10, p.x);
            o.real(20, p.y);
        }
    }

    /// Counter-clockwise from a0 to a1 (radians).
    pub(super) fn block_arc(&mut self, record: u64, c: Vec2, r: f64, a0: f64, a1: f64) {
        self.block_head("ARC", record);
        let o = &mut *self.blocks;
        o.str(100, "AcDbCircle");
        o.xyz(10, c);
        o.real(40, r);
        o.str(100, "AcDbArc");
        o.real(50, deg(norm_angle(a0)));
        o.real(51, deg(norm_angle(a1)));
    }

    /// The value, centred on `middle` along `rotation` (degrees); over the
    /// drawing's background when `mask` (Zemin, docs/adr/0147 §8).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn block_mtext(
        &mut self,
        record: u64,
        middle: Vec2,
        height: f64,
        rotation: f64,
        text: &str,
        mask: bool,
        style: &str,
    ) {
        // Middle centre.
        self.block_mtext_at(record, middle, height, rotation, text, 5, mask, style);
    }

    /// A leader's note in its block (docs/adr/0327 §6): attached at `attach` (MTEXT's 71), in Standard.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn block_mtext_attached(
        &mut self,
        record: u64,
        at: Vec2,
        height: f64,
        rotation: f64,
        text: &str,
        attach: i64,
        mask: bool,
    ) {
        self.block_mtext_at(record, at, height, rotation, text, attach, mask, "Standard");
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn block_mtext_at(
        &mut self,
        record: u64,
        middle: Vec2,
        height: f64,
        rotation: f64,
        text: &str,
        attach: i64,
        mask: bool,
        style: &str,
    ) {
        self.block_head("MTEXT", record);
        let (s, c) = sin_cos_deg(rotation);
        // Its capitals' height in its style's face, its point lowered so its baseline stays (docs/adr/8046 §3).
        let share = self.styles.share(style);
        let drop = super::super::super::capitals::drop(
            super::super::super::capitals::attach_up(attach),
            height,
            share,
        );
        let (fx, fy) = super::super::super::capitals::lowered((middle.x, middle.y), (s, c), drop);
        let o = &mut *self.blocks;
        o.str(100, "AcDbMText");
        o.xyz(10, v(fx, fy));
        o.real(40, super::super::super::capitals::written(height, share));
        o.real(41, 0.0);
        // Where it hangs from its point, left to right.
        o.int(71, attach);
        o.int(72, 1);
        mtext_chunks(o, &dim::mtext_value(text));
        // The value's typeface (docs/adr/0183 §7): a face record's, else Standard.
        o.str(7, style);
        o.xyz(11, v(c, s));
        if mask {
            // The drawing's background behind it, a tenth of its height round (the app's margin).
            o.int(90, 3);
            o.int(63, 256);
            o.real(45, 1.1);
            o.int(441, 0);
        }
    }
}
