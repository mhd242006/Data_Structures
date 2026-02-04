use std::cell::RefCell;
use std::rc::{Rc, Weak};

pub type Link<T> = Option<Rc<RefCell<Node<T>>>>;
pub type ParentLink<T> = Option<Weak<RefCell<Node<T>>>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Color {
    Red,
    Black,
}

#[derive(Debug)]
pub struct Node<T> {
    pub value: T,
    pub color: Color,
    pub left: Link<T>,
    pub right: Link<T>,
    pub parent: ParentLink<T>,
}

impl<T> Node<T> {
    pub fn new(value: T) -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(Self {
            value,
            color: Color::Red,
            left: None,
            right: None,
            parent: None,
        }))
    }
}

#[derive(Debug)]
pub struct RedBlackTree<T> {
    pub root: Link<T>,
    pub len: usize,
}

impl<T: Ord> RedBlackTree<T> {
    // ---------- Basics ----------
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

    // ---------- Search / Min / Max (Option A: nodes, not values) ----------
    pub fn contains(&self, value: &T) -> bool {
        self.search_node(value).is_some()
    }

    pub fn min_node(&self) -> Link<T> {
        let r = self.root.clone()?;
        Some(self.minimum_node(r))
    }

    pub fn max_node(&self) -> Link<T> {
        let r = self.root.clone()?;
        Some(self.maximum_node(r))
    }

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

    // ---------- Insert ----------
    pub fn insert(&mut self, value: T) -> bool {
        if self.search_node(&value).is_some() {
            return false;
        }

        let z = Node::new(value);

        if self.root.is_none() {
            z.borrow_mut().color = Color::Black;
            self.root = Some(z);
            self.len += 1;
            return true;
        }

        // BST insert
        let mut y: Link<T> = None;
        let mut x = self.root.clone();

        while let Some(x_rc) = x {
            y = Some(x_rc.clone());

            let go_left = {
                let zb = z.borrow();
                let xb = x_rc.borrow();
                zb.value < xb.value
            };

            x = if go_left {
                x_rc.borrow().left.clone()
            } else {
                x_rc.borrow().right.clone()
            };
        }

        // attach z under y
        if let Some(y_rc) = y {
            z.borrow_mut().parent = Some(Rc::downgrade(&y_rc));

            let go_left = {
                let zb = z.borrow();
                let yb = y_rc.borrow();
                zb.value < yb.value
            };

            if go_left {
                y_rc.borrow_mut().left = Some(z.clone());
            } else {
                y_rc.borrow_mut().right = Some(z.clone());
            }
        }

        self.fix_insert(z);

        if let Some(r) = self.root.as_ref() {
            r.borrow_mut().color = Color::Black;
        }

        self.len += 1;
        true
    }

    fn fix_insert(&mut self, mut z: Rc<RefCell<Node<T>>>) {
        while color_of(&parent(&z)) == Color::Red {
            let p = parent(&z).unwrap();
            let g = grandparent(&z).unwrap();

            if is_left_child(&p) {
                let u = g.borrow().right.clone(); // uncle
                if color_of(&u) == Color::Red {
                    // case 1
                    p.borrow_mut().color = Color::Black;
                    if let Some(u_rc) = u {
                        u_rc.borrow_mut().color = Color::Black;
                    }
                    g.borrow_mut().color = Color::Red;
                    z = g;
                } else {
                    // case 2/3
                    if is_right_child_of(&z, &p) {
                        z = p.clone();
                        self.rotate_left(z.clone());
                    }
                    let p2 = parent(&z).unwrap();
                    let g2 = grandparent(&z).unwrap();
                    p2.borrow_mut().color = Color::Black;
                    g2.borrow_mut().color = Color::Red;
                    self.rotate_right(g2);
                }
            } else {
                // mirror
                let u = g.borrow().left.clone();
                if color_of(&u) == Color::Red {
                    p.borrow_mut().color = Color::Black;
                    if let Some(u_rc) = u {
                        u_rc.borrow_mut().color = Color::Black;
                    }
                    g.borrow_mut().color = Color::Red;
                    z = g;
                } else {
                    if is_left_child_of(&z, &p) {
                        z = p.clone();
                        self.rotate_right(z.clone());
                    }
                    let p2 = parent(&z).unwrap();
                    let g2 = grandparent(&z).unwrap();
                    p2.borrow_mut().color = Color::Black;
                    g2.borrow_mut().color = Color::Red;
                    self.rotate_left(g2);
                }
            }

            if let Some(r) = self.root.as_ref()
                && Rc::ptr_eq(&z, r)
            {
                break;
            }
        }
    }

