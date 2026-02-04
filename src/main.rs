mod structures;

use std::io::{self, Write};

use structures::hash_table::HashTable;
use structures::heap::{MaxHeap, MinHeap};
use structures::linked_list::LinkedList;
use structures::queue::Queue;
use structures::stack::Stack;

// Box-based trees
use structures::trees::bst::Bst as BoxBST;
use structures::trees::red_black::RedBlackTree as BoxRB;

// Pointer-based trees
use structures::trees_with_pointer::avl::AvlNode as PtrAVL;
use structures::trees_with_pointer::bst::Bst as PtrBST;
use structures::trees_with_pointer::red_black::RedBlackTree as PtrRB;

use crate::structures::trees::avl::Avl;

fn main() {
    loop {
        print_menu();
        let choice = read_usize("Your choice: ");

        match choice {
            1 => demo_stack(),
            2 => demo_queue(),
            3 => demo_linked_list(),
            4 => demo_heaps(),
            5 => demo_hash_table(),
            6 => demo_trees_box(),
            7 => demo_trees_pointer(),
            8 => demo_all_in_one(),
            0 => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid option. Please try again."),
        }

        println!("\n----------------------------------------\n");
    }
}

fn print_menu() {
    println!("====== Data Structures Demo (Full Coverage) ======");
    println!("1) Stack");
    println!("2) Queue");
    println!("3) Doubly Linked List (Rc/Weak)");
    println!("4) Heaps (MaxHeap / MinHeap)");
    println!("5) HashTable (Chaining)");
    println!("6) Trees (Box-based: BST / AVL / Red-Black)");
    println!("7) Trees (Pointer-based: BST / AVL / Red-Black)");
    println!("8) Run ALL demos");
    println!("0) Exit");
}

fn read_usize(prompt: &str) -> usize {
    loop {
        print!("{prompt}");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_err() {
            println!("Input error. Try again.");
            continue;
        }

        match input.trim().parse::<usize>() {
            Ok(v) => return v,
            Err(_) => println!("Please enter a valid number."),
        }
    }
}

fn demo_stack() {
    println!("--- Demo: Stack ---");
    let mut s = Stack::new(3);

    println!("is_empty: {}", s.is_empty());
    println!("len: {}", s.len());
    println!("is_full: {}", s.is_full());

    println!("push 10 -> {:?}", s.push(10));
    println!("push 20 -> {:?}", s.push(20));
    println!("peek -> {:?}", s.peek());
    println!("len -> {}", s.len());

    println!("push 30 -> {:?}", s.push(30));
    println!("is_full: {}", s.is_full());

    println!("push 40 (overflow) -> {:?}", s.push(40));
    println!("pop -> {:?}", s.pop());
    println!("pop -> {:?}", s.pop());
    println!("pop -> {:?}", s.pop());
    println!("pop (underflow) -> {:?}", s.pop());

    println!("clear()");
    s.clear();
    println!("is_empty: {}", s.is_empty());
    println!("peek (empty) -> {:?}", s.peek());

    // size=0 edge
    let mut s0 = Stack::new(0);
    println!("Stack(size=0) push -> {:?}", s0.push(1));
    println!("Stack(size=0) pop -> {:?}", s0.pop());
}

