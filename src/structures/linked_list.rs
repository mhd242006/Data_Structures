use std::cell::RefCell;
use std::rc::{Rc, Weak};

#[derive(Debug, Clone)]
pub struct LinkedList<T> {
    head: Option<Rc<RefCell<Node<T>>>>,
    tail: Option<Rc<RefCell<Node<T>>>>,
    len: usize,
}

#[derive(Clone, Debug)]
pub struct Node<T> {
    pub value: T,
    pub next: Option<Rc<RefCell<Node<T>>>>,
    pub prev: Option<Weak<RefCell<Node<T>>>>,
}

impl<T> LinkedList<T> {
    pub fn new() -> Self {
        LinkedList {
            head: None,
            tail: None,
            len: 0,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0 || self.head.is_none()
    }

    pub fn push_front(&mut self, value: T) {
        if self.is_empty() {
            let new_node = Rc::new(RefCell::new(Node {
                value,
                next: None,
                prev: None,
            }));
            self.head = Some(Rc::clone(&new_node));
            self.tail = Some(Rc::clone(&new_node));
            self.len = 1;
            return;
        }

        let new_node = Rc::new(RefCell::new(Node {
            value,
            next: None,
            prev: None,
        }));

        let old_head = self.head.take().unwrap();
        new_node.borrow_mut().next = Some(Rc::clone(&old_head));
        old_head.borrow_mut().prev = Some(Rc::downgrade(&new_node));
        self.head = Some(Rc::clone(&new_node));
        self.len += 1;
    }

    pub fn push_back(&mut self, value: T) {
        if self.is_empty() {
            let new_node = Rc::new(RefCell::new(Node {
                value,
                next: None,
                prev: None,
            }));
            self.head = Some(Rc::clone(&new_node));
            self.tail = Some(Rc::clone(&new_node));
            self.len = 1;
            return;
        }

        let new_node = Rc::new(RefCell::new(Node {
            value,
            next: None,
            prev: None,
        }));

        let old_tail = self.tail.take().unwrap();
        new_node.borrow_mut().prev = Some(Rc::downgrade(&old_tail));
        old_tail.borrow_mut().next = Some(Rc::clone(&new_node));
        self.tail = Some(Rc::clone(&new_node));
        self.len += 1;
    }

    pub fn pop_front(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }

        if self.len == 1 {
            let old_head = self.head.take().unwrap();
            self.tail = None;
            self.len = 0;

            // اینجا چون تنها Rc را داریم، می‌تونیم node را unwrap کنیم و value را move کنیم
            let cell = Rc::try_unwrap(old_head).ok().unwrap();
            return Some(cell.into_inner().value);
        }

        let old_head = self.head.take().unwrap();
        let new_head = old_head.borrow_mut().next.take().unwrap();
        new_head.borrow_mut().prev = None;
        self.head = Some(Rc::clone(&new_head));
        self.len -= 1;

        // اینجا هم old_head بعد از جدا شدن، باید تنها مالک باشد
        let cell = Rc::try_unwrap(old_head).ok().unwrap();
        Some(cell.into_inner().value)
    }

    pub fn pop_back(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }

        if self.len == 1 {
            let old_tail = self.tail.take().unwrap();
            self.head = None;
            self.len = 0;

            let cell = Rc::try_unwrap(old_tail).ok().unwrap();
            return Some(cell.into_inner().value);
        }

        let old_tail = self.tail.take().unwrap();
        let new_tail_weak = old_tail.borrow_mut().prev.take().unwrap();
        let new_tail = new_tail_weak.upgrade().unwrap();
        new_tail.borrow_mut().next = None;
        self.tail = Some(Rc::clone(&new_tail));
        self.len -= 1;

        let cell = Rc::try_unwrap(old_tail).ok().unwrap();
        Some(cell.into_inner().value)
    }

    #[allow(dead_code)]
    pub fn len(&self) -> usize {
        self.len
    }
}

impl<T: PartialEq> LinkedList<T> {
    pub fn search(&self, value: &T) -> bool {
        let mut current = self.head.as_ref().map(Rc::clone);
        while let Some(node) = current {
            if node.borrow().value == *value {
                return true;
            }
            current = node.borrow().next.as_ref().map(Rc::clone);
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_linked_list_operations() {
        let mut list: LinkedList<i32> = LinkedList::new();
        assert!(list.is_empty());

        list.push_back(1);
        list.push_back(2);
        list.push_front(0);

        assert_eq!(list.len(), 3);

        assert_eq!(list.pop_front(), Some(0));
        assert_eq!(list.pop_back(), Some(2));
        assert_eq!(list.len(), 1);

        assert!(list.search(&1));
        assert!(!list.search(&3));

        assert_eq!(list.pop_front(), Some(1));
        assert!(list.is_empty());

        list.push_front(10);
        list.push_back(20);
        assert!(list.search(&10));
        assert!(list.search(&20));
    }

    #[test]
    fn test_linked_list_pop_empty() {
        let mut list: LinkedList<i32> = LinkedList::new();
        assert_eq!(list.pop_front(), None);
        assert_eq!(list.pop_back(), None);
        assert!(!list.search(&1));
    }
}
