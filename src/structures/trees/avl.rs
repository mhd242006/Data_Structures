#[derive(Debug)]
pub struct AvlNode<T> {
    value: T,
    height: isize, // height in edges: leaf=0, empty=-1
    left: Option<Box<AvlNode<T>>>,
    right: Option<Box<AvlNode<T>>>,
}

#[derive(Debug)]
pub struct Avl<T> {
    root: Option<Box<AvlNode<T>>>,
    len: usize,
}

impl<T> AvlNode<T> {
    pub fn new(value: T) -> Self {
        Self {
            value,
            height: 0,
            left: None,
            right: None,
        }
    }
}

impl<T: Ord> Avl<T> {
    pub fn new() -> Self {
        Self { root: None, len: 0 }
    }

    pub fn is_empty(&self) -> bool {
        self.root.is_none()
    }

    pub fn len(&self) -> usize {
        self.len
    }

    #[allow(dead_code)]
    pub fn height(&self) -> isize {
        node_height(&self.root)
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

    pub fn inorder(&self) -> Vec<&T> {
        fn inorder_rec<'a, T>(node: &'a Option<Box<AvlNode<T>>>, out: &mut Vec<&'a T>) {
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

    /// Inserts value. Returns true if inserted, false if duplicate.
    pub fn insert(&mut self, value: T) -> bool {
        let (new_root, inserted) = insert_rec(self.root.take(), value);
        self.root = new_root;
        if inserted {
            self.len += 1;
        }
        inserted
    }

    /// Removes value. Returns true if removed, false if not found.
    pub fn remove(&mut self, value: &T) -> bool {
        let (new_root, removed) = remove_rec(self.root.take(), value);
        self.root = new_root;
        if removed {
            self.len -= 1;
        }
        removed
    }
}

/* ---------------- Helper functions (AVL core) ---------------- */

fn node_height<T>(node: &Option<Box<AvlNode<T>>>) -> isize {
    match node {
        Some(n) => n.height,
        None => -1,
    }
}

fn update_height<T>(n: &mut Box<AvlNode<T>>) {
    let hl = node_height(&n.left);
    let hr = node_height(&n.right);
    n.height = 1 + hl.max(hr);
}

fn balance_factor<T>(n: &AvlNode<T>) -> isize {
    node_height(&n.left) - node_height(&n.right)
}

// Right rotation (LL case fix)
fn rotate_right<T>(mut y: Box<AvlNode<T>>) -> Box<AvlNode<T>> {
    let mut x = y.left.take().expect("rotate_right requires left child");
    let t2 = x.right.take();

    y.left = t2;
    update_height(&mut y);

    x.right = Some(y);
    update_height(&mut x);

    x
}

// Left rotation (RR case fix)
fn rotate_left<T>(mut x: Box<AvlNode<T>>) -> Box<AvlNode<T>> {
    let mut y = x.right.take().expect("rotate_left requires right child");
    let t2 = y.left.take();

    x.right = t2;
    update_height(&mut x);

    y.left = Some(x);
    update_height(&mut y);

    y
}

// Rebalance a node after insert/remove
fn rebalance<T>(mut n: Box<AvlNode<T>>) -> Box<AvlNode<T>> {
    update_height(&mut n);
    let bf = balance_factor(&n);

    // Left heavy
    if bf > 1 {
        if let Some(left) = n.left.as_ref()
            && balance_factor(left) < 0
        {
            let left_box = n.left.take().unwrap();
            n.left = Some(rotate_left(left_box));
        }
        return rotate_right(n);
    }

    // Right heavy
    if bf < -1 {
        if let Some(right) = n.right.as_ref()
            && balance_factor(right) > 0
        {
            let right_box = n.right.take().unwrap();
            n.right = Some(rotate_right(right_box));
        }
        return rotate_left(n);
    }

    n
}

fn insert_rec<T: Ord>(node: Option<Box<AvlNode<T>>>, value: T) -> (Option<Box<AvlNode<T>>>, bool) {
    match node {
        None => (Some(Box::new(AvlNode::new(value))), true),
        Some(mut n) => {
            if value < n.value {
                let (new_left, inserted) = insert_rec(n.left.take(), value);
                n.left = new_left;
                if !inserted {
                    return (Some(n), false);
                }
            } else if value > n.value {
                let (new_right, inserted) = insert_rec(n.right.take(), value);
                n.right = new_right;
                if !inserted {
                    return (Some(n), false);
                }
            } else {
                return (Some(n), false); // duplicate
            }

            let n = rebalance(n);
            (Some(n), true)
        }
    }
}

// Take and return the minimum value from a subtree, and also return the new subtree root.
fn take_min<T: Ord>(mut node: Box<AvlNode<T>>) -> (Option<Box<AvlNode<T>>>, T) {
    if node.left.is_none() {
        let val = node.value; // move
        return (node.right.take(), val);
    }

    let left = node.left.take().unwrap();
    let (new_left, val) = take_min(left);
    node.left = new_left;

    let node = rebalance(node);
    (Some(node), val)
}

fn remove_rec<T: Ord>(node: Option<Box<AvlNode<T>>>, value: &T) -> (Option<Box<AvlNode<T>>>, bool) {
    let Some(mut n) = node else {
        return (None, false);
    };

    let removed: bool;

    if value < &n.value {
        let (new_left, r) = remove_rec(n.left.take(), value);
        n.left = new_left;
        removed = r;
    } else if value > &n.value {
        let (new_right, r) = remove_rec(n.right.take(), value);
        n.right = new_right;
        removed = r;
    } else {
        removed = true;

        match (n.left.take(), n.right.take()) {
            (None, None) => return (None, true),
            (Some(left), None) => return (Some(left), true),
            (None, Some(right)) => return (Some(right), true),
            (Some(left), Some(right)) => {
                let (new_right, succ) = take_min(right);
                n.value = succ; // move successor into value
                n.left = Some(left);
                n.right = new_right;
            }
        }
    }

    if !removed {
        return (Some(n), false);
    }

    let n = rebalance(n);
    (Some(n), true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_sorted<T: Ord>(v: &[&T]) -> bool {
        v.windows(2).all(|w| w[0] <= w[1])
    }

    #[test]
    fn test_avl_box_insert_contains_inorder_min_max_remove() {
        let mut t: Avl<i32> = Avl::new();
        assert!(t.is_empty());
        assert_eq!(t.inorder(), Vec::<&i32>::new());
        assert_eq!(t.min_value(), None);
        assert_eq!(t.max_value(), None);

        for &x in &[10, 5, 15, 3, 7, 12, 18, 6, 8, 11, 13] {
            assert!(t.insert(x));
        }

        assert!(t.height() >= 0);

        // duplicate insert should fail
        assert!(!t.insert(10));
        assert!(!t.insert(7));

        assert!(t.contains(&12));
        assert!(!t.contains(&999));

        let in1 = t.inorder();
        assert!(is_sorted(&in1));
        assert_eq!(t.min_value().copied(), Some(3));
        assert_eq!(t.max_value().copied(), Some(18));

        assert!(t.remove(&6));
        assert!(!t.contains(&6));
        assert!(is_sorted(&t.inorder()));

        assert!(t.remove(&10));
        assert!(!t.contains(&10));
        assert!(is_sorted(&t.inorder()));

        assert!(!t.remove(&999));
        assert!(is_sorted(&t.inorder()));
    }
}