fn demo_queue() {
    println!("--- Demo: Queue (guard slot circular buffer) ---");

    let mut q = Queue::new(5); // effective capacity = 4
    println!("capacity: {}", q.capacity());
    println!("is_empty: {}", q.is_empty());
    println!("is_full: {}", q.is_full());
    println!("len: {}", q.len());

    println!("enqueue 10 -> {:?}", q.enqueue(10));
    println!("enqueue 20 -> {:?}", q.enqueue(20));
    println!("enqueue 30 -> {:?}", q.enqueue(30));
    println!("peek_front -> {:?}", q.peek_front());
    println!("len -> {}", q.len());

    println!("dequeue -> {:?}", q.dequeue());
    println!("dequeue -> {:?}", q.dequeue());
    println!("peek_front -> {:?}", q.peek_front());
    println!("len -> {}", q.len());

    println!("enqueue 40 -> {:?}", q.enqueue(40));
    println!("enqueue 50 -> {:?}", q.enqueue(50));
    println!("enqueue 60 -> {:?}", q.enqueue(60));
    println!("is_full -> {}", q.is_full());
    println!("enqueue 70 (overflow) -> {:?}", q.enqueue(70));

    while !q.is_empty() {
        println!("dequeue -> {:?}", q.dequeue());
    }
    println!("is_empty -> {}", q.is_empty());

    println!("clear()");
    q.clear();
    println!("len -> {}", q.len());
    println!("peek_front (empty) -> {:?}", q.peek_front());

    // size=0 edge
    let mut q0 = Queue::new(0);
    println!("Queue(size=0) is_full -> {}", q0.is_full());
    println!("Queue(size=0) enqueue -> {:?}", q0.enqueue(1));
    println!("Queue(size=0) dequeue -> {:?}", q0.dequeue());
}

fn demo_linked_list() {
    println!("--- Demo: Doubly Linked List ---");
    let mut list = LinkedList::new();

    println!("is_empty: {}", list.is_empty());

    list.push_back(1);
    list.push_back(2);
    list.push_front(0);

    println!("search(2): {}", list.search(&2));
    println!("search(99): {}", list.search(&99));

    println!("pop_front -> {:?}", list.pop_front());
    println!("pop_back -> {:?}", list.pop_back());
    println!("pop_front -> {:?}", list.pop_front());
    println!("pop_back (empty) -> {:?}", list.pop_back());

    println!("is_empty: {}", list.is_empty());

    // refill
    list.push_front(10);
    list.push_back(20);
    println!("search(10): {}", list.search(&10));
    println!("search(20): {}", list.search(&20));
}

fn demo_heaps() {
    println!("--- Demo: Heaps ---");

    println!("MaxHeap:");
    let mut maxh = MaxHeap::new();
    println!("is_empty: {}", maxh.is_empty());
    println!("len: {}", maxh.len());
    println!("peek (empty) -> {:?}", maxh.peek());

    maxh.push(10);
    maxh.push(5);
    maxh.push(20);
    println!("peek -> {:?}", maxh.peek());
    println!("len -> {}", maxh.len());
    println!("pop -> {:?}", maxh.pop());
    println!("pop -> {:?}", maxh.pop());
    println!("pop -> {:?}", maxh.pop());
    println!("pop (empty) -> {:?}", maxh.pop());
    println!("clear()");
    maxh.clear();
    println!("is_empty: {}", maxh.is_empty());

    println!("\nMinHeap:");
    let mut minh = MinHeap::new();
    println!("is_empty: {}", minh.is_empty());
    println!("len: {}", minh.len());
    println!("peek (empty) -> {:?}", minh.peek());

    minh.push(10);
    minh.push(5);
    minh.push(20);
    println!("peek -> {:?}", minh.peek());
    println!("len -> {}", minh.len());
    println!("pop -> {:?}", minh.pop());
    println!("pop -> {:?}", minh.pop());
    println!("pop -> {:?}", minh.pop());
    println!("pop (empty) -> {:?}", minh.pop());
    println!("clear()");
    minh.clear();
    println!("is_empty: {}", minh.is_empty());
}

