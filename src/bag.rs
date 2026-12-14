//! A spatial inventory. Moving an object is a tentative transaction until drop.
use bevy::prelude::*;

pub const COLS: i32 = 5;
pub const ROWS: i32 = 3;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Item {
    Sidearm,
    Tonic,
    Film,
    Tank,
    Strip,
}

impl Item {
    pub fn title(self) -> &'static str {
        match self {
            Self::Sidearm => "FBI sidearm",
            Self::Tonic => "Bitter tonic",
            Self::Film => "Exposed film",
            Self::Tank => "Developing tank",
            Self::Strip => "Mara’s negatives",
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            Self::Sidearm => {
                "Standard issue. Hold right mouse to aim over your shoulder. Left click or Space fires in either view."
            }
            Self::Tonic => "One dose. Restores two points of health, up to three.",
            Self::Film => {
                "Mara’s camera holds four exposures. Join this roll with Luz’s developing tank from apartment 3A."
            }
            Self::Tank => {
                "A lightproof tank from Luz in 3A. Combine with the film in Mara’s camera, apartment 2A."
            }
            Self::Strip => {
                "Four images taken two minutes apart. Inspect them on the lightbox in the darkroom in 3A."
            }
        }
    }
    fn shape(self) -> IVec2 {
        match self {
            Self::Sidearm => ivec2(3, 2),
            Self::Tonic => ivec2(1, 2),
            Self::Film | Self::Tank => IVec2::ONE,
            Self::Strip => ivec2(2, 1),
        }
    }
    pub fn component(self) -> bool {
        matches!(self, Self::Film | Self::Tank)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slot {
    pub item: Item,
    pub at: IVec2,
    pub turned: bool,
}
impl Slot {
    pub fn shape(self) -> IVec2 {
        let s = self.item.shape();
        if self.turned { ivec2(s.y, s.x) } else { s }
    }
    pub fn contains(self, p: IVec2) -> bool {
        p.cmpge(self.at).all() && p.cmplt(self.at + self.shape()).all()
    }
    pub fn overlaps(self, other: Self) -> bool {
        self.at.cmplt(other.at + other.shape()).all()
            && other.at.cmplt(self.at + self.shape()).all()
    }
}
#[derive(Debug, Clone)]
pub struct Bag {
    pub slots: Vec<Slot>,
    pub cell: IVec2,
    pub held: Option<Slot>,
}
impl Default for Bag {
    fn default() -> Self {
        let mut b = Self {
            slots: vec![],
            cell: IVec2::ZERO,
            held: None,
        };
        b.add(Item::Sidearm);
        b.slots.push(Slot {
            item: Item::Tonic,
            at: ivec2(4, 0),
            turned: false,
        });
        b
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    Picked,
    Placed,
    Combined,
    Blocked,
    Nothing,
}
impl Bag {
    pub fn has(&self, item: Item) -> bool {
        self.slots.iter().any(|s| s.item == item)
    }
    pub fn at(&self, cell: IVec2) -> Option<Slot> {
        self.slots.iter().copied().find(|s| s.contains(cell))
    }
    pub fn selected(&self) -> Option<Slot> {
        self.held.or_else(|| self.at(self.cell))
    }
    pub fn used(&self) -> i32 {
        self.slots.iter().map(|s| s.shape().x * s.shape().y).sum()
    }
    pub fn fits(&self, s: Slot) -> bool {
        s.at.cmpge(IVec2::ZERO).all()
            && (s.at + s.shape()).cmple(ivec2(COLS, ROWS)).all()
            && self
                .slots
                .iter()
                .all(|other| other.item == s.item || !s.overlaps(*other))
    }
    pub fn remove(&mut self, item: Item) {
        if self.held.is_some_and(|s| s.item == item) {
            self.held = None;
        }
        self.slots.retain(|s| s.item != item);
    }
    pub fn add(&mut self, item: Item) -> bool {
        if self.has(item) {
            return false;
        }
        for turned in [false, true] {
            for y in 0..ROWS {
                for x in 0..COLS {
                    let s = Slot {
                        item,
                        at: ivec2(x, y),
                        turned,
                    };
                    if self.fits(s) {
                        self.slots.push(s);
                        self.cell = s.at;
                        return true;
                    }
                }
            }
        }
        false
    }
    pub fn select(&mut self, item: Item) {
        if let Some(s) = self.slots.iter().find(|s| s.item == item) {
            self.cell = s.at;
        }
    }
    pub fn point(&mut self, p: IVec2) {
        let extent = self.held.map_or(IVec2::ONE, Slot::shape);
        self.cell = p.clamp(IVec2::ZERO, ivec2(COLS, ROWS) - extent);
        if let Some(s) = &mut self.held {
            s.at = self.cell
        }
    }
    pub fn rotate(&mut self) {
        if let Some(mut s) = self.selected() {
            if s.shape().x == s.shape().y {
                return;
            }
            s.turned = !s.turned;
            self.held = Some(s);
            self.point(s.at);
        }
    }
    pub fn cancel(&mut self) {
        if let Some(s) = self.held.take() {
            self.select(s.item);
        }
    }
    pub fn join(&mut self) -> Change {
        if !self.has(Item::Film) || !self.has(Item::Tank) {
            return Change::Nothing;
        }
        let mut next = self.clone();
        next.held = None;
        next.remove(Item::Film);
        next.remove(Item::Tank);
        if !next.add(Item::Strip) {
            // A fragmented grid should never strand a case item. Repack the
            // two permanent items only when no adjacent pair of cells fits.
            next = Self::default();
            if !self.has(Item::Tonic) {
                next.remove(Item::Tonic);
            }
            assert!(next.add(Item::Strip));
        }
        *self = next;
        Change::Combined
    }
    pub fn toggle(&mut self) -> Change {
        let Some(mut moving) = self.held else {
            if let Some(s) = self.at(self.cell) {
                self.cell = s.at;
                self.held = Some(s);
                return Change::Picked;
            }
            return Change::Nothing;
        };
        moving.at = self.cell;
        if moving.item.component()
            && self
                .at(self.cell)
                .is_some_and(|s| s.item.component() && s.item != moving.item)
        {
            return self.join();
        }
        if !self.fits(moving) {
            return Change::Blocked;
        }
        let Some(old) = self.slots.iter_mut().find(|s| s.item == moving.item) else {
            return Change::Nothing;
        };
        *old = moving;
        self.held = None;
        Change::Placed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn placement_is_atomic_and_supports_rotation() {
        let mut b = Bag::default();
        let before = b.slots.clone();
        assert_eq!(b.used(), 8);
        b.toggle();
        b.point(ivec2(2, 0));
        assert_eq!(b.toggle(), Change::Blocked);
        assert_eq!(before, b.slots);
        b.cancel();
        assert_eq!(b.cell, IVec2::ZERO);
        b.rotate();
        b.point(ivec2(1, 2));
        assert_eq!(b.cell, ivec2(1, 0));
        assert_eq!(b.toggle(), Change::Placed);
        assert_eq!(b.at(ivec2(2, 2)).unwrap().item, Item::Sidearm);
        assert!(b.at(IVec2::ZERO).is_none());
        assert!(b.slots.iter().all(|s| b.fits(*s)));
    }
    #[test]
    fn developing_the_film_in_either_order_yields_one_strip() {
        for item in [Item::Film, Item::Tank] {
            let mut b = Bag::default();
            assert!(b.add(item));
            assert!(!b.add(item));
            assert_eq!(b.join(), Change::Nothing);
            assert!(b.add(if item == Item::Film {
                Item::Tank
            } else {
                Item::Film
            }));
            b.toggle();
            b.select(item);
            b.point(b.cell);
            assert_eq!(b.toggle(), Change::Combined);
            assert!(b.has(Item::Strip));
            assert!(!b.has(Item::Tank) && !b.has(Item::Film));
            assert!(b.held.is_none());
            assert_eq!(b.join(), Change::Nothing);
        }
    }
}
