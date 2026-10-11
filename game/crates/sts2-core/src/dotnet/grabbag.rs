//! Port of `MegaCrit.Sts2.Core.Helpers.GrabBag<T>`.
use super::Rng;

#[derive(Clone, Debug, Default)]
pub struct GrabBag<T> {
    entries: Vec<(T, f64)>,
    total_weight: f64,
}

impl<T: Clone> GrabBag<T> {
    pub fn new() -> Self {
        GrabBag { entries: Vec::new(), total_weight: 0.0 }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn any(&self) -> bool {
        !self.entries.is_empty()
    }

    pub fn add(&mut self, element: T, weight: f64) {
        self.entries.push((element, weight));
        self.total_weight += weight;
    }

    pub fn grab(&self, rng: &mut Rng, predicate: Option<&dyn Fn(&T) -> bool>) -> Option<T> {
        self.grab_index(rng, predicate).map(|i| self.entries[i].0.clone())
    }

    pub fn grab_and_remove(&mut self, rng: &mut Rng, predicate: Option<&dyn Fn(&T) -> bool>) -> Option<T> {
        let i = self.grab_index(rng, predicate)?;
        let item = self.entries[i].0.clone();
        self.total_weight -= self.entries[i].1;
        self.entries.remove(i);
        Some(item)
    }

    fn grab_index(&self, rng: &mut Rng, predicate: Option<&dyn Fn(&T) -> bool>) -> Option<usize> {
        if let Some(p) = predicate {
            if !self.entries.iter().any(|e| p(&e.0)) {
                return None;
            }
        }
        loop {
            let idx = self.grab_index_raw(rng);
            match (predicate, idx) {
                (Some(p), Some(i)) if !p(&self.entries[i].0) => continue,
                _ => return idx,
            }
        }
    }

    fn grab_index_raw(&self, rng: &mut Rng) -> Option<usize> {
        let num = rng.next_double() * self.total_weight;
        let mut acc = 0.0;
        for (i, e) in self.entries.iter().enumerate() {
            acc += e.1;
            if num < acc {
                return Some(i);
            }
        }
        None
    }
}
