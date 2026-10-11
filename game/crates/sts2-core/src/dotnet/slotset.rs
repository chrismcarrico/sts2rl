//! Enumeration-order emulation of .NET `HashSet<T>` / `Dictionary<K,V>`.
//!
//! Both store entries in a slot array: new entries append, removed slots go on a LIFO
//! free list and are reused before appending. Enumeration walks slots in index order,
//! skipping free ones. Hash values never affect enumeration order.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SlotSet<T> {
    slots: Vec<Option<T>>,
    free: Vec<u32>,
    /// Bucket-array length of the emulated .NET collection (only affects `copy_of`).
    cap: u32,
}

const PRIMES: [u32; 30] = [
    3, 7, 11, 17, 23, 29, 37, 47, 59, 71, 89, 107, 131, 163, 197, 239, 293, 353, 431, 521, 631, 761, 919, 1103, 1327,
    1597, 1931, 2333, 2801, 3371,
];

fn get_prime(min: u32) -> u32 {
    *PRIMES.iter().find(|p| **p >= min).expect("SlotSet too large")
}

impl<T> Default for SlotSet<T> {
    fn default() -> Self {
        SlotSet { slots: Vec::new(), free: Vec::new(), cap: 0 }
    }
}

impl<T: PartialEq> SlotSet<T> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.slots.len() - self.free.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn contains(&self, item: &T) -> bool {
        self.slots.iter().any(|s| s.as_ref() == Some(item))
    }

    /// Returns true if the item was added (was not already present).
    pub fn insert(&mut self, item: T) -> bool {
        if self.contains(&item) {
            return false;
        }
        if let Some(i) = self.free.pop() {
            self.slots[i as usize] = Some(item);
        } else {
            if self.cap == 0 {
                self.cap = get_prime(0);
            } else if self.slots.len() as u32 == self.cap {
                self.cap = get_prime(self.cap * 2);
            }
            self.slots.push(Some(item));
        }
        true
    }

    pub fn remove(&mut self, item: &T) -> bool {
        match self.slots.iter().position(|s| s.as_ref() == Some(item)) {
            Some(i) => {
                self.slots[i] = None;
                self.free.push(i as u32);
                true
            }
            None => false,
        }
    }

    /// `Clear()` resets the slot array and free list.
    pub fn clear(&mut self) {
        self.slots.clear();
        self.free.clear();
    }

    /// `new HashSet<T>(otherHashSet)`: an exact structural copy (free list included) unless the
    /// source is sparse enough that .NET rebuilds it compactly.
    pub fn copy_of(&self) -> Self
    where
        T: Clone,
    {
        let count = self.len() as u32;
        if count == 0 {
            return Self::default();
        }
        let threshold = get_prime((count + 1) * 2);
        if threshold >= self.cap {
            self.clone()
        } else {
            SlotSet { slots: self.iter().cloned().map(Some).collect(), free: Vec::new(), cap: get_prime(count) }
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.slots.iter().filter_map(|s| s.as_ref())
    }

    pub fn first(&self) -> Option<&T> {
        self.iter().next()
    }

    pub fn to_vec(&self) -> Vec<T>
    where
        T: Clone,
    {
        self.iter().cloned().collect()
    }
}

impl<T: PartialEq> FromIterator<T> for SlotSet<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut s = SlotSet::new();
        for it in iter {
            s.insert(it);
        }
        s
    }
}
