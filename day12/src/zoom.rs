use std::collections::HashMap;

use crate::{
  map::Map,
  node::{BLOCKED, Node},
};

#[derive(Debug)]
pub struct Zoom {
  nodes: HashMap<char, Node>,
}

impl Zoom {
  pub fn new(pictures: &HashMap<char, Map>) -> Self {
    let cells = HashMap::from([('.', Node::new_space()), ('#', Node::new_wall())]);
    Self {
      nodes: wrap_all(pictures, &cells),
    }
  }

  pub fn zoom(&mut self, templates: &HashMap<char, Map>) {
    self.nodes = wrap_all(templates, &self.nodes);
  }

  pub fn result(&self) -> Option<u64> {
    let cells = self.nodes[&'T'].west_east;
    (cells != BLOCKED).then(|| cells - 1)
  }
}

fn wrap_all(maps: &HashMap<char, Map>, zoom: &HashMap<char, Node>) -> HashMap<char, Node> {
  maps.iter().map(|(&name, map)| (name, map.wrap(zoom))).collect()
}

#[cfg(test)]
mod tests {
  use super::*;

  const OPEN: &str = "...\n...\n...";
  const SOLID: &str = "###\n###\n###";

  fn maps(rooms: &[(char, &str)]) -> HashMap<char, Map> {
    rooms.iter().map(|&(name, rows)| (name, Map::new(rows))).collect()
  }

  #[test]
  fn starts_from_the_pictures() {
    let zoom = Zoom::new(&maps(&[('T', OPEN), ('a', SOLID)]));

    assert_eq!(zoom.nodes[&'a'], Node::new_wall());
    assert_eq!(zoom.result(), Some(2));
  }

  #[test]
  fn zoom_reads_only_the_previous_level() {
    let mut zoom = Zoom::new(&maps(&[('T', OPEN), ('a', SOLID)]));

    zoom.zoom(&maps(&[('T', "aaa\naaa\naaa"), ('a', "TTT\nTTT\nTTT")]));

    assert_eq!(zoom.nodes[&'T'], Node::new_wall());
    assert_eq!(zoom.nodes[&'a'].west_east, 9);
  }

  #[test]
  fn result_is_none_when_west_cannot_reach_east() {
    assert_eq!(Zoom::new(&maps(&[('T', SOLID)])).result(), None);
  }
}