    // ---------- Remove ----------
    pub fn remove(&mut self, value: &T) -> bool {
        let z = match self.search_node(value) {
            Some(n) => n,
            None => return false,
        };

        let mut y = z.clone();
        let y_original_color = y.borrow().color;

        let x: Link<T>;

        if z.borrow().left.is_none() {
            x = z.borrow().right.clone();
            self.transplant(z.clone(), x.clone());
        } else if z.borrow().right.is_none() {
            x = z.borrow().left.clone();
            self.transplant(z.clone(), x.clone());
        } else {
            let zr = z.borrow().right.clone().unwrap();
            y = self.minimum_node(zr);
            let yoc = y.borrow().color;
            x = y.borrow().right.clone();

            if parent_rc(&y).map(|p| Rc::ptr_eq(&p, &z)).unwrap_or(false) {
                if let Some(xrc) = x.as_ref() {
                    xrc.borrow_mut().parent = Some(Rc::downgrade(&y));
                }
            } else {
                self.transplant(y.clone(), x.clone());
                let zright = z.borrow().right.clone();
                y.borrow_mut().right = zright.clone();
                if let Some(rrc) = zright {
                    rrc.borrow_mut().parent = Some(Rc::downgrade(&y));
                }
            }

            self.transplant(z.clone(), Some(y.clone()));

            let zleft = z.borrow().left.clone();
            y.borrow_mut().left = zleft.clone();
            if let Some(lrc) = zleft {
                lrc.borrow_mut().parent = Some(Rc::downgrade(&y));
            }

            y.borrow_mut().color = z.borrow().color;

            if yoc == Color::Black {
                self.fix_delete(x.clone(), parent_rc(&y));
            }

            self.len -= 1;
            if let Some(r) = self.root.as_ref() {
                r.borrow_mut().color = Color::Black;
            }
            return true;
        }

        if y_original_color == Color::Black {
            self.fix_delete(x.clone(), parent_rc(&y));
        }

        self.len -= 1;
        if let Some(r) = self.root.as_ref() {
            r.borrow_mut().color = Color::Black;
        }
        true
    }

    fn fix_delete(&mut self, mut x: Link<T>, mut parent_hint: Link<T>) {
        while !is_root(&self.root, &x) && color_of(&x) == Color::Black {
            let p = match parent_of_link(&x, &parent_hint) {
                Some(p) => p,
                None => break,
            };

            let x_is_left = match &x {
                Some(xrc) => is_left_child_of(xrc, &p),
                None => p.borrow().left.is_none(),
            };

            let mut w = if x_is_left {
                p.borrow().right.clone()
            } else {
                p.borrow().left.clone()
            };

            // Case 1: sibling red
            if color_of(&w) == Color::Red {
                if let Some(wrc) = w.as_ref() {
                    wrc.borrow_mut().color = Color::Black;
                }
                p.borrow_mut().color = Color::Red;
                if x_is_left {
                    self.rotate_left(p.clone());
                } else {
                    self.rotate_right(p.clone());
                }
                w = if x_is_left {
                    p.borrow().right.clone()
                } else {
                    p.borrow().left.clone()
                };
            }

            // Case 2: sibling black, both children black
            let w_left_black = w
                .as_ref()
                .map(|wrc| color_of(&wrc.borrow().left) == Color::Black)
                .unwrap_or(true);
            let w_right_black = w
                .as_ref()
                .map(|wrc| color_of(&wrc.borrow().right) == Color::Black)
                .unwrap_or(true);

            if w_left_black && w_right_black {
                if let Some(wrc) = w.as_ref() {
                    wrc.borrow_mut().color = Color::Red;
                }
                x = Some(p.clone());
                parent_hint = parent_rc(&p);
            } else {
                // Case 3/4
                if x_is_left {
                    let w_right_black2 = w
                        .as_ref()
                        .map(|wrc| color_of(&wrc.borrow().right) == Color::Black)
                        .unwrap_or(true);
                    if w_right_black2 {
                        if let Some(wrc) = w.as_ref() {
                            if let Some(l) = wrc.borrow().left.as_ref() {
                                l.borrow_mut().color = Color::Black;
                            }
                            wrc.borrow_mut().color = Color::Red;
                            self.rotate_right(wrc.clone());
                        }
                        w = p.borrow().right.clone();
                    }

                    if let Some(wrc) = w.as_ref() {
                        wrc.borrow_mut().color = p.borrow().color;
                        if let Some(r) = wrc.borrow().right.as_ref() {
                            r.borrow_mut().color = Color::Black;
                        }
                    }
                    p.borrow_mut().color = Color::Black;
                    self.rotate_left(p.clone());
                    x = self.root.clone();
                    parent_hint = None;
                } else {
                    let w_left_black2 = w
                        .as_ref()
                        .map(|wrc| color_of(&wrc.borrow().left) == Color::Black)
                        .unwrap_or(true);
                    if w_left_black2 {
                        if let Some(wrc) = w.as_ref() {
                            if let Some(r) = wrc.borrow().right.as_ref() {
                                r.borrow_mut().color = Color::Black;
                            }
                            wrc.borrow_mut().color = Color::Red;
                            self.rotate_left(wrc.clone());
                        }
                        w = p.borrow().left.clone();
                    }

                    if let Some(wrc) = w.as_ref() {
                        wrc.borrow_mut().color = p.borrow().color;
                        if let Some(l) = wrc.borrow().left.as_ref() {
                            l.borrow_mut().color = Color::Black;
                        }
                    }
                    p.borrow_mut().color = Color::Black;
                    self.rotate_right(p.clone());
                    x = self.root.clone();
                    parent_hint = None;
                }
            }
        }

        if let Some(xrc) = x.as_ref() {
            xrc.borrow_mut().color = Color::Black;
        }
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
            Some(p) => {
                if is_left_child_of(&x, &p) {
                    p.borrow_mut().left = Some(y.clone());
                } else {
                    p.borrow_mut().right = Some(y.clone());
                }
            }
        }

