use std::collections::{HashMap, HashSet, VecDeque};

use crate::SimpleGraph;

pub type Point = (i64, i64);

const ORIENTATIONS: [[i64; 4]; 8] = [
  [1, 0, 0, 1],
  [-1, 0, 0, 1],
  [1, 0, 0, -1],
  [-1, 0, 0, -1],
  [0, 1, 1, 0],
  [0, -1, 1, 0],
  [0, 1, -1, 0],
  [0, -1, -1, 0],
];

pub fn distances<'a>(graph: &SimpleGraph<'a>, start: &'a str) -> HashMap<&'a str, usize> {
  let mut q = VecDeque::from([start]);
  let mut visited = HashSet::with_capacity(graph.len());
  let mut distances = HashMap::with_capacity(graph.len());

  visited.insert(start);
  distances.insert(start, 0);

  while let Some(node) = q.pop_front() {
    for &next in &graph[node] {
      if visited.insert(next) {
        distances.insert(next, distances[node] + 1);
        q.push_back(next);
      }
    }
  }

  distances
}

pub struct Grid<'a>(HashMap<&'a str, Point>);

impl<'a> Grid<'a> {
  pub fn new(graph: &SimpleGraph<'a>) -> Self {
    let last = graph.len().isqrt() - 1;
    let mut corners = graph.iter().filter(|(_, next)| next.len() == 2).map(|(&id, _)| id);

    let a = corners.next().expect("grid has no corners");
    let from_a = distances(graph, a);
    let b = corners
      .find(|id| from_a[id] == last)
      .expect("grid has no adjacent corner");
    let from_b = distances(graph, b);

    let last = last as i64;
    let positions = from_a
      .into_iter()
      .map(|(id, da)| {
        let (da, db) = (da as i64, from_b[id] as i64);
        (id, ((da - db + last) / 2, (da + db - last) / 2))
      })
      .collect();

    Self(positions)
  }

  pub fn locate(&self, anchors: &[(&str, Point); 3], target: &str) -> Point {
    let (origin_id, origin) = anchors[0];
    let (ou, ov) = self.0[origin_id];

    let place = |[a, b, c, d]: [i64; 4], id: &str| {
      let (u, v) = self.0[id];
      let (du, dv) = (u - ou, v - ov);
      (origin.0 + a * du + b * dv, origin.1 + c * du + d * dv)
    };

    let orientation = ORIENTATIONS
      .into_iter()
      .find(|&m| anchors.iter().all(|&(id, point)| place(m, id) == point))
      .expect("anchors do not fit the grid");

    place(orientation, target)
  }
}
