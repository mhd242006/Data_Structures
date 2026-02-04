#[derive(Debug)]
pub struct Node<T> {
    value: T,
    left: Option<Box<Node<T>>>,
    right: Option<Box<Node<T>>>,
}

#[derive(Debug)]
pub struct Bst<T> {
    root: Option<Box<Node<T>>>,
    len: usize,
}

impl<T> Node<T> {
    pub fn new(value: T) -> Self {
        Self {
            value,
            left: None,
            right: None,
        }
    }
}

impl<T: Ord> Bst<T> {
    pub fn new() -> Self {
        Self { root: None, len: 0 }
    }

    pub fn is_empty(&self) -> bool {
        self.root.is_none()
    }

    pub fn len(&self) -> usize {
        self.len
    }

    /// Inserts `value`. Returns `true` if inserted, `false` if it already exists.
    pub fn insert(&mut self, value: T) -> bool {
        fn insert_node<T: Ord>(node: &mut Option<Box<Node<T>>>, value: T) -> bool {
            match node {
                Some(n) => {
                    if value < n.value {
                        insert_node(&mut n.left, value)
                    } else if value > n.value {
                        insert_node(&mut n.right, value)
                    } else {
                        false // duplicate
                    }
                }
                None => {
                    *node = Some(Box::new(Node::new(value)));
                    true
                }
            }
        }

        let inserted = insert_node(&mut self.root, value);
        if inserted {
            self.len += 1;
        }
        inserted
    }

    pub fn contains(&self, value: &T) -> bool {
        let mut current = self.root.as_deref();
        while let Some(n) = current {
            if value == &n.value {
                return true;
            } else if value < &n.value {
                current = n.left.as_deref();
            } else {
                current = n.right.as_deref();
            }
        }
        false
    }

    /// Removes `value`. Returns `true` if removed, `false` if not found.
    pub fn remove(&mut self, value: &T) -> bool {
        fn take_min<T: Ord>(node: &mut Option<Box<Node<T>>>) -> T {
            // assumes node is Some
            let cur = node.as_mut().unwrap();
            if cur.left.is_none() {
                // current node is min: remove it and replace with its right subtree
                let mut boxed = node.take().unwrap();
                *node = boxed.right.take();
                return boxed.value; // move
            }
            take_min(&mut cur.left)
        }

        fn remove_node<T: Ord>(node: &mut Option<Box<Node<T>>>, value: &T) -> bool {
            let Some(n) = node.as_mut() else {
                return false;
            };

            if value < &n.value {
                return remove_node(&mut n.left, value);
            } else if value > &n.value {
                return remove_node(&mut n.right, value);
            }

            // found
            match (n.left.is_some(), n.right.is_some()) {
                (false, false) => {
                    *node = None;
                }
                (true, false) => {
                    *node = n.left.take();
                }
                (false, true) => {
                    *node = n.right.take();
                }
                (true, true) => {
                    // replace with inorder successor (min of right subtree)
                    let successor = take_min(&mut n.right);
                    n.value = successor; // move
                }
            }
            true
        }

        let removed = remove_node(&mut self.root, value);
        if removed {
            self.len -= 1;
        }
        removed
    }

    pub fn min_value(&self) -> Option<&T> {
        let mut current = self.root.as_deref();
        while let Some(n) = current {
            if n.left.is_none() {
                return Some(&n.value);
            }
            current = n.left.as_deref();
        }
        None
    }

    pub fn max_value(&self) -> Option<&T> {
        let mut current = self.root.as_deref();
        while let Some(n) = current {
            if n.right.is_none() {
                return Some(&n.value);
            }
            current = n.right.as_deref();
        }
        None
    }

    /// Height in edges: empty = -1, leaf = 0
    pub fn height(&self) -> isize {
        fn h<T>(node: &Option<Box<Node<T>>>) -> isize {
            match node {
                Some(n) => 1 + h(&n.left).max(h(&n.right)),
                None => -1,
            }
        }
        h(&self.root)
    }

    pub fn inorder(&self) -> Vec<&T> {
        fn inorder_rec<'a, T>(node: &'a Option<Box<Node<T>>>, out: &mut Vec<&'a T>) {
            if let Some(n) = node {
                inorder_rec(&n.left, out);
                out.push(&n.value);
                inorder_rec(&n.right, out);
            }
        }
        let mut out = Vec::new();
        inorder_rec(&self.root, &mut out);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_sorted<T: Ord>(v: &[&T]) -> bool {
        v.windows(2).all(|w| w[0] <= w[1])
    }

    #[test]
    fn test_bst_box_insert_contains_inorder_min_max_remove() {
        let mut t: Bst<i32> = Bst::new();
        assert!(t.is_empty());
        assert_eq!(t.inorder(), Vec::<&i32>::new());
        assert_eq!(t.min_value(), None);
        assert_eq!(t.max_value(), None);

        // insert
        for &x in &[10, 5, 15, 3, 7, 12, 18, 6, 8] {
            t.insert(x);
        }

        // contains
        assert!(t.contains(&7));
        assert!(t.contains(&10));
        assert!(!t.contains(&999));

        // inorder sorted
        let in1 = t.inorder();
        assert!(is_sorted(&in1));
        assert_eq!(in1.len(), 9);

        // min/max
        assert_eq!(t.min_value().copied(), Some(3));
        assert_eq!(t.max_value().copied(), Some(18));

        // remove leaf
        t.remove(&6);
        assert!(!t.contains(&6));
        assert!(is_sorted(&t.inorder()));

        // remove node with two children (root)
        t.remove(&10);
        assert!(!t.contains(&10));
        assert!(is_sorted(&t.inorder()));

        // remove not found should not break anything
        t.remove(&999);
        assert!(is_sorted(&t.inorder()));
    }
}