fn demo_hash_table() {
    println!("--- Demo: HashTable ---");

    let mut ht = HashTable::new(2);
    println!("is_empty: {}", ht.is_empty());
    println!("len: {}", ht.len());
    println!("load_factor: {:.2}", ht.load_factor());

    println!(
        "insert key1 -> {:?}",
        ht.insert("key1".to_string(), "value1".to_string())
    );
    println!(
        "insert key2 -> {:?}",
        ht.insert("key2".to_string(), "value2".to_string())
    );
    println!("get key1 -> {:?}", ht.get(&"key1".to_string()));
    println!("get missing -> {:?}", ht.get(&"missing".to_string()));

    println!(
        "insert key1 overwrite -> {:?}",
        ht.insert("key1".to_string(), "value3".to_string())
    );
    println!("get key1 -> {:?}", ht.get(&"key1".to_string()));

    println!("remove key2 -> {:?}", ht.remove(&"key2".to_string()));
    println!("remove key2 again -> {:?}", ht.remove(&"key2".to_string()));
    println!("len -> {}", ht.len());
    println!("is_empty -> {}", ht.is_empty());

    // force resize
    ht.insert("keyA".to_string(), "A".to_string());
    ht.insert("keyB".to_string(), "B".to_string());
    ht.insert("keyC".to_string(), "C".to_string());
    ht.insert("keyD".to_string(), "D".to_string());
    println!("after inserts len -> {}", ht.len());
    println!("load_factor -> {:.2}", ht.load_factor());
    println!("get keyD -> {:?}", ht.get(&"keyD".to_string()));
}

fn demo_trees_box() {
    println!("--- Demo: Trees (Box-based) ---");
    demo_box_bst();
    println!("--------------------");
    demo_box_avl();
    println!("--------------------");
    demo_box_rb();
}

fn demo_box_bst() {
    println!("Box BST:");
    let mut t = BoxBST::new();
    println!("is_empty: {}", t.is_empty());
    println!("len: {}", t.len());
    println!("height: {:?}", t.height());

    for &x in &[10, 5, 15, 3, 7, 12, 18, 6, 8] {
        t.insert(x);
    }

    println!("contains 7 -> {}", t.contains(&7));
    println!("contains 999 -> {}", t.contains(&999));
    println!("min -> {:?}", t.min_value());
    println!("max -> {:?}", t.max_value());
    println!("inorder -> {:?}", t.inorder());
    println!("height -> {:?}", t.height());

    // remove cases (your remove is void; we call it anyway)
    t.remove(&6);
    t.remove(&10);
    t.remove(&999);
    println!("after removes inorder -> {:?}", t.inorder());
    println!("len -> {}", t.len());
}

fn demo_box_avl() {
    println!("Box AVL:");
    let mut t = Avl::new();
    println!("is_empty: {}", t.is_empty());
    println!("len: {}", t.len());

    for &x in &[10, 5, 15, 3, 7, 12, 18, 6, 8, 11, 13] {
        println!("insert {x} -> {}", t.insert(x));
    }
    println!("insert duplicate 10 -> {}", t.insert(10));

    println!("contains 12 -> {}", t.contains(&12));
    println!("min -> {:?}", t.min_value());
    println!("max -> {:?}", t.max_value());
    println!("inorder -> {:?}", t.inorder());

    println!("remove 6 -> {}", t.remove(&6));
    println!("remove 10 -> {}", t.remove(&10));
    println!("remove missing -> {}", t.remove(&999));
    println!("after removes inorder -> {:?}", t.inorder());
    println!("len -> {}", t.len());
}

fn demo_box_rb() {
    println!("Box Red-Black:");
    let mut t = BoxRB::new();
    println!("is_empty: {}", t.is_empty());
    println!("len: {}", t.len());

    for &x in &[10, 5, 15, 3, 7, 12, 18, 6, 8, 11, 13] {
        println!("insert {x} -> {}", t.insert(x));
    }
    println!("insert duplicate 10 -> {}", t.insert(10));

    println!("contains 12 -> {}", t.contains(&12));
    println!("min -> {:?}", t.min_value());
    println!("max -> {:?}", t.max_value());
    println!("inorder -> {:?}", t.inorder());

    println!("remove 6 -> {}", t.remove(&6));
    println!("remove 10 -> {}", t.remove(&10));
    println!("remove missing -> {}", t.remove(&999));
    println!("after removes inorder -> {:?}", t.inorder());
    println!("len -> {}", t.len());
}

