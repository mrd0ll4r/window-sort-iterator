//! An iterator adapter that sorts items within a sliding window.
//!
//! This applies a sliding window over the iterator, sorts items within that window, and yields them
//! in order within that window.
//!
//! The implementation uses a [`binary_heap_plus::BinaryHeap`] to support custom compare and key.
//!
//! This is useful in situations where you, e.g., have an of items which are mostly sorted which is
//! possibly large, so you don't want to keep it in memory to be sorted.
//! If you can define some reasonable bounds on the "scrambledness" of the iterator, you can then
//! un-scramble it with this.
//!
//! Internally, the algorithm tries to keep the heap filled as long as the underlying iterator
//! produces items.
//! When the heap is filled or the underlying iterator does not yield anymore items, the next item
//! is popped off the heap.
//!
//! # Examples
//!
//! Basic usage: Adapt an iterator to be sorted.
//! ```
//! use window_sort_iterator::WindowSortIterExt;
//!
//! let a = &[4, 2, 3, 1];
//! let mut it = a.iter().cloned().window_sort(2);
//! assert_eq!(Some(4), it.next());
//! assert_eq!(Some(3), it.next());
//! assert_eq!(Some(2), it.next());
//! assert_eq!(Some(1), it.next());
//! assert_eq!(None, it.next());
//! ```
//!
//! Reverse, to use a min-heap:
//! ```
//! use window_sort_iterator::window_sort_min;
//!
//! let a = &[1, 4, 2, 3];
//! let mut it = window_sort_min(a.iter().cloned(), 2);
//! assert_eq!(Some(1), it.next());
//! assert_eq!(Some(2), it.next());
//! assert_eq!(Some(3), it.next());
//! assert_eq!(Some(4), it.next());
//! assert_eq!(None, it.next())
//! ```
//!
//! Alternatively, you can use a custom comparator [`window_sort_by()`] and [`window_sort_by_key()`].

// FIXME: support no_std after binary_heap_plus no_std supported
use binary_heap_plus::BinaryHeap;

/// An iterator adapter that sorts items within a sliding window.
///
/// See the crate-level documentation for more info.
pub struct WindowSort<I, C = binary_heap_plus::MaxComparator>
where
    I: Iterator,
{
    orig: I,
    window_size: usize,
    heap: BinaryHeap<I::Item, C>,
}

pub type WindowSortMin<I> = WindowSort<I, binary_heap_plus::MinComparator>;
pub type WindowSortBy<I, F> = WindowSort<I, binary_heap_plus::FnComparator<F>>;
pub type WindowSortByKey<I, F> = WindowSort<I, binary_heap_plus::KeyComparator<F>>;

// Because binary_heap_plus no public Compare trait
macro_rules! impl_iterator {
    (impl<$($g:ident),+> for $ty:ty where $($where:tt)*) => {
        impl<$($g),+> Iterator for $ty
        where
            I: Iterator,
            $($where)*
        {
            type Item = I::Item;

            #[inline]
            fn next(&mut self) -> Option<Self::Item> {
                // Do we need to fill up the heap?
                while self.heap.len() < self.window_size {
                    // Are there still items to be read from the underlying iterator?
                    if let Some(item) = self.orig.next() {
                        // If yes: push onto the heap.
                        self.heap.push(item);
                    } else {
                        // If not: break from filling the heap, pop highest item.
                        break;
                    }
                }

                // Pop highest item off the heap.
                // If the heap is empty this will return None.
                self.heap.pop()
            }

            #[inline]
            fn size_hint(&self) -> (usize, Option<usize>) {
                let heap_items = self.heap.len();
                match self.orig.size_hint() {
                    (lower, Some(upper)) => (
                        lower.saturating_add(heap_items),
                        upper.checked_add(heap_items),
                    ),
                    (lower, None) => (lower.saturating_add(heap_items), None),
                }
            }
        }

        impl<$($g),+> ExactSizeIterator for $ty
        where
            I: ExactSizeIterator,
            $($where)*
        {
        }

        impl<$($g),+> core::iter::FusedIterator for $ty
        where
            I: core::iter::FusedIterator,
            $($where)*
        {
        }

    };
}

