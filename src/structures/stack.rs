#[derive(Debug)]
pub struct Stack<T> {
    memory: Vec<T>,
    top: isize,
    size: usize,
}

impl<T: Default + Clone> Stack<T> {
    pub fn new(size: usize) -> Self {
        Self {
            memory: vec![T::default(); size],
            top: -1,
            size,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.top == -1
    }

    pub fn is_full(&self) -> bool {
        self.top + 1 == self.size as isize
    }

    pub fn len(&self) -> usize {
        (self.top + 1) as usize
    }

    pub fn push(&mut self, value: T) -> Result<(), &'static str> {
        if self.is_full() {
            return Err("Stack overflow: stack is full");
        }
        self.top += 1;
        self.memory[self.top as usize] = value;
        Ok(())
    }

    pub fn pop(&mut self) -> Result<T, &'static str> {
        if self.is_empty() {
            return Err("Stack underflow: stack is empty");
        }
        let value = self.memory[self.top as usize].clone();
        self.top -= 1;
        Ok(value)
    }

    pub fn peek(&self) -> Result<&T, &'static str> {
        if self.is_empty() {
            return Err("Stack is empty");
        }
        Ok(&self.memory[self.top as usize])
    }

    pub fn clear(&mut self) {
        self.top = -1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stack_operations() {
        let mut stack: Stack<i32> = Stack::new(3);

        assert!(stack.is_empty());
        assert_eq!(stack.len(), 0);

        assert!(stack.push(10).is_ok());
        assert!(stack.push(20).is_ok());
        assert_eq!(stack.len(), 2);

        assert_eq!(*stack.peek().unwrap(), 20);
        assert_eq!(stack.pop().unwrap(), 20);
        assert_eq!(stack.len(), 1);

        assert!(stack.push(30).is_ok());
        assert!(stack.push(40).is_ok());
        assert!(stack.push(50).is_err()); // overflow

        assert_eq!(stack.pop().unwrap(), 40);

        stack.clear();
        assert!(stack.is_empty());
        assert_eq!(stack.len(), 0);
    }

    #[test]
    fn test_stack_underflow() {
        let mut stack: Stack<i32> = Stack::new(2);
        assert!(stack.pop().is_err());
        assert!(stack.peek().is_err());
    }

    #[test]
    fn test_stack_size_zero() {
        let mut stack: Stack<i32> = Stack::new(0);
        assert!(stack.is_full()); // با ظرفیت 0 عملاً همیشه full است
        assert!(stack.push(1).is_err());
        assert!(stack.pop().is_err());
    }
}