        y.borrow_mut().left = Some(x.clone());
        x.borrow_mut().parent = Some(Rc::downgrade(&y));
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
            Some(p) => {
                if is_left_child_of(&x, &p) {
                    p.borrow_mut().left = Some(y.clone());
                } else {
                    p.borrow_mut().right = Some(y.clone());
                }
            }
        }

        y.borrow_mut().right = Some(x.clone());
        x.borrow_mut().parent = Some(Rc::downgrade(&y));
    }

    // ---------- Utilities ----------
    fn search_node(&self, value: &T) -> Link<T> {
        let mut current = self.root.clone();
        while let Some(rc) = current {
            let n = rc.borrow();
            if value == &n.value {
                return Some(rc.clone());
            } else if value < &n.value {
                current = n.left.clone();
            } else {
                current = n.right.clone();
            }
        }
        None
    }

    fn transplant(&mut self, u: Rc<RefCell<Node<T>>>, v: Link<T>) {
        let up: Link<T> = parent_rc(&u);
        let up_weak: ParentLink<T> = up.as_ref().map(Rc::downgrade);

        match up {
            None => {
                self.root = v.clone();
            }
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

    fn minimum_node(&self, mut x: Rc<RefCell<Node<T>>>) -> Rc<RefCell<Node<T>>> {
        loop {
            let left = x.borrow().left.clone();
            match left {
                Some(l) => x = l,
                None => return x,
            }
        }
    }

    fn maximum_node(&self, mut x: Rc<RefCell<Node<T>>>) -> Rc<RefCell<Node<T>>> {
        loop {
            let right = x.borrow().right.clone();
            match right {
                Some(r) => x = r,
                None => return x,
            }
        }
    }
}

/* ---------- small helpers (free fns) ---------- */

fn color_of<T>(n: &Link<T>) -> Color {
    match n {
        Some(rc) => rc.borrow().color,
        None => Color::Black,
    }
}

fn parent_rc<T>(x: &Rc<RefCell<Node<T>>>) -> Link<T> {
    x.borrow().parent.as_ref().and_then(|w| w.upgrade())
}

fn parent<T>(x: &Rc<RefCell<Node<T>>>) -> Link<T> {
    parent_rc(x)
}

fn grandparent<T>(x: &Rc<RefCell<Node<T>>>) -> Link<T> {
    parent_rc(x).and_then(|p| parent_rc(&p))
}

fn is_left_child<T>(p: &Rc<RefCell<Node<T>>>) -> bool {
    parent_rc(p)
        .and_then(|pp| pp.borrow().left.clone().map(|l| Rc::ptr_eq(&l, p)))
        .unwrap_or(false)
}

fn is_left_child_of<T>(x: &Rc<RefCell<Node<T>>>, p: &Rc<RefCell<Node<T>>>) -> bool {
    p.borrow()
        .left
        .as_ref()
        .map(|l| Rc::ptr_eq(l, x))
        .unwrap_or(false)
}

fn is_right_child_of<T>(x: &Rc<RefCell<Node<T>>>, p: &Rc<RefCell<Node<T>>>) -> bool {
    p.borrow()
        .right
        .as_ref()
        .map(|r| Rc::ptr_eq(r, x))
        .unwrap_or(false)
}

fn is_root<T>(root: &Link<T>, x: &Link<T>) -> bool {
    match (root, x) {
        (Some(r), Some(xx)) => Rc::ptr_eq(r, xx),
        (None, None) => true,
        _ => false,
    }
}

fn parent_of_link<T>(x: &Link<T>, parent_hint: &Link<T>) -> Link<T> {
    match x {
        Some(xrc) => parent_rc(xrc),
        None => parent_hint.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_sorted(v: &[i32]) -> bool {
        v.windows(2).all(|w| w[0] <= w[1])
    }

    fn inorder_vals(t: &RedBlackTree<i32>) -> Vec<i32> {
        t.inorder_nodes()
            .into_iter()
            .map(|rc| rc.borrow().value)
            .collect()
    }

    #[test]
    fn test_red_black_ptr_basic_ops() {
        let mut t: RedBlackTree<i32> = RedBlackTree::new();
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
