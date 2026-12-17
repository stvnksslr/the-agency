//! Close view at the native pixel size. The palm rolls with the sleeve
//! while the far end of the silhouette follows the point in the room.
use super::*;

pub(super) const PALM: Vec2 = vec2(-5., -22.);
const REACH: f32 = 27.;

pub(super) fn tip(pose: &Pose) -> Vec2 {
    pose.palm + pose.turn * REACH
}

pub(super) fn magazine(cel: &mut Plate, pose: &Pose) {
    use sidearm::*;
    // Keep the base in the support hand. Only expose the part that has
    // cleared the bottom of the grip as the two hands separate.
    let base = pose.wrist + pose.support + pose.twist.rotate(vec2(-16., -14.));
    let length = (pose.support.y * 0.65).min(23.) as i32;
    let mut p = Brush {
        ink: cel,
        attach: |v: Vec2| base + vec2(v.x - v.y * 0.24, v.y),
    };
    if length > 2 {
        p.fill(BLACK, [(-6, 1), (-5, -length), (5, -length), (6, 1)]);
        p.fill(SLATE, [(-4, 0), (-4, 1 - length), (4, 1 - length), (5, 0)]);
        p.stroke(EDGE, [(-3, 0), (-3, 2 - length)]);
        for y in (4..length - 1).step_by(4) {
            p.dot(1, -y, BLACK);
        }
        if pose.fresh_magazine && length == 23 {
            p.stroke(0xffbd65, [(-3, -22), (3, -22)]);
        }
    }
    p.fill(0x883a35, [(-8, 1), (-5, -3), (4, -3), (5, 2), (-6, 5)]);
    p.stroke(0xe28a52, [(-7, 0), (-4, -3), (3, -3)]);
    p.stroke(0x532334, [(-3, 1), (4, 0)]);
}

pub(super) fn draw(cel: &mut Plate, pose: &Pose) {
    let mut hand = Brush {
        ink: cel,
        attach: |v| pose.wrist + pose.twist.rotate(v),
    };
    palm(&mut hand);
    let near = pose.palm;
    let far = tip(pose);
    // The far end gets narrower. Its sides turn with the line of sight,
    // while the near face stays square to the hand.
    let across = pose.twist.perp().lerp(pose.turn.perp(), 0.36);
    let mut steel = Brush {
        ink: cel,
        attach: |v: Vec2| {
            let t = v.x / REACH;
            near.lerp(far, t) + across * v.y * (1. - 0.32 * t)
        },
    };
    profile(&mut steel);
    back(&mut Brush {
        ink: cel,
        attach: |v| near + pose.twist.rotate(v),
    });
}

#[rustfmt::skip]
fn palm(p: &mut Brush<impl Fn(Vec2) -> Vec2>) {
    const LINE: Ink = 0x1d1220;
    const RED: Ink = 0x532334;
    const SHADE: Ink = 0x883a35;
    const SKIN: Ink = 0xb55c3c;
    const LIT: Ink = 0xe28a52;
    // From behind, the plane across the back of the hand is broad. Only
    // the tips of the knuckles break its outline on the far side.
    p.fill(LINE, [(-14,1),(-15,-8),(-11,-17),(-7,-20),(6,-21),(15,-20),
        (19,-17),(19,-12),(18,-10),(17,-6),(15,-4),(14,0),(9,7),(-7,8)]);
    p.fill(RED, [(-13,1),(-14,-8),(-10,-16),(-6,-18),(12,-19),(18,-16),
        (18,-12),(14,-10),(16,-8),(15,-6),(11,-4),(10,3),(-8,4)]);
    p.fill(SHADE, [(-13,-7),(-10,-15),(-6,-17),(2,-12),(14,-17),(17,-15),(15,-11),
        (4,-8),(-4,-4)]);
    p.fill(SHADE, [(-12,-2),(-11,-10),(-7,-14),(4,-12),(14,-13),(16,-10),
        (13,-6),(10,-4),(13,-4),(10,-1),(5,2),(-5,1)]);
    p.fill(SKIN, [(-11,-7),(-7,-11),(0,-11),(9,-16),(15,-15),(16,-12),
        (9,-8),(13,-7),(8,-3),(4,-2),(-4,-4)]);
    p.fill(SHADE, [(-3,-6),(5,-10),(8,-9),(3,-5)]);
    p.fill(RED, [(-12,-12),(-6,-15),(4,-13),(10,-16),(5,-11),(-5,-9)]);
    p.stroke(LIT, [(-1,-8),(6,-11),(9,-14)]);
    p.stroke(LIT, [(11,-15),(15,-17),(17,-16)]);
    p.stroke(SHADE, [(11,-13),(15,-14),(17,-13)]);
    p.stroke(LIT, [(10,-9),(14,-12),(16,-11)]);
    p.stroke(0xffbf78, [(14,-12),(15,-12)]);
    p.stroke(RED, [(14,-8),(16,-8)]);
    p.stroke(SKIN, [(10,-5),(14,-7)]);
    p.stroke(SHADE, [(3,-5),(8,-7)]);
    p.stroke(RED, [(-11,-7),(-6,-5),(-3,-2)]);
    p.stroke(SKIN, [(-12,-8),(-10,-12)]);
}

