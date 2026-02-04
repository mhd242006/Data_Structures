#[derive(Debug)]
pub struct Queue<T> {
    memory: Vec<T>,
    head: usize,
    tail: usize,
    size: usize,
}

impl<T: Default + Clone> Queue<T> {
    pub fn new(size: usize) -> Self {
        Self {
            memory: vec![T::default(); size],
            head: 0,
            tail: 0,
            size,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.head == self.tail
    }

    pub fn is_full(&self) -> bool {
        if self.size == 0 {
            return true;
        }
        (self.tail + 1) % self.size == self.head
    }

    // ظرفیت واقعی چون یک خانه نگهبان داریم
    pub fn capacity(&self) -> usize {
        self.size.saturating_sub(1)
    }

    pub fn enqueue(&mut self, value: T) -> Result<(), &'static str> {
        if self.size == 0 {
            return Err("Queue size is 0");
        }
        if self.is_full() {
            return Err("Queue overflow: queue is full");
        }

        self.memory[self.tail] = value;
        self.tail = (self.tail + 1) % self.size;
        Ok(())
    }

    pub fn dequeue(&mut self) -> Result<T, &'static str> {
        if self.size == 0 {
            return Err("Queue size is 0");
        }
        if self.is_empty() {
            return Err("Queue underflow: queue is empty");
        }

        // چون نمی‌تونیم از Vec<T> بدون جایگزین "در بیاریم"، clone می‌کنیم
        let value = self.memory[self.head].clone();
        self.head = (self.head + 1) % self.size;
        Ok(value)
    }

    pub fn peek_front(&self) -> Result<&T, &'static str> {
        if self.size == 0 {
            return Err("Queue size is 0");
        }
        if self.is_empty() {
            return Err("Queue is empty");
        }
        Ok(&self.memory[self.head])
    }

    pub fn len(&self) -> usize {
        if self.size == 0 {
            return 0;
        }
        if self.tail >= self.head {
            self.tail - self.head
        } else {
            self.size - (self.head - self.tail)
        }
    }

    pub fn clear(&mut self) {
        self.head = 0;
        self.tail = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_queue_operations() {
        let mut queue: Queue<i32> = Queue::new(5);

        assert!(queue.is_empty());
        assert!(!queue.is_full());
        assert_eq!(queue.capacity(), 4);
        assert_eq!(queue.len(), 0);

        queue.enqueue(10).unwrap();
        queue.enqueue(20).unwrap();
        queue.enqueue(30).unwrap();

        assert!(!queue.is_empty());
        assert!(!queue.is_full());
        assert_eq!(queue.len(), 3);
        assert_eq!(*queue.peek_front().unwrap(), 10);

        assert_eq!(queue.dequeue().unwrap(), 10);
        assert_eq!(queue.dequeue().unwrap(), 20);

        assert_eq!(queue.len(), 1);
        assert_eq!(*queue.peek_front().unwrap(), 30);

        queue.enqueue(40).unwrap();
        queue.enqueue(50).unwrap();
        queue.enqueue(60).unwrap();

        assert!(queue.is_full());
        assert_eq!(queue.len(), 4);

        assert_eq!(queue.dequeue().unwrap(), 30);
        assert_eq!(queue.dequeue().unwrap(), 40);
        assert_eq!(queue.dequeue().unwrap(), 50);
        assert_eq!(queue.dequeue().unwrap(), 60);

        assert!(queue.is_empty());
        assert_eq!(queue.len(), 0);
    }

    #[test]
    fn test_queue_underflow_overflow() {
        let mut q: Queue<i32> = Queue::new(3); // ظرفیت واقعی 2
        assert!(q.dequeue().is_err());

        q.enqueue(1).unwrap();
        q.enqueue(2).unwrap();
        assert!(q.enqueue(3).is_err()); // overflow

        assert_eq!(q.dequeue().unwrap(), 1);
        assert_eq!(q.dequeue().unwrap(), 2);
        assert!(q.dequeue().is_err()); // underflow
    }

    #[test]
    fn test_queue_size_zero_and_one() {
        let mut q0: Queue<i32> = Queue::new(0);
        assert!(q0.is_full());
        assert!(q0.enqueue(1).is_err());
        assert!(q0.dequeue().is_err());

        let mut q1: Queue<i32> = Queue::new(1); // ظرفیت واقعی 0
        assert!(q1.is_empty());
        assert!(q1.is_full());
        assert!(q1.enqueue(1).is_err());
    }
}
