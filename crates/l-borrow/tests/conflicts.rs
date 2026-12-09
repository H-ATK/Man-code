//! 冲突判定测试：设计文档 §3 的每一行都要有一个用例。

use l_borrow::{conflicts, explain, Borrow, BorrowKind, BorrowSet, RegisterResult, Segment};

fn shared(root: u32, path: Vec<Segment>) -> Borrow {
    Borrow::new(root, path, BorrowKind::Shared, 0, "s")
}

fn mut_borrow(root: u32, path: Vec<Segment>) -> Borrow {
    Borrow::new(root, path, BorrowKind::Mut, 0, "s")
}

fn field(name: &str) -> Segment {
    Segment::Field(name.to_string())
}

// ---------------------------------------------------------------- 不冲突

#[test]
fn two_shared_borrows_do_not_conflict() {
    let a = shared(0, vec![]);
    let b = shared(0, vec![]);
    assert!(!conflicts(&a, &b));
}

#[test]
fn different_roots_never_conflict() {
    let a = mut_borrow(0, vec![]);
    let b = mut_borrow(1, vec![]);
    assert!(!conflicts(&a, &b), "不同变量互不影响");
}

#[test]
fn disjoint_fields_do_not_conflict() {
    // 字段级拆分：这是 L3 存在的理由之一
    let a = mut_borrow(0, vec![field("x")]);
    let b = mut_borrow(0, vec![field("y")]);
    assert!(!conflicts(&a, &b), "&mut s.x 与 &mut s.y 必须能共存");
}

#[test]
fn shared_on_one_field_and_mut_on_another_do_not_conflict() {
    let a = shared(0, vec![field("x")]);
    let b = mut_borrow(0, vec![field("y")]);
    assert!(!conflicts(&a, &b));
}

// ---------------------------------------------------------------- 冲突

#[test]
fn shared_whole_conflicts_with_mut_field() {
    let a = shared(0, vec![]);
    let b = mut_borrow(0, vec![field("x")]);
    assert!(conflicts(&a, &b), "整块共享借用覆盖了字段");
}

#[test]
fn mut_whole_conflicts_with_mut_field() {
    let a = mut_borrow(0, vec![]);
    let b = mut_borrow(0, vec![field("x")]);
    assert!(conflicts(&a, &b));
}

#[test]
fn same_field_shared_and_mut_conflict() {
    let a = shared(0, vec![field("x")]);
    let b = mut_borrow(0, vec![field("x")]);
    assert!(conflicts(&a, &b));
}

#[test]
fn two_mut_on_same_place_conflict() {
    let a = mut_borrow(0, vec![field("x")]);
    let b = mut_borrow(0, vec![field("x")]);
    assert!(conflicts(&a, &b));
}

#[test]
fn nested_field_is_covered_by_parent() {
    let a = mut_borrow(0, vec![field("a")]);
    let b = shared(0, vec![field("a"), field("b")]);
    assert!(conflicts(&a, &b), "&mut s.a 覆盖 s.a.b");
}

// ---------------------------------------------------------------- 保守选择

#[test]
fn index_does_not_distinguish_positions() {
    // v1 保守：下标值不参与判定
    let a = mut_borrow(0, vec![Segment::Index]);
    let b = mut_borrow(0, vec![Segment::Index]);
    assert!(conflicts(&a, &b), "v1 不区分 a[0] 与 a[1]");
}

#[test]
fn deref_does_not_distinguish_pointers() {
    let a = mut_borrow(0, vec![Segment::Deref]);
    let b = mut_borrow(1, vec![Segment::Deref]);
    // 不同根，不冲突（各自是不同变量）
    assert!(!conflicts(&a, &b));
    // 同根则冲突
    let c = mut_borrow(0, vec![Segment::Deref]);
    assert!(conflicts(&a, &c));
}

// ---------------------------------------------------------------- 集合

#[test]
fn register_and_release() {
    let mut set = BorrowSet::new();
    assert!(set.is_empty());

    let b = Borrow::new(0, vec![], BorrowKind::Shared, 0, "s");
    assert!(matches!(set.register(b), RegisterResult::Ok));
    assert_eq!(set.len(), 1);

    // 冲突的不登记
    let c = Borrow::new(0, vec![], BorrowKind::Mut, 0, "s");
    assert!(matches!(set.register(c), RegisterResult::Conflict { .. }));
    assert_eq!(set.len(), 1, "冲突的借用不该进集合");

    // 最外层（深度 0）结束 → 全部释放
    set.release_scope(0);
    assert!(set.is_empty());
}

#[test]
fn release_only_drops_the_right_scope() {
    let mut set = BorrowSet::new();
    set.register(Borrow::new(1, vec![], BorrowKind::Shared, 0, "outer"));
    set.register(Borrow::new(2, vec![], BorrowKind::Shared, 1, "inner"));
    assert_eq!(set.len(), 2);

    // 内层（深度 1）结束：只释放它登记的那条
    set.release_scope(1);
    assert_eq!(set.len(), 1);
    assert_eq!(set.active()[0].label, "outer");
}

// ---------------------------------------------------------------- 诊断文本

#[test]
fn explain_says_what_conflicts() {
    let a = Borrow::new(0, vec![field("x")], BorrowKind::Mut, 0, "s");
    let b = Borrow::new(0, vec![field("x")], BorrowKind::Shared, 0, "s");
    let text = explain(&a, &b).expect("应该冲突");
    assert!(text.contains("&mut s.x"), "{text}");
    assert!(text.contains("&s.x"), "{text}");
}

#[test]
fn render_is_readable() {
    let b = Borrow::new(0, vec![field("a"), field("b")], BorrowKind::Mut, 0, "s");
    assert_eq!(b.render(), "&mut s.a.b");

    let c = Borrow::new(
        0,
        vec![Segment::Deref, field("v")],
        BorrowKind::Shared,
        0,
        "p",
    );
    assert_eq!(c.render(), "&p.*.v");
}
