//! `List<T>.Sort()` / `Array.Sort` introspective sort as implemented by .NET
//! (`ArraySortHelper<T>.IntroSort`). It is not stable, so elements that compare equal
//! but are otherwise distinguishable must be permuted exactly as .NET does.

use std::cmp::Ordering;

const INTROSORT_SIZE_THRESHOLD: usize = 16;

pub fn sort<T: Ord>(keys: &mut [T]) {
    sort_by(keys, |a, b| a.cmp(b));
}

pub fn sort_by<T>(keys: &mut [T], mut cmp: impl FnMut(&T, &T) -> Ordering) {
    if keys.len() > 1 {
        let depth = 2 * (ilog2(keys.len()) + 1);
        intro_sort(keys, depth, &mut cmp);
    }
}

fn ilog2(n: usize) -> u32 {
    usize::BITS - 1 - n.leading_zeros()
}

fn swap_if_greater<T>(keys: &mut [T], i: usize, j: usize, cmp: &mut impl FnMut(&T, &T) -> Ordering) {
    if cmp(&keys[i], &keys[j]) == Ordering::Greater {
        keys.swap(i, j);
    }
}

fn intro_sort<T>(keys: &mut [T], mut depth_limit: u32, cmp: &mut impl FnMut(&T, &T) -> Ordering) {
    let mut partition_size = keys.len();
    while partition_size > 1 {
        if partition_size <= INTROSORT_SIZE_THRESHOLD {
            if partition_size == 2 {
                swap_if_greater(keys, 0, 1, cmp);
                return;
            }
            if partition_size == 3 {
                swap_if_greater(keys, 0, 1, cmp);
                swap_if_greater(keys, 0, 2, cmp);
                swap_if_greater(keys, 1, 2, cmp);
                return;
            }
            insertion_sort(&mut keys[..partition_size], cmp);
            return;
        }
        if depth_limit == 0 {
            heap_sort(&mut keys[..partition_size], cmp);
            return;
        }
        depth_limit -= 1;
        let p = pick_pivot_and_partition(&mut keys[..partition_size], cmp);
        intro_sort(&mut keys[p + 1..partition_size], depth_limit, cmp);
        partition_size = p;
    }
}

fn pick_pivot_and_partition<T>(keys: &mut [T], cmp: &mut impl FnMut(&T, &T) -> Ordering) -> usize {
    let hi = keys.len() - 1;
    let middle = hi >> 1;
    swap_if_greater(keys, 0, middle, cmp);
    swap_if_greater(keys, 0, hi, cmp);
    swap_if_greater(keys, middle, hi, cmp);
    // The pivot is moved to hi-1 and stays there for the whole scan.
    keys.swap(middle, hi - 1);
    let pivot = hi - 1;
    let mut left = 0usize;
    let mut right = hi - 1;
    while left < right {
        loop {
            left += 1;
            if cmp(&keys[left], &keys[pivot]) != Ordering::Less {
                break;
            }
        }
        loop {
            right -= 1;
            if cmp(&keys[pivot], &keys[right]) != Ordering::Less {
                break;
            }
        }
        if left >= right {
            break;
        }
        keys.swap(left, right);
    }
    if left != hi - 1 {
        keys.swap(left, hi - 1);
    }
    left
}

fn insertion_sort<T>(keys: &mut [T], cmp: &mut impl FnMut(&T, &T) -> Ordering) {
    for i in 0..keys.len().saturating_sub(1) {
        // Bubble keys[i+1] down; equivalent to .NET's shift loop for element order.
        let mut j = i + 1;
        while j > 0 && cmp(&keys[j], &keys[j - 1]) == Ordering::Less {
            keys.swap(j, j - 1);
            j -= 1;
        }
    }
}

fn heap_sort<T>(keys: &mut [T], cmp: &mut impl FnMut(&T, &T) -> Ordering) {
    let n = keys.len();
    let mut i = n >> 1;
    while i >= 1 {
        down_heap(keys, i, n, cmp);
        i -= 1;
    }
    let mut i = n;
    while i > 1 {
        keys.swap(0, i - 1);
        down_heap(keys, 1, i - 1, cmp);
        i -= 1;
    }
}

/// 1-based sift-down. .NET holds the sifted element aside and shifts children up;
/// swapping down produces the same final arrangement.
fn down_heap<T>(keys: &mut [T], mut i: usize, n: usize, cmp: &mut impl FnMut(&T, &T) -> Ordering) {
    while i <= n >> 1 {
        let mut child = 2 * i;
        if child < n && cmp(&keys[child - 1], &keys[child]) == Ordering::Less {
            child += 1;
        }
        if cmp(&keys[i - 1], &keys[child - 1]) != Ordering::Less {
            break;
        }
        keys.swap(i - 1, child - 1);
        i = child;
    }
}
