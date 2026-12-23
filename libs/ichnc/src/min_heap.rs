struct MinHeap<T>
where T: PartialEq + PartialOrd + Clone {
    elements: Vec<T>
}

impl<T> MinHeap<T>
where T: PartialEq + PartialOrd + Clone {
    pub fn from(elements: &[T]) -> Self {
        let elements = Vec::from(elements);

        let mut heap = Self {
            elements
        };

        heap.heapify();

        heap
    }

    pub fn new() -> Self {
        Self {
            elements: vec![]
        }
    }

    pub fn insert(&mut self, value: T) {
        self.elements.push(value);

        let mut index = self.elements.len() - 1;

        while index > 0 && self.elements[(index - 1) / 2] > self.elements[index] {
            self.elements.swap(index, (index - 1) / 2);

            index = (index - 1) / 2
        }
    }

    pub fn delete_root(&mut self) {
        self.delete_by_index(0);
    }

    pub fn delete(&mut self, value: T) {
        let index = self.elements.iter().position(|element| element == &value);

        if let Some(index) = index {
            self.delete_by_index(index);
        } else {
            return;
        }
    }

    fn delete_by_index(&mut self, index: usize) {
        if self.elements.len() == 0 {
            return;
        }

        if self.elements.len() == 1 {
            self.elements.pop();
            return;
        }

        let last = self.elements.len() - 1;

        self.elements.swap(index, last);

        self.elements.pop();

        let mut index = index;
        let mut smallest;

        loop {
            let left = 2 * index + 1;
            let right = 2 * index + 2;
            smallest = index;

            if left < self.elements.len() && self.elements[left] < self.elements[smallest] {
                smallest = left;
            }

            if right < self.elements.len() && self.elements[right] < self.elements[smallest] {
                smallest = right;
            }

            if smallest != index {
                self.elements.swap(index, smallest);
                index = smallest;
            } else {
                break;
            }
        }
    }

    pub fn peek(&self) -> Option<&T> {
        if self.elements.is_empty() {
            None
        } else {
            Some(&self.elements[0])
        }
    }

    pub fn heapify(&mut self) {
        for i in (0..self.elements.len()).rev() {
            self.heapify_from(i);
        }
    }

    fn heapify_from(&mut self, index: usize) {
        let len = self.elements.len();
        let elements = self.elements();

        let mut smallest = index;
        let left = index * 2 + 1;
        let right = index * 2 + 2;

        if left < len && elements[left] < elements[smallest] {
            smallest = left;
        }

        if right < len && elements[right] < elements[smallest] {
            smallest = right;
        }

        if smallest != index {
            self.elements.swap(smallest, index);

            self.heapify_from(smallest);
        }
    }

    pub fn elements(&self) -> &[T] {
        &self.elements
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_insert() {
        let mut heap: MinHeap<i32> = MinHeap::new();

        heap.insert(10);
        heap.insert(3);
        heap.insert(2);
        heap.insert(4);
        heap.insert(5);

        assert_eq!(heap.elements(), &vec![2, 4, 3, 10, 5]);
    }

    #[test]
    fn test_delete_root() {
        let mut heap: MinHeap<i32> = MinHeap::new();

        heap.insert(13);
        heap.insert(16);
        heap.insert(31);
        heap.insert(41);
        heap.insert(51);
        heap.insert(100);

        assert_eq!(heap.elements(), &vec![13, 16, 31, 41, 51, 100]);

        heap.delete_root();

        assert_eq!(heap.elements(), &vec![16, 41, 31, 100, 51]);
    }

    #[test]
    fn test_delete() {
        let mut heap: MinHeap<i32> = MinHeap::new();

        heap.insert(13);
        heap.insert(16);
        heap.insert(31);
        heap.insert(41);
        heap.insert(51);
        heap.insert(100);

        assert_eq!(heap.elements(), &vec![13, 16, 31, 41, 51, 100]);

        heap.delete(16);

        assert_eq!(heap.elements(), &vec![13, 41, 31, 100, 51]);
    }

    #[test]
    fn test_peek() {
        let mut heap: MinHeap<i32> = MinHeap::new();

        assert_eq!(heap.peek(), None);

        heap.insert(13);
        heap.insert(16);
        heap.insert(31);
        heap.insert(41);
        heap.insert(51);
        heap.insert(100);

        assert_eq!(heap.peek(), Some(&13));
    }

    #[test]
    fn test_heapify() {
        let heap = MinHeap::from(&vec![2, 3, 10, 4, 5, 1]);

        assert_eq!(heap.elements(), &vec![1, 3, 2, 4, 5, 10]);
    }
}