#[rustfmt::skip]
fn profile(p: &mut Brush<impl Fn(Vec2) -> Vec2>) {
    use sidearm::*;
    p.fill(BLACK, [(0,-8),(22,-8),(23,-10),(26,-10),(26,-8),(29,-6),(29,5),
        (26,8),(15,10),(10,12),(0,10),(-3,6)]);
    p.fill(BLUE, [(0,-7),(23,-7),(27,-5),(27,4),(24,6),(6,9)]);
    p.fill(SLATE, [(0,-7),(24,-7),(27,-5),(6,-4)]);
    p.fill(DARK, [(6,-3),(27,-4),(27,4),(24,6),(7,8)]);
    p.fill(BLUE, [(7,-3),(27,-4),(27,-1),(9,0)]);
    p.stroke(EDGE, [(5,-6),(17,-7),(23,-7)]);
    p.stroke(LIGHT, [(18,-7),(21,-7)]);
    p.stroke(SLATE, [(9,-3),(26,-4)]);
    p.stroke(SLATE, [(11,7),(25,5)]);
    p.stroke(0x604649, [(17,9),(25,7)]);
    p.stroke(BLACK, [(10,-2),(10,4)]);
    p.stroke(SLATE, [(11,-2),(11,4)]);
    p.stroke(BLACK, [(13,-2),(13,3)]);
    p.dot(24,-9,0xf4ca81);
}

#[rustfmt::skip]
fn back(p: &mut Brush<impl Fn(Vec2) -> Vec2>) {
    use sidearm::*;
    p.fill(BLACK, [(-8,5),(-8,-5),(-6,-7),(-6,-10),(5,-10),(6,-7),
        (9,-4),(9,5),(6,9),(-3,9)]);
    p.fill(BLUE, [(-7,4),(-7,-4),(-4,-7),(4,-7),(7,-4),(7,5),(5,7),(-3,7)]);
    p.fill(DARK, [(-6,4),(-6,-3),(-3,-4),(6,-4),(6,5),(4,7),(-3,7)]);
    p.fill(BLACK, [(-4,4),(-4,-2),(4,-2),(5,3),(3,5),(-2,5)]);
    p.stroke(SLATE, [(-5,-8),(4,-8),(6,-5)]);
    p.stroke(EDGE, [(-7,-4),(-5,-6)]);
    p.stroke(SLATE, [(-4,-2),(3,-2)]);
    p.stroke(BLUE, [(-3,5),(3,5),(4,4)]);
    p.stroke(0x916250, [(-7,2),(-7,4),(-4,7)]);
    p.dot(-4,-8,LIGHT);
    p.dot(4,-8,LIGHT);
    p.dot(7,-3,EDGE);
}
