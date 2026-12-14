//! Ground-plane collisions for the 3D sets. Walking uses expanded footprints
//! for the two actors. The eye-level line uses the narrower visible props.
use crate::{building::*, game::Game};
use bevy::prelude::{Vec2, vec2};

#[derive(Copy, Clone)]
enum Obstacle {
    Rect(Vec2, Vec2),
    Circle(Vec2, f32),
}
use Obstacle::{Circle, Rect};

impl Obstacle {
    fn contains(self, point: Vec2) -> bool {
        match self {
            Rect(center, half) => (point - center).abs().cmplt(half).all(),
            Circle(center, radius) => point.distance_squared(center) <= radius * radius,
        }
    }

    fn crosses(self, from: Vec2, to: Vec2) -> bool {
        let delta = to - from;
        if delta.length_squared() < 1e-12 {
            return self.contains(from);
        }
        match self {
            Rect(center, half) => {
                // Separating axes are the two box axes and the normal to the
                // segment. Even a very short crossing of a corner counts.
                let midpoint = (from + to) * 0.5 - center;
                let extent = half + delta.abs() * 0.5;
                midpoint.abs().cmplt(extent).all()
                    && delta.perp_dot(from - center).abs() < delta.perp().abs().dot(half)
            }
            Circle(center, radius) => {
                let u = ((center - from).dot(delta) / delta.length_squared()).clamp(0., 1.);
                (from + u * delta).distance_squared(center) <= radius * radius
            }
        }
    }
}

const LOT: [Obstacle; 2] = [
    Rect(PARKED, vec2(2.74, 1.22)),
    Rect(vec2(-4.8, 1.05), vec2(1.28, 0.76)),
];
// Half extents include an allowance for the walker's coat. The narrower
// eye-level silhouettes below leave space to see across low furniture.
const LOBBY: &[Obstacle] = &[
    Rect(vec2(-3.4, 2.53), vec2(1.53, 0.62)),
    Circle(NELL, 0.58),
    Rect(vec2(-3.42, 0.63), vec2(1.6, 0.60)),
    Rect(vec2(3.38, 0.57), vec2(1.65, 0.57)),
    Rect(vec2(4.44, 4.99), vec2(0.8, 1.38)),
    Circle(vec2(-4.36, 5.85), 0.68),
];
const LANDING: &[Obstacle] = &[
    Circle(vec2(-4.54, 1.16), 0.54),
    Circle(vec2(4.54, 1.16), 0.54),
    Rect(vec2(-4.47, 5.36), vec2(0.71, 1.44)),
    Rect(vec2(4.49, 4.66), vec2(0.73, 1.45)),
];
const CRIME: &[Obstacle] = &[
    Rect(BODY, vec2(1.44, 0.82)),
    Circle(CAMERA, 0.73),
    Rect(vec2(-3.56, 0.72), vec2(1.27, 0.61)),
    Rect(vec2(4.37, 5.38), vec2(0.87, 1.41)),
    Rect(vec2(-3.58, 5.83), vec2(1.58, 1.02)),
    Circle(CRIME_LAMP, 0.57),
];
const STUDIO: &[Obstacle] = &[
    Circle(LUZ, 0.61),
    Rect(vec2(-3.27, 0.72), vec2(1.72, 0.64)),
    Rect(vec2(3.12, 1.00), vec2(1.86, 0.79)),
    Rect(vec2(4.47, 5.35), vec2(0.69, 1.36)),
    Rect(vec2(-4.22, 5.51), vec2(0.89, 1.23)),
];
const PORTER: &[Obstacle] = &[
    Rect(vec2(-3.56, 1.52), vec2(1.44, 1.26)),
    Rect(vec2(3.34, 0.99), vec2(1.69, 0.76)),
    Rect(vec2(4.31, 5.72), vec2(0.87, 1.13)),
    Rect(vec2(-4.39, 5.20), vec2(0.79, 1.24)),
];
const KELLS: &[Obstacle] = &[
    Rect(vec2(-3.28, 1.03), vec2(1.67, 0.79)),
    Rect(vec2(4.06, 1.60), vec2(1.01, 1.34)),
    Rect(vec2(4.25, 5.93), vec2(0.83, 0.94)),
    Rect(vec2(-4.21, 5.47), vec2(0.91, 1.37)),
];
const LAUNDRY: &[Obstacle] = &[
    Rect(vec2(-3.47, 1.08), vec2(1.53, 0.97)),
    Rect(vec2(3.48, 0.95), vec2(1.66, 0.74)),
    Rect(vec2(4.06, 4.92), vec2(1.03, 1.76)),
    Rect(vec2(-3.23, 5.83), vec2(1.77, 1.06)),
];
const SUITE: &[Obstacle] = &[
    Circle(LAMP, 0.53),
    Rect(vec2(-4.07, 0.78), vec2(1.03, 0.7)),
    Rect(vec2(4.01, 0.78), vec2(1.14, 0.72)),
    Rect(vec2(-4.48, 5.32), vec2(0.72, 1.51)),
    Rect(vec2(4.47, 5.07), vec2(0.71, 1.54)),
];
const CABIN: Obstacle = Rect(vec2(PARKED.x + 0.24, PARKED.y), vec2(1.25, 0.84));