impl_iterator! {
    impl<I> for WindowSort<I>
    where
        I::Item: Ord,
}

impl_iterator! {
    impl<I> for WindowSortMin<I>
    where
        I::Item: Ord,
}

impl_iterator! {
    impl<I, F> for WindowSortBy<I, F>
    where
        F: Fn(&I::Item, &I::Item) -> core::cmp::Ordering,
}

impl_iterator! {
    impl<I, F, B> for WindowSortByKey<I, F>
    where
        F: Fn(&I::Item) -> B,
        B: Ord,
}

/// Sorts the underlying iterator within a sliding window.
///
/// See the crate-level documentation for more info.
pub fn window_sort<I>(xs: I, window_size: usize) -> WindowSort<I>
where
    I: Iterator,
    I::Item: Ord,
{
    WindowSort {
        orig: xs,
        window_size,
        heap: BinaryHeap::new(),
    }
}

/// Sorts the underlying iterator within a sliding window.
///
/// Unlike [`window_sort()`], this uses ascending order.
///
/// See the crate-level documentation for more info.
pub fn window_sort_min<I>(xs: I, window_size: usize) -> WindowSortMin<I>
where
    I: Iterator,
    I::Item: Ord,
{
    WindowSortMin {
        orig: xs,
        window_size,
        heap: BinaryHeap::new_min(),
    }
}

/// Sorts the underlying iterator within a sliding window.
///
/// Instead of using `Ord::cmp`, this function uses the given `compare`
/// function to determine whether two elements are to be considered in sorted order.
///
/// See the crate-level documentation for more info.
pub fn window_sort_by<I, F>(xs: I, window_size: usize, compare: F) -> WindowSortBy<I, F>
where
    I: Iterator,
    F: Fn(&I::Item, &I::Item) -> core::cmp::Ordering,
{
    WindowSortBy {
        orig: xs,
        window_size,
        heap: BinaryHeap::new_by(compare),
    }
}

/// Sorts the underlying iterator within a sliding window.
///
/// See the crate-level documentation for more info.
pub fn window_sort_by_key<I, B, F>(xs: I, window_size: usize, f: F) -> WindowSortByKey<I, F>
where
    I: Iterator,
    F: Fn(&I::Item) -> B,
    B: Ord,
{
    WindowSortByKey {
        orig: xs,
        window_size,
        heap: BinaryHeap::new_by_key(f),
    }
}

/// Trait that extends iterators with functionality to sort items within a sliding window.
///
/// See the crate-level documentation for more info.
pub trait WindowSortIterExt: Iterator + Sized {
    /// Sorts the underlying iterator within a sliding window.
    ///
    /// See the crate-level documentation for more info.
    fn window_sort(self, window_size: usize) -> WindowSort<Self>
    where
        Self::Item: Ord,
    {
        window_sort(self, window_size)
    }

    /// Sorts the underlying iterator within a sliding window.
    ///
    /// Unlike [`window_sort()`], this uses ascending order.
    ///
    /// See the crate-level documentation for more info.
    fn window_sort_min(self, window_size: usize) -> WindowSortMin<Self>
    where
        Self::Item: Ord,
    {
        window_sort_min(self, window_size)
    }

    /// Sorts the underlying iterator within a sliding window.
    ///
    /// Instead of using `Ord::cmp`, this function uses the given `compare`
    /// function to determine whether two elements are to be considered in sorted order.
    ///
    /// See the crate-level documentation for more info.
    fn window_sort_by<F>(self, window_size: usize, compare: F) -> WindowSortBy<Self, F>
    where
        F: Fn(&Self::Item, &Self::Item) -> core::cmp::Ordering,
    {
        window_sort_by(self, window_size, compare)
    }

