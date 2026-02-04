use std::cell::RefCell;
use std::rc::{Rc, Weak};

pub type Link<T> = Option<Rc<RefCell<Node<T>>>>;
pub type ParentLink<T> = Option<Weak<RefCell<Node<T>>>>;

#[derive(Debug)]
pub struct Node<T> {
    pub value: T,
    pub height: isize, // height in edges: leaf=0, empty=-1
    pub left: Link<T>,
    pub right: Link<T>,
    pub parent: ParentLink<T>,
}

impl<T> Node<T> {
    pub fn new(value: T) -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(Self {
            value,
            height: 0,
            left: None,
            right: None,
            parent: None,
        }))
    }
}

#[derive(Debug)]
pub struct AvlNode<T> {
    pub root: Link<T>,
    pub len: usize,
}

impl<T: Ord> AvlNode<T> {
    pub fn new() -> Self {
        Self { root: None, len: 0 }
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn clear(&mut self) {
        self.root = None;
        self.len = 0;
    }

    pub fn contains(&self, value: &T) -> bool {
        self.search_node(value).is_some()
    }

    /// Returns the minimum node (Rc) in the tree.
    pub fn min_node(&self) -> Link<T> {
        let r = self.root.clone()?;
        Some(self.minimum_node(r))
    }

    /// Returns the maximum node (Rc) in the tree.
    pub fn max_node(&self) -> Link<T> {
        let r = self.root.clone()?;
        Some(self.maximum_node(r))
    }

    /// Inorder traversal, returning nodes (Rc) in sorted order.
    pub fn inorder_nodes(&self) -> Vec<Rc<RefCell<Node<T>>>> {
        fn rec<T>(node: &Link<T>, out: &mut Vec<Rc<RefCell<Node<T>>>>) {
            if let Some(rc) = node {
                let (l, r) = {
                    let n = rc.borrow();
                    (n.left.clone(), n.right.clone())
                };
                rec(&l, out);
                out.push(rc.clone());
                rec(&r, out);
            }
        }

        let mut out = Vec::new();
        rec(&self.root, &mut out);
        out
    }

    pub fn insert(&mut self, value: T) -> bool {
        if self.root.is_none() {
            self.root = Some(Node::new(value));
            self.len = 1;
            return true;
        }
        if self.contains(&value) {
            return false;
        }

        let z = Node::new(value);

        let mut y: Link<T> = None;
        let mut x = self.root.clone();

        while let Some(xrc) = x {
            y = Some(xrc.clone());
            let go_left = {
                // decide direction by comparing z.value with current node value
                let zb = z.borrow();
                let xb = xrc.borrow();
                zb.value < xb.value
            };

            x = if go_left {
                xrc.borrow().left.clone()
            } else {
                xrc.borrow().right.clone()
            };
        }

        let yrc = y.unwrap();
        z.borrow_mut().parent = Some(Rc::downgrade(&yrc));

        let go_left = {
            let zb = z.borrow();
            let yb = yrc.borrow();
            zb.value < yb.value
        };

        if go_left {
            yrc.borrow_mut().left = Some(z.clone());
        } else {
            yrc.borrow_mut().right = Some(z.clone());
        }

        self.len += 1;
        self.rebalance_up(Some(yrc)); // start from parent
        true
    }

    pub fn remove(&mut self, value: &T) -> bool {
        let z = match self.search_node(value) {
            Some(n) => n,
            None => return false,
        };

        // We'll choose a "rebalance start" node (usually parent of removed/transplanted place)
        let mut start: Link<T> = parent_rc(&z);

        if z.borrow().left.is_none() {
            let v = z.borrow().right.clone();
            self.transplant(z.clone(), v);
        } else if z.borrow().right.is_none() {
            let v = z.borrow().left.clone();
            self.transplant(z.clone(), v);
        } else {
            let zr = z.borrow().right.clone().unwrap();
            let y = self.minimum_node(zr);

            if !parent_rc(&y).map(|p| Rc::ptr_eq(&p, &z)).unwrap_or(false) {
                let y_right = y.borrow().right.clone();
                self.transplant(y.clone(), y_right.clone());

                y.borrow_mut().right = z.borrow().right.clone();
                if let Some(rr) = y.borrow().right.as_ref() {
                    rr.borrow_mut().parent = Some(Rc::downgrade(&y));
                }
            }

            self.transplant(z.clone(), Some(y.clone()));

            y.borrow_mut().left = z.borrow().left.clone();
            if let Some(ll) = y.borrow().left.as_ref() {
                ll.borrow_mut().parent = Some(Rc::downgrade(&y));
            }

            // successor y moved into z's spot; good rebalance start is y itself or its parent
            start = Some(y);
        }

        self.len -= 1;
        self.rebalance_up(start);
        true
    }

    // ---------- AVL core ----------
    fn rebalance_up(&mut self, mut cur: Link<T>) {
        while let Some(nrc) = cur {
            self.update_height(&nrc);

            let bf = self.balance_factor(&nrc);

            if bf > 1 {
                // left heavy
                let left = nrc.borrow().left.clone().unwrap();
                if self.balance_factor(&left) < 0 {
                    // LR
                    self.rotate_left(left);
                }
                let p = parent_rc(&nrc);
                self.rotate_right(nrc.clone());
                cur = p;
                continue;
            } else if bf < -1 {
                // right heavy
                let right = nrc.borrow().right.clone().unwrap();
                if self.balance_factor(&right) > 0 {
                    // RL
                    self.rotate_right(right);
                }
                let p = parent_rc(&nrc);
                self.rotate_left(nrc.clone());
                cur = p;
                continue;
            }

            cur = parent_rc(&nrc);
        }
    }

    fn node_height(n: &Link<T>) -> isize {
        match n {
            Some(rc) => rc.borrow().height,
            None => -1,
        }
    }

    fn update_height(&self, x: &Rc<RefCell<Node<T>>>) {
        let (l, r) = {
            let n = x.borrow();
            (n.left.clone(), n.right.clone())
        };
        let hl = Self::node_height(&l);
        let hr = Self::node_height(&r);
        x.borrow_mut().height = 1 + hl.max(hr);
    }

    fn balance_factor(&self, x: &Rc<RefCell<Node<T>>>) -> isize {
        let (l, r) = {
            let n = x.borrow();
            (n.left.clone(), n.right.clone())
        };
        Self::node_height(&l) - Self::node_height(&r)
    }

    // ---------- Rotations ----------
    fn rotate_left(&mut self, x: Rc<RefCell<Node<T>>>) {
        let y = x
            .borrow_mut()
            .right
            .take()
            .expect("rotate_left needs right child");
        let y_left = y.borrow_mut().left.take();

        x.borrow_mut().right = y_left.clone();
        if let Some(t2) = y_left {
            t2.borrow_mut().parent = Some(Rc::downgrade(&x));
        }

        let x_parent = parent_rc(&x);
        y.borrow_mut().parent = x_parent.as_ref().map(Rc::downgrade);

        match x_parent {
            None => self.root = Some(y.clone()),
            Some(ref p) => {
                if is_left_child_of(&x, p) {
                    p.borrow_mut().left = Some(y.clone());
                } else {
                    p.borrow_mut().right = Some(y.clone());
                }
            }
        }

        y.borrow_mut().left = Some(x.clone());
        x.borrow_mut().parent = Some(Rc::downgrade(&y));

        // heights: update bottom-up
        self.update_height(&x);
        self.update_height(&y);
    }

    fn rotate_right(&mut self, x: Rc<RefCell<Node<T>>>) {
        let y = x
            .borrow_mut()
            .left
            .take()
            .expect("rotate_right needs left child");
        let y_right = y.borrow_mut().right.take();

        x.borrow_mut().left = y_right.clone();
        if let Some(t2) = y_right {
            t2.borrow_mut().parent = Some(Rc::downgrade(&x));
        }

        let x_parent = parent_rc(&x);
        y.borrow_mut().parent = x_parent.as_ref().map(Rc::downgrade);

        match x_parent {
            None => self.root = Some(y.clone()),
            Some(ref p) => {
                if is_left_child_of(&x, p) {
                    p.borrow_mut().left = Some(y.clone());
                } else {
                    p.borrow_mut().right = Some(y.clone());
                }
            }
        }

        y.borrow_mut().right = Some(x.clone());
        x.borrow_mut().parent = Some(Rc::downgrade(&y));

        self.update_height(&x);
        self.update_height(&y);
    }

    // ---------- internal BST utilities ----------
    fn search_node(&self, value: &T) -> Link<T> {
        let mut cur = self.root.clone();
        while let Some(rc) = cur {
            let n = rc.borrow();
            if value == &n.value {
                return Some(rc.clone());
            } else if value < &n.value {
                cur = n.left.clone();
            } else {
                cur = n.right.clone();
            }
        }
        None
    }

    fn transplant(&mut self, u: Rc<RefCell<Node<T>>>, v: Link<T>) {
        let up: Link<T> = parent_rc(&u);
        let up_weak: ParentLink<T> = up.as_ref().map(Rc::downgrade);

        match up {
            None => self.root = v.clone(),
            Some(ref p) => {
                if is_left_child_of(&u, p) {
                    p.borrow_mut().left = v.clone();
                } else {
                    p.borrow_mut().right = v.clone();
                }
            }
        }

        if let Some(vrc) = v {
            vrc.borrow_mut().parent = up_weak;
        }
    }

    pub fn minimum_node(&self, mut x: Rc<RefCell<Node<T>>>) -> Rc<RefCell<Node<T>>> {
        loop {
            let left = x.borrow().left.clone();
            match left {
                Some(l) => x = l,
                None => return x,
            }
        }
    }

    pub fn maximum_node(&self, mut x: Rc<RefCell<Node<T>>>) -> Rc<RefCell<Node<T>>> {
        loop {
            let right = x.borrow().right.clone();
            match right {
                Some(r) => x = r,
                None => return x,
            }
        }
    }
}

// ---------- helpers ----------
fn parent_rc<T>(x: &Rc<RefCell<Node<T>>>) -> Link<T> {
    x.borrow().parent.as_ref().and_then(|w| w.upgrade())
}

fn is_left_child_of<T>(x: &Rc<RefCell<Node<T>>>, p: &Rc<RefCell<Node<T>>>) -> bool {
    p.borrow()
        .left
        .as_ref()
        .map(|l| Rc::ptr_eq(l, x))
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_sorted(v: &[i32]) -> bool {
        v.windows(2).all(|w| w[0] <= w[1])
    }

    fn inorder_vals(t: &AvlNode<i32>) -> Vec<i32> {
        t.inorder_nodes()
            .into_iter()
            .map(|rc| rc.borrow().value)
            .collect()
    }

    #[test]
    fn test_avl_ptr_insert_contains_inorder_min_max_remove() {
        let mut t: AvlNode<i32> = AvlNode::new();
        assert!(t.is_empty());
        assert_eq!(inorder_vals(&t), vec![]);
        assert_eq!(t.min_node().map(|rc| rc.borrow().value), None);
        assert_eq!(t.max_node().map(|rc| rc.borrow().value), None);

        for &x in &[10, 5, 15, 3, 7, 12, 18, 6, 8, 11, 13] {
            assert!(t.insert(x));
        }

        // duplicates
        assert!(!t.insert(10));
        assert!(!t.insert(7));

        assert!(t.contains(&12));
        assert!(!t.contains(&999));

        let in1 = inorder_vals(&t);
        assert!(is_sorted(&in1));
        assert_eq!(t.min_node().map(|rc| rc.borrow().value), Some(3));
        assert_eq!(t.max_node().map(|rc| rc.borrow().value), Some(18));

        assert!(t.remove(&6));
        assert!(!t.contains(&6));
        assert!(is_sorted(&inorder_vals(&t)));

        assert!(t.remove(&10));
        assert!(!t.contains(&10));
        assert!(is_sorted(&inorder_vals(&t)));

        assert!(!t.remove(&999));
        assert!(is_sorted(&inorder_vals(&t)));
    }
}
