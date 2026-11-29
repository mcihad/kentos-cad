use super::*;

fn matrix(w: i64, h: i64, px: f64) -> TileMatrix {
    TileMatrix {
        zoom: 3,
        matrix_width: w,
        matrix_height: h,
        tile_width: 256,
        tile_height: 256,
        pixel_x_size: px,
        pixel_y_size: px,
    }
}

#[test]
fn a_window_is_whole_pixels_cut_to_the_grid() {
    let m = matrix(4, 3, 2.0);
    let set = [1000.0, 2000.0, 3048.0, 3536.0];
    // The set's box: 4 × 256 × 2 = 2048 wide, 3 × 256 × 2 = 1536 high from (1000, 3536).
    let w = window(&m, set, [1100.0, 2200.0, 1500.0, 3000.0]).unwrap();
    assert_eq!((w.x, w.y, w.width, w.height), (50, 268, 200, 400));
    assert_eq!(w.origin, [1100.0, 3000.0]);
    // Past the grid on every side: cut.
    let w = window(&m, set, [900.0, 1900.0, 4000.0, 3700.0]).unwrap();
    assert_eq!((w.x, w.y, w.width, w.height), (0, 0, 1024, 768));
    assert_eq!(w.origin, [1000.0, 3536.0]);
    // A half pixel rounds up: 1000.9 is 0.45 pixel in, and 1001 is half a pixel in.
    let w = window(&m, set, [1001.0, 3000.0, 1003.0, 3002.0]).unwrap();
    assert_eq!((w.x, w.width), (1, 1));
    // Nothing on the grid.
    assert!(window(&m, set, [5000.0, 2000.0, 6000.0, 3000.0]).is_none());
}

#[test]
fn a_pyramid_halves_until_one_tile() {
    let l = levels(1000, 300);
    let dims: Vec<_> = l
        .iter()
        .map(|l| (l.width, l.height, l.tiles_x, l.tiles_y))
        .collect();
    assert_eq!(
        dims,
        vec![(1000, 300, 4, 2), (500, 150, 2, 1), (250, 75, 1, 1)]
    );
    // The matrices span the set's whole extent: 4 × 4 tiles at the finest zoom, 2 × 2, then one.
    assert_eq!(
        l.iter().map(|l| l.matrix).collect::<Vec<_>>(),
        vec![4, 2, 1]
    );
    assert_eq!(levels(256, 256).len(), 1);
    assert_eq!(levels(257, 1).len(), 2);
    assert_eq!(levels(1, 1).len(), 1);
}

#[test]
fn a_canvas_halves_by_2_by_2_means_with_zero_past_its_edge() {
    // 3 × 1 pixel canvas, one band: (10, 20, 30); the coarser canvas is 2 × 1.
    let out = halve(&[10, 20, 30], (3, 1), (2, 1), 1);
    // (10 + 20 + 0 + 0 + 2) / 4 = 8; (30 + 0 + 0 + 0 + 2) / 4 = 8.
    assert_eq!(out, vec![8, 8]);
    let out = halve(&[255, 255, 255, 255], (2, 2), (1, 1), 1);
    assert_eq!(out, vec![255]);
    let out = halve(&[1, 1, 1, 0], (2, 2), (1, 1), 1);
    assert_eq!(out, vec![1]);
}

#[test]
fn the_strip_pyramid_makes_the_whole_canvas_pyramid_s_tiles() {
    // A grey picture of 700 × 600: three levels (700 × 600, 350 × 300, 175 × 150); its pixels (x · 7 + y · 3) % 256.
    let (w, h) = (700u32, 600u32);
    let lv = levels(w, h);
    let px = |x: usize, y: usize| ((x * 7 + y * 3) % 256) as u8;
    let side = GPKG_TILE_SIDE as usize;
    // The whole canvas pyramid, as ADR 0556 makes it.
    let mut canvas = vec![0u8; lv[0].tiles_x as usize * side * lv[0].tiles_y as usize * side];
    let cw0 = lv[0].tiles_x as usize * side;
    for y in 0..h as usize {
        for x in 0..w as usize {
            canvas[y * cw0 + x] = px(x, y);
        }
    }
    let mut whole = vec![canvas.clone()];
    for k in 1..lv.len() {
        let (f, t) = (lv[k - 1], lv[k]);
        let next = halve(
            &whole[k - 1],
            (f.tiles_x as usize * side, f.tiles_y as usize * side),
            (t.tiles_x as usize * side, t.tiles_y as usize * side),
            1,
        );
        whole.push(next);
    }
    let mut read = |row: u32, rows: u32| -> Result<write::Buf, String> {
        let mut s = vec![0u8; cw0 * side];
        for y in 0..rows as usize {
            for x in 0..w as usize {
                s[y * cw0 + x] = px(x, row as usize * side + y);
            }
        }
        Ok(write::Buf::U8(s))
    };
    let kind = write::Kind::Picture {
        bands: 1,
        webp: false,
    };
    let zooms = vec![2, 1, 0];
    let mut p = write::Pyramid::new(lv.clone(), zooms, kind, &mut read);
    let mut n = 0;
    while let Some(t) = p.next().unwrap() {
        n += 1;
        let k = (2 - t.zoom) as usize;
        let cw = lv[k].tiles_x as usize * side;
        let decoded = png::decode(&t.data).unwrap();
        let Samples::U8(v) = decoded.samples else {
            panic!()
        };
        for y in 0..side {
            for x in 0..side {
                let at = (t.row as usize * side + y) * cw + t.column as usize * side + x;
                assert_eq!(
                    v[y * side + x],
                    whole[k][at],
                    "zoom {} tile {}/{}",
                    t.zoom,
                    t.column,
                    t.row
                );
            }
        }
    }
    assert_eq!(n, lv.iter().map(|l| l.tiles_x * l.tiles_y).sum::<u32>());
}

#[test]
fn table_names_are_plain_identifiers() {
    assert!(write::table_name_ok("orto"));
    assert!(write::table_name_ok("_Orto_2"));
    assert!(!write::table_name_ok("2orto"));
    assert!(!write::table_name_ok("orto kaplama"));
    assert!(!write::table_name_ok("gpkg_contents"));
    assert!(!write::table_name_ok("SQLITE_x"));
    assert!(!write::table_name_ok(""));
}
