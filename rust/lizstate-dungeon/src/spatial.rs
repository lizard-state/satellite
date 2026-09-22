use core::ops::Add;
use core::ops::AddAssign;
use core::ops::Deref;
use core::ops::Sub;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Relative(pub i16, pub i16);

impl Relative {
    fn len(self) -> i16 {
        self.0.abs().max(self.1.abs())
    }
}

impl Add for Relative {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self(self.0 + rhs.0, self.1 + rhs.1)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Absolute(pub i16, pub i16);

impl Absolute {
    fn distance(self, other: Self) -> i16 {
        (self - other).len()
    }
}

impl Add<Relative> for Absolute {
    type Output = Self;

    fn add(self, rhs: Relative) -> Self::Output {
        Self(self.0 + rhs.0, self.1 + rhs.1)
    }
}

impl Sub<Absolute> for Absolute {
    type Output = Relative;

    fn sub(self, rhs: Absolute) -> Self::Output {
        Relative(self.0 - rhs.0, self.1 - rhs.1)
    }
}

impl AddAssign<Relative> for Absolute {
    fn add_assign(&mut self, rhs: Relative) {
        *self = *self + rhs;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
// Exhaustive!
pub enum Step {
    North,
    South,
    East,
    West,
    NorthEast,
    NorthWest,
    SouthEast,
    SouthWest,
}

// TODO: This is probably very gross. Decide on style.
impl Deref for Step {
    type Target = Relative;

    fn deref(&self) -> &Self::Target {
        match self {
            Step::North => &const { Relative(0, -1) },
            Step::South => &const { Relative(0, 1) },
            Step::East => &const { Relative(1, 0) },
            Step::West => &const { Relative(-1, 0) },
            Step::NorthEast => &const { Relative(1, -1) },
            Step::NorthWest => &const { Relative(-1, -1) },
            Step::SouthEast => &const { Relative(1, 1) },
            Step::SouthWest => &const { Relative(-1, 1) },
        }
    }
}

impl From<Step> for Relative {
    fn from(value: Step) -> Self {
        *value
    }
}

impl From<Option<Step>> for Relative {
    fn from(value: Option<Step>) -> Self {
        value.map_or_default(From::from)
    }
}
