//! Small, unfiltered print marks for signs, case objects and the investigator's bag.
use agency_camera_study::ink::*;

pub fn stamp(dst: &mut Plate, src: &Plate, x: i32, y: i32) {
    for j in 0..src.h {
        for i in 0..src.w {
            let c = src.get(i, j);
            if c != 0 {
                dst.dot(x + i, y + j, c);
            }
        }
    }
}
pub fn frame(p: &mut Plate, x: i32, y: i32, w: i32, h: i32, c: Ink) {
    p.rect(x, y, w, 1, c);
    p.rect(x, y + h - 1, w, 1, c);
    p.rect(x, y, 1, h, c);
    p.rect(x + w - 1, y, 1, h, c);
}

// 5 by 7 station lettering. Rows are ordered top to bottom.
fn glyph(c: char) -> [i32; 7] {
    match c {
        'A' => [14, 17, 17, 31, 17, 17, 17],
        'B' => [30, 17, 17, 30, 17, 17, 30],
        'C' => [14, 17, 16, 16, 16, 17, 14],
        'D' => [30, 17, 17, 17, 17, 17, 30],
        'E' => [31, 16, 16, 30, 16, 16, 31],
        'F' => [31, 16, 16, 30, 16, 16, 16],
        'G' => [14, 17, 16, 23, 17, 17, 14],
        'H' => [17, 17, 17, 31, 17, 17, 17],
        'I' => [14, 4, 4, 4, 4, 4, 14],
        'J' => [7, 2, 2, 2, 2, 18, 12],
        'K' => [17, 18, 20, 24, 20, 18, 17],
        'L' => [16, 16, 16, 16, 16, 16, 31],
        'M' => [17, 27, 21, 21, 17, 17, 17],
        'N' => [17, 25, 25, 21, 19, 19, 17],
        'O' => [14, 17, 17, 17, 17, 17, 14],
        'P' => [30, 17, 17, 30, 16, 16, 16],
        'Q' => [14, 17, 17, 17, 21, 18, 13],
        'R' => [30, 17, 17, 30, 20, 18, 17],
        'S' => [15, 16, 16, 14, 1, 1, 30],
        'T' => [31, 4, 4, 4, 4, 4, 4],
        'U' => [17, 17, 17, 17, 17, 17, 14],
        'V' => [17, 17, 17, 17, 17, 10, 4],
        'W' => [17, 17, 17, 21, 21, 27, 17],
        'X' => [17, 17, 10, 4, 10, 17, 17],
        'Y' => [17, 17, 10, 4, 4, 4, 4],
        'Z' => [31, 1, 2, 4, 8, 16, 31],
        '0' => [14, 17, 19, 21, 25, 17, 14],
        '1' => [4, 12, 4, 4, 4, 4, 14],
        '2' => [14, 17, 1, 2, 4, 8, 31],
        '3' => [30, 1, 1, 14, 1, 1, 30],
        '4' => [2, 6, 10, 18, 31, 2, 2],
        '5' => [31, 16, 16, 30, 1, 1, 30],
        '6' => [14, 16, 16, 30, 17, 17, 14],
        '7' => [31, 1, 2, 4, 4, 8, 8],
        '8' => [14, 17, 17, 14, 17, 17, 14],
        '9' => [14, 17, 17, 15, 1, 2, 12],
        '-' => [0, 0, 0, 31, 0, 0, 0],
        _ => [0; 7],
    }
}
pub fn letters(p: &mut Plate, word: &str, x: i32, y: i32, u: i32, color: Ink) {
    for (i, c) in word.chars().enumerate() {
        let x = x + i as i32 * u * 6;
        for (r, row) in glyph(c).into_iter().enumerate() {
            for col in 0..5 {
                if row & (16 >> col) != 0 {
                    p.rect(x + col * u, y + r as i32 * u, u, u, color);
                }
            }
        }
    }
}
pub fn sign(word: &str, fg: Ink, bg: Ink) -> Plate {
    let w = word.len() as i32 * 24 + 24;
    let mut p = Plate::new(w, 45, VOID);
    p.rect(1, 1, w - 2, 42, bg);
    let trim = mix(bg, fg, 0.56);
    for y in [3, 40] {
        p.rect(3, y, w - 6, 2, trim);
    }
    for x in [3, w - 5] {
        p.rect(x, 5, 2, 35, trim);
    }
    letters(&mut p, word, 14, 11, 4, VOID);
    letters(&mut p, word, 14, 8, 4, fg);
    for x in [7, w - 9] {
        for y in [7, 36] {
            p.rect(x, y, 2, 2, fg);
        }
    }
    p
}
pub fn tonic() -> Plate {
    let mut p = Plate::new(24, 43, 0);
    p.rect(7, 1, 10, 9, VOID);
    p.rect(8, 2, 8, 6, BRASS);
    p.rect(8, 2, 8, 1, BONE);
    p.poly(
        VOID,
        &[
            (6, 7),
            (18, 7),
            (18, 12),
            (22, 16),
            (22, 39),
            (19, 42),
            (4, 42),
            (1, 39),
            (1, 16),
            (6, 11),
        ],
    );
    p.poly(
        0x2c6a67,
        &[
            (7, 9),
            (17, 9),
            (17, 13),
            (20, 16),
            (20, 38),
            (18, 40),
            (5, 40),
            (3, 38),
            (3, 17),
            (7, 13),
        ],
    );
    p.rect(4, 17, 15, 21, 0x53b49a);
    p.rect(6, 14, 2, 23, 0xbcfbd5);
    p.rect(7, 9, 11, 2, 0x9cdbcd);
    p.rect(2, 20, 19, 14, 0xefcb8f);
    p.rect(3, 20, 15, 13, BONE);
    p.rect(10, 22, 3, 9, RED);
    p.rect(7, 25, 9, 3, RED);
    p
}

