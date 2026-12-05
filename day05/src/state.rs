use crate::syn::Cmd;

#[derive(Clone)]
pub struct State {
  display: Vec<u64>,
}

impl State {
  pub fn new() -> Self { Self { display: vec![0] } }

  pub fn eval(&mut self, cmd: &Cmd) {
    match cmd {
      Cmd::Put(d) => self.put(*d),
      Cmd::Mul(d) => self.replace(self.get() * *d),
      Cmd::Div(d) => self.replace(self.get() / *d),
      Cmd::Rpl(a, b) => {
        for d in self.display.iter_mut() {
          if *d == *a {
            *d = *b;
          }
        }
        // Drop leading zeros a replace to 0 can leave behind.
        self.replace(self.get());
      }
      Cmd::Oct => self.replace(to_oct(self.get())),
      Cmd::Bksp => {
        self.display.pop();
        if self.display.is_empty() {
          self.display.push(0);
        }
      }
    }
  }

  pub fn get(&self) -> u64 { self.display.iter().fold(0, |r, &d| r * 10 + d) }

  fn put(&mut self, mut d: u64) {
    if d > 9999 {
      return;
    }

    if self.is_zero() {
      self.display.clear();
    }

    let mut new = Vec::with_capacity(4);

    loop {
      new.push(d % 10);
      d /= 10;

      if d == 0 {
        break;
      }
    }
    if new.len() + self.display.len() > 4 {
      return;
    }
    new.reverse();
    self.display.append(&mut new);
  }

  fn replace(&mut self, d: u64) {
    if d > 9999 {
      return;
    }
    self.display.clear();
    self.put(d);
  }

  #[inline]
  fn is_zero(&self) -> bool { self.display == vec![0] }
}

fn to_oct(mut n: u64) -> u64 {
  let mut result = 0;
  let mut factor = 1;

  while n != 0 {
    result += (n % 8) * factor;
    n /= 8;
    if n != 0 {
      factor *= 10;
    }
  }

  result
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn replace_to_zero_drops_leading_zeros() {
    let mut state = State::new();
    for cmd in [Cmd::Put(1), Cmd::Put(1), Cmd::Rpl(1, 0), Cmd::Rpl(0, 8)] {
      state.eval(&cmd);
    }
    assert_eq!(state.get(), 8);
  }

  #[test]
  fn test_overflow() {
    let mut state = State::new();
    state.put(4096);
    state.eval(&Cmd::Mul(2));
    assert_eq!(state.get(), 8192);
    state.eval(&Cmd::Mul(2));
    assert_eq!(state.get(), 8192);

    for i in 0..9 {
      state.eval(&Cmd::Put(i));
      assert_eq!(state.get(), 8192);
    }

    state.eval(&Cmd::Oct);
    assert_eq!(state.get(), 8192);
  }
}
