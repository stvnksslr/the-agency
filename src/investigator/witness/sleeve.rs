//! The arm is seen almost end-on. The cloth at the shoulder hides the
//! inside of the bend and the far sleeve narrows towards the hand.
use super::*;

const SEAM: Ink = 0x070d18;
const OIL: Ink = 0x0b1727;
const DARK: Ink = 0x112538;
const BLUE: Ink = 0x193448;
const WOOL: Ink = 0x214457;
const HALF: Ink = 0x31596a;
const LIT: Ink = 0x487586;
const SKY: Ink = 0x79989f;

pub(super) fn draw(pose: &Pose) -> Plate {
    // The leading hand swings past the usual sightline during a strike.
    let mut cel = Plate::new(244, 316, 0);
    let elbow = pose.elbow - ELBOW;
    let wrist = pose.wrist - WRIST;
    far_sleeve(&mut Brush {
        ink: &mut cel,
        attach: |v: Vec2| {
            let follow = smooth((v.x - 74.) / 53.);
            v.lerp(
                pose.wrist + pose.twist.rotate(v - WRIST) + pose.support,
                follow,
            )
        },
    });
    if pose.support.y > 0. {
        hand::magazine(&mut cel, pose);
    }
    // Skin the cut panels to the projected joints. Rotating a flat panel
    // along the projected bone would flip it when the elbow passes under
    // the wrist. The overlapping folds absorb the change in length.
    let mut lower = Brush {
        ink: &mut cel,
        attach: |v: Vec2| {
            let t = smooth((v.y - WRIST.y) / (ELBOW.y - WRIST.y));
            v + wrist.lerp(elbow, t)
        },
    };
    forearm(&mut lower);
    hand::draw(&mut cel, pose);
    cuff(&mut Brush {
        ink: &mut cel,
        attach: |v| pose.wrist + pose.twist.rotate(v - WRIST),
    });
    // Pin the seam to the shoulder. The outer folds move with the
    // elbow while the cloth near the camera hangs almost still.
    let mut near = Brush {
        ink: &mut cel,
        attach: |v: Vec2| {
            let t = smooth((v.x - SHOULDER.x) / 54.);
            let lift = 0.82 - 0.62 * smooth((v.y - ELBOW.y) / 73.);
            v + elbow * t * vec2(1., lift)
        },
    };
    upper(&mut near);
    if pose.wet {
        droplets(&mut near, pose.clock);
    }
    cel
}

#[rustfmt::skip]
fn far_sleeve(p: &mut Brush<impl Fn(Vec2) -> Vec2>) {
    // A narrow strip of the other arm shows beyond the collar. Most of
    // it stays in the shadow of the cheek through the lift.
    p.fill(SEAM, [(78,212),(108,181),(123,170),(131,164),(145,172),
        (153,191),(147,219),(124,238),(102,227)]);
    p.fill(OIL, [(91,207),(112,182),(124,172),(133,170),(141,181),(126,199)]);
    p.fill(DARK, [(103,191),(121,174),(129,173),(116,187),(112,187)]);
    p.stroke(BLUE, [(115,180),(123,173),(127,173)]);
    p.fill(0x1d1120, [(122,173),(126,166),(133,161),(141,162),(146,166),
        (143,180),(134,189),(131,180)]);
    p.fill(0x552730, [(124,171),(130,165),(138,163),(143,165),(138,181),(132,178)]);
    p.fill(0x843a34, [(126,171),(132,165),(138,164),(132,170),(131,174)]);
    p.stroke(0xd77e46, [(128,168),(132,165),(135,164)]);
    p.stroke(0x35192a, [(132,177),(130,173),(133,169)]);
    p.stroke(DARK, [(121,174),(125,174),(131,180)]);
}

#[rustfmt::skip]
fn forearm(p: &mut Brush<impl Fn(Vec2) -> Vec2>) {
    p.fill(SEAM, [(129,202),(132,189),(137,176),(153,174),(170,183),(173,190),
        (179,196),(182,207),(185,216),(183,234),(168,249),(135,232)]);
    p.fill(OIL, [(131,200),(135,187),(142,176),(164,182),(171,191),(177,197),
        (181,211),(184,221),(179,235),(146,229)]);
    p.fill(DARK, [(133,199),(134,190),(143,178),(164,183),(169,191),(175,201),
        (178,214),(166,204),(169,212),(154,212)]);
    p.fill(BLUE, [(135,197),(139,184),(154,183),(163,190),(166,203),(158,195),
        (160,202),(143,198)]);
    p.fill(WOOL, [(137,195),(141,185),(151,186),(156,196),(146,191),(145,194)]);
    p.fill(OIL, [(151,188),(161,192),(172,204),(164,200),(159,194)]);
    p.fill(HALF, [(136,192),(139,185),(143,185),(140,191)]);
    p.stroke(HALF, [(168,190),(174,196),(177,203)]);
    p.stroke(LIT, [(174,195),(177,198)]);
    p.stroke(BLUE, [(170,202),(175,209),(178,219)]);
}

