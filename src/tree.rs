use std::cmp::min;

pub struct DHeap<T, const N: usize = 2> {
    data: Vec<T>,
}

impl<T> Default for DHeap<T> {
    fn default() -> Self {
        Self {
            data: Default::default(),
        }
    }
}

impl<T: Ord, const D: usize> DHeap<T, D> {
    pub fn new() -> Self {
        Self {
            data: Default::default(),
        }
    }

    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            data: Vec::<T>::with_capacity(capacity),
        }
    }

    pub fn peek(&self) -> Option<&T> {
        self.data.first()
    }

    pub fn top(&mut self) -> Option<T> {
        if self.data.is_empty() {
            return None;
        }

        if self.data.len() == 1 {
            return self.data.pop();
        }

        let res = self.data.swap_remove(0);

        if self.data.len() > 1 {
            self.push_down(0);
        }

        Some(res)
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    pub fn push(&mut self, value: T) {
        self.data.push(value);

        self.bubble_up(self.data.len() - 1);
    }

    fn parent_index(index: usize) -> usize {
        const {
            assert!(D >= 2);
        };

        (index - 1) / D
    }

    fn first_leaf_index(len: usize) -> usize {
        const {
            assert!(D >= 2);
        };

        (len - 2) / D + 1
    }

    fn bubble_up(&mut self, mut index: usize) {
        while index > 0 {
            let parent_index = Self::parent_index(index);

            if self.data.get(index) < self.data.get(parent_index) {
                // todo: optimize by replacing swap
                self.data.swap(index, parent_index);

                index = parent_index;

                continue;
            }

            break;
        }
    }

    fn push_down(&mut self, mut index: usize) {
        while index < Self::first_leaf_index(self.data.len()) {
            let len = self.data.len();
            let from_index = D * index + 1;

            let Some((mut child_index, child_value)) = self.data
                [from_index..min(from_index + D, len)]
                .iter()
                .enumerate()
                .min_by_key(|x| x.1)
            else {
                panic!(
                    "the while condigition must not iterate over leaves. len={} index={}",
                    self.data.len(),
                    index
                );
            };

            child_index += from_index;

            if child_value < &self.data[index] {
                // todo: optimize by replacing swap
                self.data.swap(index, child_index);

                index = child_index;

                continue;
            }

            break;
        }
    }

    fn heapify(&mut self) {
        for i in (0..=((self.data.len() - 1) / D)).rev() {
            self.push_down(i);
        }
    }
}

impl<T, const D: usize> From<Vec<T>> for DHeap<T, D>
where
    T: Ord,
{
    fn from(data: Vec<T>) -> Self {
        let mut res = Self { data };

        res.heapify();

        res
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty() {
        let heap: DHeap<i32> = Default::default();

        assert!(heap.is_empty());
        assert_eq!(0, heap.len());
        assert!(heap.peek().is_none());
    }

    #[test]
    fn insert() {
        let mut heap: DHeap<i32> = Default::default();

        heap.push(3);
        assert_eq!(1, heap.len());
        assert_eq!(Some(&3), heap.peek());
        heap.push(2);
        assert_eq!(2, heap.len());
        assert_eq!(Some(&2), heap.peek());
        heap.push(5);
        assert_eq!(3, heap.len());
        assert_eq!(Some(&2), heap.peek());
    }

    #[test]
    fn top() {
        let mut heap: DHeap<i32> = Default::default();

        assert_eq!(None, heap.top());

        heap.push(3);
        assert_eq!(Some(3), heap.top());
        assert_eq!(None, heap.top());

        heap.push(3);
        heap.push(2);
        heap.push(5);
        heap.push(7);
        heap.push(4);
        assert_eq!(Some(2), heap.top());
        assert_eq!(Some(3), heap.top());
        assert_eq!(Some(4), heap.top());
        assert_eq!(Some(5), heap.top());
        assert_eq!(Some(7), heap.top());
        assert_eq!(None, heap.top());
    }

    #[test]
    fn duplicate() {
        let mut heap: DHeap<i32> = Default::default();

        heap.push(3);
        heap.push(2);
        heap.push(2);
        heap.push(3);
        heap.push(4);
        heap.push(4);
        heap.push(5);
        heap.push(5);

        assert_eq!(8, heap.len());

        assert_eq!(Some(2), heap.top());
        assert_eq!(Some(2), heap.top());
        assert_eq!(Some(3), heap.top());
        assert_eq!(Some(3), heap.top());
        assert_eq!(Some(4), heap.top());
        assert_eq!(Some(4), heap.top());
        assert_eq!(Some(5), heap.top());
        assert_eq!(Some(5), heap.top());
        assert_eq!(None, heap.top());
    }

    #[test]
    fn d() {
        const N: usize = 1000;

        fn verify<const D: usize>() {
            let mut heap = DHeap::<i32, D>::new();

            for value in rand::random_iter().take(N) {
                heap.push(value);
            }

            let mut res = Vec::<i32>::with_capacity(N);

            while let Some(value) = heap.top() {
                res.push(value);
            }

            assert!(res.is_sorted());
        }

        verify::<2>();
        verify::<3>();
        verify::<4>();
        verify::<5>();
    }

    #[test]
    fn from_vec() {
        const N: usize = 1000;

        let vec_from: Vec<i32> = rand::random_iter().take(N).collect();

        let mut heap = DHeap::<i32, 2>::from(vec_from);

        let mut res = Vec::<i32>::with_capacity(N);

        while let Some(value) = heap.top() {
            res.push(value);
        }

        assert!(res.is_sorted());
    }
}
