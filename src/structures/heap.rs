#[derive(Debug, Clone)]
pub struct MaxHeap<T> {
    data: Vec<T>,
}

impl<T: Ord> MaxHeap<T> {
    pub fn new() -> Self {
        MaxHeap { data: Vec::new() }
    }

    pub fn parent(index: usize) -> Option<usize> {
        if index == 0 {
            None
        } else {
            Some((index - 1) / 2)
        }
    }

    pub fn left_child(index: usize) -> usize {
        2 * index + 1
    }

    pub fn right_child(index: usize) -> usize {
        2 * index + 2
    }

    pub fn peek(&self) -> Option<&T> {
        self.data.first()
    }

    pub fn push(&mut self, value: T) {
        self.data.push(value);
        self.heapify_up(self.data.len() - 1);
    }

    fn heapify_up(&mut self, mut index: usize) {
        while let Some(parent_index) = Self::parent(index) {
            if self.data[index] > self.data[parent_index] {
                self.data.swap(index, parent_index);
                index = parent_index;
            } else {
                break;
            }
        }
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.data.is_empty() {
            return None;
        }
        if self.data.len() == 1 {
            return self.data.pop();
        }

        let last = self.data.pop().unwrap();
        let max_value = std::mem::replace(&mut self.data[0], last);
        self.heapify_down(0);
        Some(max_value)
    }

    fn heapify_down(&mut self, mut index: usize) {
        let len = self.data.len();
        loop {
            let left_index = Self::left_child(index);
            let right_index = Self::right_child(index);
            let mut largest_index = index;

            if left_index < len && self.data[left_index] > self.data[largest_index] {
                largest_index = left_index;
            }
            if right_index < len && self.data[right_index] > self.data[largest_index] {
                largest_index = right_index;
            }
            if largest_index != index {
                self.data.swap(index, largest_index);
                index = largest_index;
            } else {
                break;
            }
        }
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    pub fn clear(&mut self) {
        self.data.clear();
    }
}

#[derive(Debug, Clone)]
pub struct MinHeap<T> {
    data: Vec<T>,
}

impl<T: Ord> MinHeap<T> {
    pub fn new() -> Self {
        MinHeap { data: Vec::new() }
    }

    pub fn parent(index: usize) -> Option<usize> {
        if index == 0 {
            None
        } else {
            Some((index - 1) / 2)
        }
    }

    pub fn left_child(index: usize) -> usize {
        2 * index + 1
    }

    pub fn right_child(index: usize) -> usize {
        2 * index + 2
    }

    pub fn peek(&self) -> Option<&T> {
        self.data.first()
    }

    pub fn push(&mut self, value: T) {
        self.data.push(value);
        self.heapify_up(self.data.len() - 1);
    }

    fn heapify_up(&mut self, mut index: usize) {
        while let Some(parent_index) = Self::parent(index) {
            if self.data[index] < self.data[parent_index] {
                self.data.swap(index, parent_index);
                index = parent_index;
            } else {
                break;
            }
        }
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.data.is_empty() {
            return None;
        }
        if self.data.len() == 1 {
            return self.data.pop();
        }

        let last = self.data.pop().unwrap();
        let min_value = std::mem::replace(&mut self.data[0], last);
        self.heapify_down(0);
        Some(min_value)
    }