/// The dispatch time on the house clocks must not be confused with
/// the stopped watch in the examiner's report.
pub fn house_clock() -> Plate {
    let mut p = Plate::new(83, 83, 0);
    for (r, c) in [
        (41, VOID),
        (39, 0x793f2d),
        (37, 0xeeaf63),
        (36, 0x563025),
        (33, VOID),
        (31, 0xe8ad5e),
        (29, 0xffdc97),
    ] {
        p.oval(41, 41, r, r, c);
    }
    for i in 0..12 {
        let a = i as f32 * std::f32::consts::TAU / 12.;
        let x = |r: f32| 41 + (r * a.sin()).round() as i32;
        let y = |r: f32| 41 - (r * a.cos()).round() as i32;
        let major = i % 3 == 0;
        for j in 0..if major { 3 } else { 2 } {
            let r = if major { 21. } else { 24. };
            p.line(x(r) + j - 1, y(r), x(28.) + j - 1, y(28.), 0x341e1f);
        }
    }
    // 00:38 at Bracken House.
    for j in -1..=1 {
        p.line(41 + j, 41, 47 + j, 24, VOID);
        p.line(41, 41 + j, 22, 58 + j, 0x35202a);
    }
    p.oval(41, 41, 3, 3, 0x8f3328);
    p.dot(41, 41, 0xffe9b3);
    p
}

pub fn boiler_dial() -> Plate {
    let mut p = Plate::new(52, 52, 0);
    for (r, c) in [(25, VOID), (23, BRASS), (21, 0x473334), (19, 0xeabc7f)] {
        p.oval(26, 26, r, r, c);
    }
    for j in -6..=6 {
        let a = j as f32 * 0.34;
        let d = if j % 3 == 0 { 12. } else { 15. };
        let x = |r: f32| 26 + (r * a.sin()) as i32;
        let y = |r: f32| 26 - (r * a.cos()) as i32;
        p.line(x(d), y(d), x(18.), y(18.), if j > 3 { RED } else { VOID });
    }
    p.rect(16, 32, 20, 5, 0x72533d);
    p.line(25, 26, 36, 16, RED);
    p.line(26, 26, 37, 16, RED);
    p.oval(26, 26, 2, 2, VOID);
    p
}