fn demo_trees_pointer() {
    println!("--- Demo: Trees (Pointer-based) ---");
    demo_ptr_bst();
    println!("--------------------");
    demo_ptr_avl();
    println!("--------------------");
    demo_ptr_rb();
}

fn demo_ptr_bst() {
    println!("Pointer BST:");
    let mut t = PtrBST::new();
    println!("is_empty: {}", t.is_empty());
    println!("len: {}", t.len());

    for &x in &[10, 5, 15, 3, 7, 12, 18, 6, 8] {
        println!("insert {x} -> {}", t.insert(x));
    }
    println!("insert duplicate 10 -> {}", t.insert(10));

    println!("contains 7 -> {}", t.contains(&7));
    println!("min -> {:?}", t.min_node().map(|rc| rc.borrow().value));
    println!("max -> {:?}", t.max_node().map(|rc| rc.borrow().value));
    println!("inorder -> {:?}", t.inorder_nodes());

    println!("remove 6 -> {}", t.remove(&6));
    println!("remove 10 -> {}", t.remove(&10));
    println!("remove missing -> {}", t.remove(&999));
    println!("after removes inorder -> {:?}", t.inorder_nodes());
    println!("len -> {}", t.len());
    println!("clear()");
    t.clear();
    println!("is_empty -> {}", t.is_empty());
}

fn demo_ptr_avl() {
    println!("Pointer AVL:");
    let mut t = PtrAVL::new();
    println!("is_empty: {}", t.is_empty());
    println!("len: {}", t.len());

    for &x in &[10, 5, 15, 3, 7, 12, 18, 6, 8, 11, 13] {
        println!("insert {x} -> {}", t.insert(x));
    }
    println!("insert duplicate 10 -> {}", t.insert(10));

    println!("contains 12 -> {}", t.contains(&12));
    println!("min -> {:?}", t.min_node());
    println!("max -> {:?}", t.max_node());
    println!("inorder -> {:?}", t.inorder_nodes());

    println!("remove 6 -> {}", t.remove(&6));
    println!("remove 10 -> {}", t.remove(&10));
    println!("remove missing -> {}", t.remove(&999));
    println!("after removes inorder -> {:?}", t.inorder_nodes());
    println!("len -> {}", t.len());
    println!("clear()");
    t.clear();
    println!("is_empty -> {}", t.is_empty());
}

fn demo_ptr_rb() {
    println!("Pointer Red-Black:");
    let mut t = PtrRB::new();
    println!("is_empty: {}", t.is_empty());
    println!("len: {}", t.len());

    for &x in &[10, 5, 15, 3, 7, 12, 18, 6, 8, 11, 13] {
        println!("insert {x} -> {}", t.insert(x));
    }
    println!("insert duplicate 10 -> {}", t.insert(10));

    println!("contains 12 -> {}", t.contains(&12));
    println!("min -> {:?}", t.min_node().map(|rc| rc.borrow().value));
    println!("max -> {:?}", t.max_node().map(|rc| rc.borrow().value));
    println!("inorder -> {:?}", t.inorder_nodes());

    println!("remove 6 -> {}", t.remove(&6));
    println!("remove 10 -> {}", t.remove(&10));
    println!("remove missing -> {}", t.remove(&999));
    println!("after removes inorder -> {:?}", t.inorder_nodes());
    println!("len -> {}", t.len());
    println!("clear()");
    t.clear();
    println!("is_empty -> {}", t.is_empty());
}

fn demo_all_in_one() {
    demo_stack();
    println!("----------------------------------------");
    demo_queue();
    println!("----------------------------------------");
    demo_linked_list();
    println!("----------------------------------------");
    demo_heaps();
    println!("----------------------------------------");
    demo_hash_table();
    println!("----------------------------------------");
    demo_trees_box();
    println!("----------------------------------------");
    demo_trees_pointer();
}