    /// Sorts the underlying iterator within a sliding window.
    ///
    /// See the crate-level documentation for more info.
    fn window_sort_by_key<B, F>(self, window_size: usize, f: F) -> WindowSortByKey<Self, F>
    where
        F: Fn(&Self::Item) -> B,
        B: Ord,
    {
        window_sort_by_key(self, window_size, f)
    }
}

impl<I: Iterator> WindowSortIterExt for I {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_sort_i32_fn() {
        let a = &[3_i32, 4, 2, 1];
        let mut it = window_sort(a.iter().cloned(), 2);
        assert_eq!(Some(4), it.next());
        assert_eq!(Some(3), it.next());
        assert_eq!(Some(2), it.next());
        assert_eq!(Some(1), it.next());
        assert_eq!(None, it.next());
    }

    #[test]
    fn should_sort_i32_method() {
        let a = &[3_i32, 4, 2, 1];
        let mut it = a.iter().cloned().window_sort(2);
        assert_eq!(Some(4), it.next());
        assert_eq!(Some(3), it.next());
        assert_eq!(Some(2), it.next());
        assert_eq!(Some(1), it.next());
        assert_eq!(None, it.next());
    }

    #[test]
    fn should_sort_window_only() {
        let a = &[4_i32, 2, 1, 3];
        let mut it = window_sort(a.iter().cloned(), 2);
        assert_eq!(Some(4), it.next());
        assert_eq!(Some(2), it.next());
        assert_eq!(Some(3), it.next());
        assert_eq!(Some(1), it.next());
        assert_eq!(None, it.next());
    }

    #[test]
    fn small_underlying_iterator() {
        let a = &[2_i32, 3, 4, 1];
        let mut it = window_sort(a.iter().cloned(), 10);
        assert_eq!(Some(4), it.next());
        assert_eq!(Some(3), it.next());
        assert_eq!(Some(2), it.next());
        assert_eq!(Some(1), it.next());
        assert_eq!(None, it.next());
    }

    #[test]
    fn by_compare() {
        let a = &[2_i32, 3, 4, 1];
        let mut it = window_sort_by(a.iter().cloned(), 10, |a, b| b.cmp(a));
        assert_eq!(Some(1), it.next());
        assert_eq!(Some(2), it.next());
        assert_eq!(Some(3), it.next());
        assert_eq!(Some(4), it.next());
        assert_eq!(None, it.next());
    }

    #[test]
    fn by_key() {
        let a = &[2_i32, 3, 4, 1];
        let mut it = window_sort_by_key(a.iter().cloned(), 10, |it| -it);
        assert_eq!(Some(1), it.next());
        assert_eq!(Some(2), it.next());
        assert_eq!(Some(3), it.next());
        assert_eq!(Some(4), it.next());
        assert_eq!(None, it.next());
    }

    #[test]
    fn by_key_method() {
        let a = &[2_i32, 3, 4, 1];
        let mut it = a.iter().cloned().window_sort_by_key(10, |it| -it);
        assert_eq!(Some(1), it.next());
        assert_eq!(Some(2), it.next());
        assert_eq!(Some(3), it.next());
        assert_eq!(Some(4), it.next());
        assert_eq!(None, it.next());
    }

    #[test]
    fn exact_size_hint() {
        let a = &[4_i32, 2, 1, 3];
        let mut it = window_sort(a.iter().cloned(), 2);

        assert_eq!(it.len(), 4);
        assert_eq!(Some(4), it.next());

        assert_eq!(it.len(), 3);
        assert_eq!(Some(2), it.next());

        assert_eq!(it.len(), 2);
        assert_eq!(Some(3), it.next());

        assert_eq!(it.len(), 1);
        assert_eq!(Some(1), it.next());

        assert_eq!(it.len(), 0);
        assert_eq!(None, it.next());

        assert_eq!(it.len(), 0);
    }
}