    fn heapify_down(&mut self, mut index: usize) {
        let len = self.data.len();
        loop {
            let left_index = Self::left_child(index);
            let right_index = Self::right_child(index);
            let mut smallest_index = index;

            if left_index < len && self.data[left_index] < self.data[smallest_index] {
                smallest_index = left_index;
            }
            if right_index < len && self.data[right_index] < self.data[smallest_index] {
                smallest_index = right_index;
            }
            if smallest_index != index {
                self.data.swap(index, smallest_index);
                index = smallest_index;
            } else {
                break;
            }
        }
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    pub fn clear(&mut self) {
        self.data.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_max_heap() {
        let heap: MaxHeap<i32> = MaxHeap::new();
        assert!(heap.is_empty());
        assert_eq!(heap.len(), 0);
        assert!(heap.peek().is_none());
    }

    #[test]
    fn test_new_min_heap() {
        let heap: MinHeap<i32> = MinHeap::new();
        assert!(heap.is_empty());
        assert_eq!(heap.len(), 0);
        assert!(heap.peek().is_none());
    }

    #[test]
    fn test_max_heap_parent() {
        assert_eq!(MaxHeap::<i32>::parent(0), None);
        assert_eq!(MaxHeap::<i32>::parent(1), Some(0));
        assert_eq!(MaxHeap::<i32>::parent(2), Some(0));
        assert_eq!(MaxHeap::<i32>::parent(3), Some(1));
    }

    #[test]
    fn test_min_heap_parent() {
        assert_eq!(MinHeap::<i32>::parent(0), None);
        assert_eq!(MinHeap::<i32>::parent(1), Some(0));
        assert_eq!(MinHeap::<i32>::parent(2), Some(0));
        assert_eq!(MinHeap::<i32>::parent(3), Some(1));
    }

    #[test]
    fn test_max_heap_children() {
        assert_eq!(MaxHeap::<i32>::left_child(0), 1);
        assert_eq!(MaxHeap::<i32>::right_child(0), 2);
        assert_eq!(MaxHeap::<i32>::left_child(1), 3);
        assert_eq!(MaxHeap::<i32>::right_child(1), 4);
    }

    #[test]
    fn test_min_heap_children() {
        assert_eq!(MinHeap::<i32>::left_child(0), 1);
        assert_eq!(MinHeap::<i32>::right_child(0), 2);
        assert_eq!(MinHeap::<i32>::left_child(1), 3);
        assert_eq!(MinHeap::<i32>::right_child(1), 4);
    }

    #[test]
    fn test_max_heap_push_pop_order() {
        let mut heap: MaxHeap<i32> = MaxHeap::new();
        heap.push(10);
        heap.push(20);
        heap.push(5);

        assert_eq!(heap.peek(), Some(&20));
        assert_eq!(heap.pop(), Some(20));
        assert_eq!(heap.pop(), Some(10));
        assert_eq!(heap.pop(), Some(5));
        assert_eq!(heap.pop(), None);
    }

    #[test]
    fn test_min_heap_push_pop_order() {
        let mut heap: MinHeap<i32> = MinHeap::new();
        heap.push(10);
        heap.push(5);
        heap.push(20);

        assert_eq!(heap.peek(), Some(&5));
        assert_eq!(heap.pop(), Some(5));
        assert_eq!(heap.pop(), Some(10));
        assert_eq!(heap.pop(), Some(20));
        assert_eq!(heap.pop(), None);
    }

    #[test]
    fn test_heapify_shapes_max() {
        let mut heap: MaxHeap<i32> = MaxHeap::new();
        heap.push(15);
        heap.push(10);
        heap.push(20);
        assert_eq!(heap.data, vec![20, 10, 15]);

        heap.pop();
        assert_eq!(heap.data, vec![15, 10]);
    }

    #[test]
    fn test_heapify_shapes_min() {
        let mut heap: MinHeap<i32> = MinHeap::new();
        heap.push(15);
        heap.push(20);
        heap.push(10);
        assert_eq!(heap.data, vec![10, 20, 15]);

        heap.pop();
        assert_eq!(heap.data, vec![15, 20]);
    }

    #[test]
    fn test_max_heap_clear_len_is_empty() {
        let mut heap: MaxHeap<i32> = MaxHeap::new();
        assert!(heap.is_empty());
        heap.push(10);
        heap.push(20);
        assert_eq!(heap.len(), 2);
        assert!(!heap.is_empty());

        heap.clear();
        assert_eq!(heap.len(), 0);
        assert!(heap.is_empty());
    }

    #[test]
    fn test_min_heap_clear_len_is_empty() {
        let mut heap: MinHeap<i32> = MinHeap::new();
        assert!(heap.is_empty());
        heap.push(10);
        heap.push(20);
        assert_eq!(heap.len(), 2);
        assert!(!heap.is_empty());

        heap.clear();
        assert_eq!(heap.len(), 0);
        assert!(heap.is_empty());
    }
}