#[rustfmt::skip]
fn cuff(p: &mut Brush<impl Fn(Vec2) -> Vec2>) {
    // The lining turns over the wrist, then disappears behind the sleeve.
    p.fill(SEAM, [(132,186),(134,177),(139,171),(150,172),(160,176),(166,181),
        (171,193),(160,192),(143,188)]);
    p.fill(0x75463e, [(135,180),(139,172),(148,173),(158,176),(164,181),
        (167,188),(151,179)]);
    p.fill(0xcca67d, [(136,177),(140,173),(146,173),(153,175),(163,181),(155,178),
        (145,176),(139,178)]);
    p.stroke(0xffdfa5, [(138,175),(141,173),(144,173)]);
    p.stroke(0xad8061, [(153,176),(158,178),(164,182)]);
    p.fill(OIL, [(133,185),(134,179),(139,175),(148,175),(161,180),(171,186),
        (170,192),(158,191),(146,187)]);
    p.fill(BLUE, [(134,184),(136,179),(140,176),(148,176),(161,181),(159,188),(143,185)]);
    p.fill(HALF, [(135,182),(140,176),(147,176),(141,179),(138,183)]);
    p.stroke(LIT, [(135,180),(140,176),(148,176),(156,179)]);
    p.stroke(WOOL, [(158,180),(167,185),(169,188)]);
    p.stroke(SEAM, [(133,186),(143,186),(158,190),(170,193)]);
    p.stroke(HALF, [(137,185),(147,186),(159,190)]);
    p.fill(SEAM, [(153,183),(155,181),(158,182),(159,185),(157,187),(154,186)]);
    p.fill(0xa86c3a, [(154,183),(156,182),(158,183),(157,186),(154,185)]);
    p.stroke(0xe1a75d, [(154,184),(155,183),(156,183)]);
    p.dot(155,183,0xffdea0);
}

#[rustfmt::skip]
fn upper(p: &mut Brush<impl Fn(Vec2) -> Vec2>) {
    // The collar overlaps the left edge. At full extension only the
    // outside of the sleeve and a few deep folds below it are in view.
    p.fill(SEAM, [(110,249),(111,204),(119,189),(129,188),(142,193),(153,195),
        (164,202),(173,210),(179,221),(183,237),(190,252),(194,269),
        (193,281),(187,294),(175,302),(156,304),(142,301),(122,283)]);
    p.fill(OIL, [(113,248),(114,205),(121,191),(129,190),(142,195),(153,197),
        (166,206),(172,213),(177,223),(181,238),(188,253),(192,270),
        (190,283),(184,294),(173,300),(155,301),(141,298),(124,282)]);
    p.fill(DARK, [(116,209),(122,193),(130,191),(139,195),(148,197),(158,201),
        (168,211),(173,220),(176,234),(168,223),(172,232),(171,235),(166,224),
        (155,215),(143,213),(137,207)]);
    p.fill(BLUE, [(122,196),(126,191),(139,196),(154,200),(162,206),(171,219),
        (160,209),(151,206),(158,212),(145,206),(134,206)]);
    p.fill(WOOL, [(125,191),(140,196),(150,198),(158,203),(145,200),
        (149,203),(133,198)]);
    p.stroke(HALF, [(126,192),(134,194),(140,197),(149,198),(155,201)]);
    p.stroke(LIT, [(135,194),(141,197),(147,198)]);
    p.stroke(BLUE, [(146,210),(156,213),(163,218)]);
    p.stroke(WOOL, [(160,205),(167,211),(170,216)]);
    // Compression ridges end in short broken stitches at the outer edge.
    p.fill(SEAM, [(145,224),(159,228),(168,237),(173,251),(165,241),(161,239),
        (165,246),(159,240),(154,231)]);
    p.fill(DARK, [(164,216),(173,225),(178,238),(182,244),(186,259),(181,251),
        (181,257),(173,238),(172,232)]);
    p.fill(BLUE, [(167,219),(174,228),(178,240),(174,235)]);
    p.stroke(WOOL, [(173,219),(176,225),(178,234)]);
    p.stroke(HALF, [(181,239),(184,247)]);
    p.stroke(BLUE, [(184,249),(188,261),(189,271)]);
    p.stroke(DARK, [(159,245),(166,256),(169,269)]);
    p.fill(SEAM, [(160,257),(165,265),(167,276),(164,283),(153,295),(160,275)]);
    p.fill(DARK, [(156,296),(174,284),(184,271),(183,282),(175,289),(162,296)]);
    p.stroke(BLUE, [(168,294),(178,288),(185,279)]);
    for (x,y) in [(169,212),(172,216),(175,221),(177,227),(178,233),(181,240)] {
        p.stroke(WOOL, [(x,y),(x,y+1)]);
    }
}

fn droplets(p: &mut Brush<impl Fn(Vec2) -> Vec2>, clock: f32) {
    for (i, (x, y)) in [
        (136, 196),
        (142, 201),
        (148, 199),
        (152, 205),
        (160, 208),
        (164, 212),
        (169, 220),
        (175, 226),
    ]
    .into_iter()
    .enumerate()
    {
        let t = (clock * 0.76 + i as f32 * 0.37).fract();
        if t > 0.65 {
            continue;
        }
        let y = y + (t * t * 9.) as i32;
        p.dot(x, y + 1, DARK);
        p.dot(x, y, if t < 0.32 { 0xb2d0d6 } else { SKY });
        if t < 0.22 {
            p.dot(x + 1, y, HALF);
        }
    }
}
