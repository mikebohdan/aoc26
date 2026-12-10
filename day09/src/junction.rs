use State::*;

use crate::printable::Printable;

const DAMAGED_MASK: u8 = gen_mask(Available, Available, Available, Available);
const OBSTRUCTION_MASK: u8 = gen_mask(Disable, Disable, Disable, Disable);
const BELOW_RIGHT_MASK: u8 = gen_mask(Disable, Enable, Disable, Enable);
const BELOW_LEFT_MASK: u8 = gen_mask(Disable, Enable, Enable, Disable);
const ABOVE_RIGHT_MASK: u8 = gen_mask(Enable, Disable, Disable, Enable);
const ABOVE_LEFT_MASK: u8 = gen_mask(Enable, Disable, Enable, Disable);
const VERTICAL_MASK: u8 = gen_mask(Enable, Enable, Disable, Disable);
const HORIZONTAL_MASK: u8 = gen_mask(Disable, Disable, Enable, Enable);

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
  Available = 0b00,
  Disable   = 0b10,
  Enable    = 0b01,
}

impl State {
  #[inline]
  pub const fn from_bits(val: u8) -> Self {
    match val & 0b11 {
      0b00 => Self::Available,
      0b01 => Self::Enable,
      0b10 => Self::Disable,
      _ => unreachable!(),
    }
  }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Dir {
  Up,
  Down,
  Left,
  Right,
}

impl Dir {
  pub const ALL: [Dir; 4] = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];

  #[inline]
  pub const fn opposite(self) -> Self {
    match self {
      Dir::Up => Dir::Down,
      Dir::Down => Dir::Up,
      Dir::Left => Dir::Right,
      Dir::Right => Dir::Left,
    }
  }
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Junction {
  inner: u8,
}

impl Junction {
  pub fn deduce_from_neighbors(&mut self, above: Self, below: Self, left: Self, right: Self) -> bool {
    if !self.is_damaged() {
      return false;
    }

    let sides = [
      below::get(above.inner),
      above::get(below.inner),
      right::get(left.inner),
      left::get(right.inner),
    ];

    let enabled = sides.iter().filter(|&&s| s == Enable).count();
    let disabled = sides.iter().filter(|&&s| s == Disable).count();

    let fill = match (enabled, disabled) {
      (2, _) => Disable,
      (_, 2) => Enable,
      _ => return false,
    };

    let [a, b, l, r] = sides.map(|s| if s == Available { fill } else { s });
    let deduced = gen_mask(a, b, l, r);

    if !Self::is_valid_shape(deduced) || deduced == self.inner {
      return false;
    }

    self.inner = deduced;
    true
  }

  const fn is_valid_shape(mask: u8) -> bool {
    matches!(
      mask,
      VERTICAL_MASK | HORIZONTAL_MASK | BELOW_RIGHT_MASK | BELOW_LEFT_MASK | ABOVE_RIGHT_MASK | ABOVE_LEFT_MASK
    )
  }

  pub fn from_dirs(a: Dir, b: Dir) -> Self {
    debug_assert_ne!(a, b);
    let state = |d| if d == a || d == b { Enable } else { Disable };
    Self {
      inner: gen_mask(state(Dir::Up), state(Dir::Down), state(Dir::Left), state(Dir::Right)),
    }
  }

  #[inline]
  pub fn connects(self, dir: Dir) -> bool {
    let state = match dir {
      Dir::Up => above::get(self.inner),
      Dir::Down => below::get(self.inner),
      Dir::Left => left::get(self.inner),
      Dir::Right => right::get(self.inner),
    };
    state == Enable
  }

  pub fn to_char(self) -> char {
    match self.inner {
      OBSTRUCTION_MASK => '#',
      VERTICAL_MASK => '|',
      HORIZONTAL_MASK => '-',
      BELOW_RIGHT_MASK => 'F',
      BELOW_LEFT_MASK => '7',
      ABOVE_RIGHT_MASK => 'L',
      ABOVE_LEFT_MASK => 'J',
      _ => '.',
    }
  }

  #[inline]
  pub fn is_obstruction(&self) -> bool { self.inner == OBSTRUCTION_MASK }

  #[inline]
  pub fn is_damaged(&self) -> bool { self.inner == DAMAGED_MASK }
}

impl Default for Junction {
  fn default() -> Self {
    Self {
      inner: OBSTRUCTION_MASK,
    }
  }
}

impl Printable for Junction {
  fn print_cost(&self) -> usize {
    match self.inner {
      VERTICAL_MASK => 2,
      HORIZONTAL_MASK => 3,
      BELOW_RIGHT_MASK => 5,
      BELOW_LEFT_MASK => 7,
      ABOVE_RIGHT_MASK => 11,
      ABOVE_LEFT_MASK => 13,
      _ => 0,
    }
  }
}

impl From<u8> for Junction {
  fn from(value: u8) -> Self {
    let inner = match value {
      b'#' => OBSTRUCTION_MASK,
      b'.' => DAMAGED_MASK,
      b'-' => HORIZONTAL_MASK,
      b'|' => VERTICAL_MASK,
      b'F' => BELOW_RIGHT_MASK,
      b'7' => BELOW_LEFT_MASK,
      b'L' => ABOVE_RIGHT_MASK,
      b'J' => ABOVE_LEFT_MASK,
      _ => unreachable!(),
    };

    Self { inner }
  }
}

#[inline]
const fn gen_mask(above: State, below: State, left: State, right: State) -> u8 {
  above::set(above) | below::set(below) | left::set(left) | right::set(right)
}

macro_rules! gen_direction {
    ($($name:ident => $shift:expr),+ $(,)?) => {
        $(
            mod $name {
                use super::State;

                const SHIFT: u8 = $shift;

                #[inline]
                pub(super) const fn set(val: State) -> u8 {
                    (val as u8) << SHIFT
                }

                #[inline]
                pub(super) const fn get(val: u8) -> State {
                    State::from_bits(val >> SHIFT)
                }
            }
        )+
    };
}

gen_direction!(
  left => 6,
  right => 4,
  above => 2,
  below => 0,
);
