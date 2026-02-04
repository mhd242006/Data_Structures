#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Color {
    Red,
    Black,
}

#[derive(Debug)]
pub struct Node<T> {
    value: T,
    color: Color,
    left: Option<Box<Node<T>>>,
    right: Option<Box<Node<T>>>,
}

impl<T> Node<T> {
    fn new_red(value: T) -> Self {
        Self {
            value,
            color: Color::Red,
            left: None,
            right: None,
        }
    }
}

#[derive(Debug)]
pub struct RedBlackTree<T> {
    root: Option<Box<Node<T>>>,
    len: usize,
}

impl<T: Ord> RedBlackTree<T> {
    pub fn new() -> Self {
        Self { root: None, len: 0 }
    }

    pub fn is_empty(&self) -> bool {
        self.root.is_none()
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn contains(&self, value: &T) -> bool {
        let mut cur = self.root.as_deref();
        while let Some(n) = cur {
            if value == &n.value {
                return true;
            } else if value < &n.value {
                cur = n.left.as_deref();
            } else {
                cur = n.right.as_deref();
            }
        }
        false
    }

    pub fn min_value(&self) -> Option<&T> {
        let mut cur = self.root.as_deref();
        while let Some(n) = cur {
            if n.left.is_none() {
                return Some(&n.value);
            }
            cur = n.left.as_deref();
        }
        None
    }

    pub fn max_value(&self) -> Option<&T> {
        let mut cur = self.root.as_deref();
        while let Some(n) = cur {
            if n.right.is_none() {
                return Some(&n.value);
            }
            cur = n.right.as_deref();
        }
        None
    }

    pub fn inorder(&self) -> Vec<&T> {
        fn rec<'a, T>(node: &'a Option<Box<Node<T>>>, out: &mut Vec<&'a T>) {
            if let Some(n) = node {
                rec(&n.left, out);
                out.push(&n.value);
                rec(&n.right, out);
            }
        }
        let mut out = Vec::new();
        rec(&self.root, &mut out);
        out
    }

    /// Insert value. Returns true if inserted, false if duplicate.
    pub fn insert(&mut self, value: T) -> bool {
        let (new_root, inserted) = insert_rec(self.root.take(), value);
        self.root = new_root;

        if let Some(r) = self.root.as_mut() {
            r.color = Color::Black;
        }

        if inserted {
            self.len += 1;
        }
        inserted
    }

    /// Remove value. Returns true if removed, false if not found.
    pub fn remove(&mut self, value: &T) -> bool {
        if self.root.is_none() {
            return false;
        }
        if !self.contains(value) {
            return false;
        }

        // If both children of root are black, set root to red to simplify deletes.
        if let Some(r) = self.root.as_mut()
            && !is_red(&r.left)
            && !is_red(&r.right)
        {
            r.color = Color::Red;
        }

        let (new_root, removed) = remove_rec(self.root.take(), value);
        self.root = new_root;

        if let Some(r) = self.root.as_mut() {
            r.color = Color::Black;
        }

        if removed {
            self.len -= 1;
        }
        removed
    }

    /// Optional: Validate RB invariants (good for tests).
    #[allow(dead_code)]
    pub fn validate(&self) -> bool {
        if let Some(r) = self.root.as_ref()
            && r.color != Color::Black
        {
            return false;
        }

        // BST order
        fn is_bst<'a, T: Ord>(
            node: &'a Option<Box<Node<T>>>,
            lo: Option<&'a T>,
            hi: Option<&'a T>,
        ) -> bool {
            match node {
                None => true,
                Some(n) => {
                    if let Some(l) = lo
                        && n.value <= *l
                    {
                        return false;
                    }
                    if let Some(h) = hi
                        && n.value >= *h
                    {
                        return false;
                    }
                    is_bst(&n.left, lo, Some(&n.value)) && is_bst(&n.right, Some(&n.value), hi)
                }
            }
        }

        // No right-leaning red, no consecutive reds
        fn no_bad_reds<T>(node: &Option<Box<Node<T>>>) -> bool {
            match node {
                None => true,
                Some(n) => {
                    if is_red(&n.right) {
                        return false;
                    }
                    if is_red(&n.left) && n.color == Color::Red {
                        return false;
                    }
                    if is_red(&n.right) && n.color == Color::Red {
                        return false;
                    }
                    no_bad_reds(&n.left) && no_bad_reds(&n.right)
                }
            }
        }

        // Black height consistency
        fn black_height<T>(node: &Option<Box<Node<T>>>) -> Option<usize> {
            match node {
                None => Some(1),
                Some(n) => {
                    let lh = black_height(&n.left)?;
                    let rh = black_height(&n.right)?;
                    if lh != rh {
                        return None;
                    }
                    let add = if n.color == Color::Black { 1 } else { 0 };
                    Some(lh + add)
                }
            }
        }

        is_bst(&self.root, None, None)
            && no_bad_reds(&self.root)
            && black_height(&self.root).is_some()
    }
}

/* ---------------- LLRB helpers ---------------- */

fn is_red<T>(node: &Option<Box<Node<T>>>) -> bool {
    matches!(node.as_deref().map(|n| n.color), Some(Color::Red))
}

fn rotate_left<T>(mut h: Box<Node<T>>) -> Box<Node<T>> {
    let mut x = h.right.take().expect("rotate_left requires right child");
    h.right = x.left.take();
    x.left = Some(h);

    x.color = x.left.as_ref().unwrap().color;
    x.left.as_mut().unwrap().color = Color::Red;

    x
}

