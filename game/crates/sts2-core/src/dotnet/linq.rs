//! LINQ behaviours with observable ordering or numeric effects.

/// `Enumerable.Sum(IEnumerable<float>)` / `Sum(Func<T, float>)`: accumulates in `double`, returns `(float)sum`.
pub fn sum_f32(it: impl Iterator<Item = f32>) -> f32 {
    let mut acc = 0f64;
    for v in it {
        acc += v as f64;
    }
    acc as f32
}

/// `Distinct()`: first occurrence order.
pub fn distinct<T: PartialEq + Clone>(items: &[T]) -> Vec<T> {
    let mut out: Vec<T> = Vec::with_capacity(items.len());
    for it in items {
        if !out.contains(it) {
            out.push(it.clone());
        }
    }
    out
}

/// `first.Except(second)`: distinct elements of `first` not in `second`, first-occurrence order.
pub fn except<T: PartialEq + Clone>(first: &[T], second: &[T]) -> Vec<T> {
    let mut out: Vec<T> = Vec::new();
    for it in first {
        if !second.contains(it) && !out.contains(it) {
            out.push(it.clone());
        }
    }
    out
}