impl Game {
    fn obstacles(&self) -> &'static [Obstacle] {
        use Scene::*;
        match self.scene {
            Arrival | Court => &LOT,
            Lobby => LOBBY,
            Crime => CRIME,
            Studio => STUDIO,
            Porter => PORTER,
            Vacant => KELLS,
            Basement => LAUNDRY,
            Suite | Report => SUITE,
            _ => LANDING,
        }
    }
    fn interviewing(&self) -> bool {
        self.scene == Scene::Suite && self.boss.is_none()
    }

    pub fn passable(&self, p: Vec2) -> bool {
        let inside = if self.outdoor() {
            p.x.abs() < 6.75 && p.y > 0.94 && p.y < 7.92
        } else {
            p.x.abs() < 4.88 && p.y > 0.76 && p.y < 6.95
        };
        inside
            && !(self.interviewing() && Circle(VALE, 0.60).contains(p))
            && !self.obstacles().iter().any(|o| o.contains(p))
    }

    pub fn clear_path(&self, from: Vec2, to: Vec2) -> bool {
        !(self.interviewing() && Circle(VALE, 0.60).crosses(from, to))
            && !self.obstacles().iter().any(|o| o.crosses(from, to))
    }

    pub fn line_of_sight(&self, target: Vec2) -> bool {
        match self.scene {
            Scene::Arrival | Scene::Court => !CABIN.crosses(self.player, target),
            Scene::Lobby => !Circle(NELL, 0.30).crosses(self.player, target),
            Scene::Basement => {
                !Rect(vec2(4.06, 4.92), vec2(0.75, 1.49)).crosses(self.player, target)
            }
            Scene::Suite => !Circle(LAMP, 0.14).crosses(self.player, target),
            _ => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Scene;

    #[test]
    fn every_prompt_can_be_reached_on_foot_from_the_entrance() {
        use bevy::prelude::IVec2;
        use std::collections::{HashSet, VecDeque};
        for scene in PLAYABLE {
            let mut g = Game::default();
            g.scene = scene;
            let start = match scene {
                Scene::Court => EXIT,
                Scene::Second | Scene::Third | Scene::Fourth | Scene::Basement => {
                    LIFT + vec2(0., 1.62)
                }
                _ => ENTRY,
            };
            let mut queue = VecDeque::from([IVec2::ZERO]);
            let mut seen = HashSet::from([IVec2::ZERO]);
            let mut prompts = Vec::new();
            let world = |grid: IVec2| start + grid.as_vec2() * 0.125;
            while let Some(grid) = queue.pop_front() {
                let p = world(grid);
                assert!(g.passable(p), "{scene:?} {p:?}");
                g.player = p;
                if let Some(spot) = g.nearby()
                    && !prompts.contains(&spot)
                {
                    g.aiming = false;
                    assert_eq!(g.visible_spot(), Some(spot));
                    g.facing = (spot.at() - p).normalize_or(Vec2::Y);
                    g.aiming = true;
                    assert_eq!(g.visible_spot(), Some(spot));
                    prompts.push(spot);
                }
                for d in [IVec2::X, -IVec2::X, IVec2::Y, -IVec2::Y] {
                    let to = grid + d;
                    let q = world(to);
                    if !seen.contains(&to) && g.passable(q) && g.clear_path(p, q) {
                        queue.push_back(to);
                        seen.insert(to);
                    }
                }
            }
            for spot in scene.spots() {
                assert!(prompts.contains(spot), "Inaccessible {spot:?} in {scene:?}");
            }
            if let Some((_, spawn)) = scene.zombie() {
                assert!(seen.iter().any(|p| world(*p).distance(spawn) < 0.1));
            }
        }
    }

    #[test]
    fn thin_crossings_and_shoulder_clearance_match_the_models() {
        let mut g = Game::default();
        g.scene = Scene::Court;
        let from = vec2(-4.351629, 3.866608);
        let to = vec2(-5.3, 4.87);
        assert!(g.passable(from) && g.passable(to));
        assert!(!g.clear_path(from, to) && !g.clear_path(to, from));
        g.player = PARKED + vec2(0., 1.50);
        let behind = PARKED - vec2(0., 1.50);
        assert!(!g.line_of_sight(behind));
        g.player.x += 2.14;
        assert!(!g.clear_path(g.player, behind + vec2(2.14, 0.)));
        assert!(g.line_of_sight(behind + vec2(2.14, 0.)));
        g.scene = Scene::Lobby;
        g.player = NELL - Vec2::X;
        assert!(!g.line_of_sight(NELL + Vec2::X));
    }
}