fn rotate_right<T>(mut h: Box<Node<T>>) -> Box<Node<T>> {
    let mut x = h.left.take().expect("rotate_right requires left child");
    h.left = x.right.take();
    x.right = Some(h);

    x.color = x.right.as_ref().unwrap().color;
    x.right.as_mut().unwrap().color = Color::Red;

    x
}

fn flip_colors<T>(h: &mut Box<Node<T>>) {
    h.color = match h.color {
        Color::Red => Color::Black,
        Color::Black => Color::Red,
    };

    if let Some(l) = h.left.as_mut() {
        l.color = match l.color {
            Color::Red => Color::Black,
            Color::Black => Color::Red,
        };
    }
    if let Some(r) = h.right.as_mut() {
        r.color = match r.color {
            Color::Red => Color::Black,
            Color::Black => Color::Red,
        };
    }
}

fn fix_up<T>(mut h: Box<Node<T>>) -> Box<Node<T>> {
    if is_red(&h.right) && !is_red(&h.left) {
        h = rotate_left(h);
    }
    if is_red(&h.left) {
        let left_left_red = h.left.as_ref().map(|l| is_red(&l.left)).unwrap_or(false);
        if left_left_red {
            h = rotate_right(h);
        }
    }
    if is_red(&h.left) && is_red(&h.right) {
        flip_colors(&mut h);
    }
    h
}

fn insert_rec<T: Ord>(h: Option<Box<Node<T>>>, value: T) -> (Option<Box<Node<T>>>, bool) {
    match h {
        None => (Some(Box::new(Node::new_red(value))), true),
        Some(mut n) => {
            let inserted;
            if value < n.value {
                let (nl, ins) = insert_rec(n.left.take(), value);
                n.left = nl;
                inserted = ins;
            } else if value > n.value {
                let (nr, ins) = insert_rec(n.right.take(), value);
                n.right = nr;
                inserted = ins;
            } else {
                return (Some(n), false);
            }

            let n = fix_up(n);
            (Some(n), inserted)
        }
    }
}

fn move_red_left<T>(mut h: Box<Node<T>>) -> Box<Node<T>> {
    flip_colors(&mut h);
    let right_left_red = h.right.as_ref().map(|r| is_red(&r.left)).unwrap_or(false);

    if right_left_red {
        let right = h.right.take().unwrap();
        h.right = Some(rotate_right(right));
        h = rotate_left(h);
        flip_colors(&mut h);
    }
    h
}

fn move_red_right<T>(mut h: Box<Node<T>>) -> Box<Node<T>> {
    flip_colors(&mut h);
    let left_left_red = h.left.as_ref().map(|l| is_red(&l.left)).unwrap_or(false);

    if left_left_red {
        h = rotate_right(h);
        flip_colors(&mut h);
    }
    h
}

/// حذف کمینه و برگرداندن خود مقدار کمینه (move) + ریشه‌ی جدید
fn delete_min_take<T: Ord>(h: Option<Box<Node<T>>>) -> (Option<Box<Node<T>>>, T) {
    let mut n = h.expect("delete_min_take called on None");

    if n.left.is_none() {
        let val = n.value; // move min
        return (n.right.take(), val);
    }

    if !is_red(&n.left) && !n.left.as_ref().map(|l| is_red(&l.left)).unwrap_or(false) {
        n = move_red_left(n);
    }

    let (new_left, val) = delete_min_take(n.left.take());
    n.left = new_left;
    (Some(fix_up(n)), val)
}

fn remove_rec<T: Ord>(h: Option<Box<Node<T>>>, value: &T) -> (Option<Box<Node<T>>>, bool) {
    let Some(mut n) = h else {
        return (None, false);
    };

    if value < &n.value {
        if n.left.is_some()
            && !is_red(&n.left)
            && !n.left.as_ref().map(|l| is_red(&l.left)).unwrap_or(false)
        {
            n = move_red_left(n);
        }

        let (nl, removed) = remove_rec(n.left.take(), value);
        n.left = nl;
        (Some(fix_up(n)), removed)
    } else {
        if is_red(&n.left) {
            n = rotate_right(n);
        }

        if value == &n.value && n.right.is_none() {
            return (None, true);
        }

        if n.right.is_some()
            && !is_red(&n.right)
            && !n.right.as_ref().map(|r| is_red(&r.left)).unwrap_or(false)
        {
            n = move_red_right(n);
        }

        if value == &n.value {
            // succ = min(right), and delete that min, all in one (move)
            let (new_right, succ) = delete_min_take(n.right.take());
            n.value = succ;
            n.right = new_right;
            (Some(fix_up(n)), true)
        } else {
            let (nr, removed) = remove_rec(n.right.take(), value);
            n.right = nr;
            (Some(fix_up(n)), removed)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_sorted<T: Ord>(v: &[&T]) -> bool {
        v.windows(2).all(|w| w[0] <= w[1])
    }

    #[test]
    fn test_red_black_box_basic_ops() {
        let mut t: RedBlackTree<i32> = RedBlackTree::new();
        assert!(t.is_empty());
        assert_eq!(t.inorder(), Vec::<&i32>::new());
        assert_eq!(t.min_value(), None);
        assert_eq!(t.max_value(), None);

        for &x in &[10, 5, 15, 3, 7, 12, 18, 6, 8, 11, 13] {
            assert!(t.insert(x));
            assert!(t.validate());
        }

        // duplicates
        assert!(!t.insert(10));
        assert!(!t.insert(7));
        assert!(t.validate());

        assert!(t.contains(&12));
        assert!(!t.contains(&999));

        let in1 = t.inorder();
        assert!(is_sorted(&in1));
        assert_eq!(t.min_value().copied(), Some(3));
        assert_eq!(t.max_value().copied(), Some(18));

        // remove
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
