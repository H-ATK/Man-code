//! 名字解析与类型降级测试。

use l_frontend::parse;
use l_hir::{resolve, Callee, FakeLibraries, HirExprKind, HirStmt, LibraryIndex, NoLibraries};
use l_types::{Target, TyData};

fn run(src: &str) -> l_hir::ResolveResult {
    let parsed = parse(src);
    assert!(
        parsed.diags.is_empty(),
        "语法层不该有诊断: {:#?}",
        parsed.diags
    );
    resolve(&parsed.program, Target::X86_64, &NoLibraries)
}

fn run_with_libs(src: &str, libs: &dyn LibraryIndex) -> l_hir::ResolveResult {
    let parsed = parse(src);
    assert!(parsed.diags.is_empty(), "{:#?}", parsed.diags);
    resolve(&parsed.program, Target::X86_64, libs)
}

fn codes(src: &str) -> Vec<&'static str> {
    let out = run(src);
    out.diags.iter().map(|d| d.code).collect()
}

fn ok(src: &str) -> l_hir::ResolveResult {
    let out = run(src);
    assert!(out.diags.is_empty(), "不该有诊断: {:#?}", out.diags);
    out
}

// ---------------------------------------------------------------- 类型降级

#[test]
fn scalar_types_lower() {
    let out = ok("fn f(a: u32, b: i64, c: bool) {\n}\n");
    let f = out.hir.fn_by_name("f").unwrap();

    assert!(matches!(
        out.types.data(f.params[0].ty),
        TyData::Int {
            signed: false,
            bits: 32
        }
    ));
    assert!(matches!(
        out.types.data(f.params[1].ty),
        TyData::Int {
            signed: true,
            bits: 64
        }
    ));
    assert!(matches!(out.types.data(f.params[2].ty), TyData::Bool));
}

#[test]
fn pointer_and_reference_types_lower() {
    let out = ok("fn f(p: *mut u32, r: &u8) {\n}\n");
    let f = out.hir.fn_by_name("f").unwrap();

    let TyData::Ptr { mutable, inner } = out.types.data(f.params[0].ty) else {
        panic!("应该是指针: {:?}", out.types.data(f.params[0].ty));
    };
    assert!(*mutable);
    assert!(matches!(
        out.types.data(*inner),
        TyData::Int { bits: 32, .. }
    ));

    assert!(matches!(out.types.data(f.params[1].ty), TyData::Ref { .. }));
}

#[test]
fn never_return_type() {
    let out = ok("fn f() ! {\n}\n");
    let f = out.hir.fn_by_name("f").unwrap();
    assert!(matches!(out.types.data(f.ret), TyData::Never));
}

#[test]
fn no_return_type_is_unit() {
    let out = ok("fn f() {\n}\n");
    let f = out.hir.fn_by_name("f").unwrap();
    assert!(matches!(out.types.data(f.ret), TyData::Unit));
}

#[test]
fn named_type_is_rejected_for_now() {
    // struct/enum 还没进类型表：必须明确报错，不能静默当别的类型
    assert_eq!(codes("fn f(x: PanicInfo) {\n}\n"), vec!["E-TYPE-UNKNOWN"]);
}

// ---------------------------------------------------------------- 局部变量

#[test]
fn locals_resolve_in_order() {
    let out = ok("fn f() {\n    let a = 1\n    let b = a\n}\n");
    let f = out.hir.fn_by_name("f").unwrap();

    let HirStmt::Let { local: a, .. } = &f.body.stmts[0] else {
        panic!()
    };
    let HirStmt::Let { init, .. } = &f.body.stmts[1] else {
        panic!()
    };
    let Some(init) = init else { panic!() };
    assert!(matches!(init.kind, HirExprKind::Local(l) if l == *a));
}

#[test]
fn undefined_name_is_reported() {
    assert_eq!(
        codes("fn f() {\n    let a = nope\n}\n"),
        vec!["E-RESOLVE-UNDEFINED"]
    );
}

#[test]
fn use_before_let_is_undefined() {
    // `let b = a` 在 `a` 之前：名字还不存在
    assert_eq!(
        codes("fn f() {\n    let b = a\n    let a = 1\n}\n"),
        vec!["E-RESOLVE-UNDEFINED"]
    );
}

#[test]
fn duplicate_local_is_reported() {
    assert_eq!(
        codes("fn f() {\n    let a = 1\n    let a = 2\n}\n"),
        vec!["E-RESOLVE-DUPLICATE"]
    );
}

#[test]
fn inner_scope_may_shadow() {
    // 内层块可以遮蔽外层（不是重复定义）
    ok("fn f() {\n    let a = 1\n    loop {\n        let a = 2\n    }\n}\n");
}

#[test]
fn parameters_are_in_scope() {
    let out = ok("fn f(a: i64) {\n    let b = a\n}\n");
    let f = out.hir.fn_by_name("f").unwrap();
    let HirStmt::Let { init, .. } = &f.body.stmts[0] else {
        panic!()
    };
    let Some(init) = init else { panic!() };
    assert!(matches!(init.kind, HirExprKind::Local(_)));
}

// ---------------------------------------------------------------- 函数与常量

#[test]
fn same_file_call_resolves() {
    let out = ok("fn g() {\n}\nfn f() {\n    g()\n    g()\n}\n");
    let f = out.hir.fn_by_name("f").unwrap();
    let HirStmt::Semi(expr) = &f.body.stmts[0] else {
        panic!()
    };
    let HirExprKind::Call { callee, .. } = &expr.kind else {
        panic!()
    };
    assert!(matches!(callee, Callee::Fn(_)));
}

#[test]
fn forward_reference_to_function_works() {
    // 先调用后定义
    ok("fn f() {\n    g()\n}\nfn g() {\n}\n");
}

#[test]
fn undefined_function_is_reported() {
    assert_eq!(
        codes("fn f() {\n    nope()\n}\n"),
        vec!["E-RESOLVE-UNDEFINED"]
    );
}

#[test]
fn duplicate_function_is_reported() {
    assert_eq!(
        codes("fn f() {\n}\nfn f() {\n}\n"),
        vec!["E-RESOLVE-DUPLICATE"]
    );
}

#[test]
fn const_is_usable() {
    let out = ok("const N: i64 = 1\nfn f() {\n    let a = N\n}\n");
    let f = out.hir.fn_by_name("f").unwrap();
    let HirStmt::Let { init, .. } = &f.body.stmts[0] else {
        panic!()
    };
    let Some(init) = init else { panic!() };
    assert!(matches!(init.kind, HirExprKind::Const(_)));
}

// ---------------------------------------------------------------- 库

#[test]
fn use_imports_a_library_constant() {
    let libs = FakeLibraries::new(&[("math", &["PI"])]);
    let out = run_with_libs(
        "use math::PI\nconst M: i64 = PI\nfn f() {\n    let a = PI\n}\n",
        &libs,
    );
    assert!(out.diags.is_empty(), "{:#?}", out.diags);

    let f = out.hir.fn_by_name("f").unwrap();
    let HirStmt::Let { init, .. } = &f.body.stmts[0] else {
        panic!()
    };
    let Some(init) = init else { panic!() };
    assert!(matches!(
        &init.kind,
        HirExprKind::LibConst { lib, name } if lib == "math" && name == "PI"
    ));
}

#[test]
fn unknown_library_is_reported() {
    let libs = FakeLibraries::new(&[("math", &["PI"])]);
    let out = run_with_libs("use nope::X\n", &libs);
    let got: Vec<&str> = out.diags.iter().map(|d| d.code).collect();
    assert_eq!(got, vec!["E-LIB-NOT-FOUND"]);
    assert!(
        out.diags[0].help.as_deref().unwrap_or("").contains("math"),
        "报错要列出已知的库"
    );
}

#[test]
fn use_requires_two_segments() {
    assert_eq!(codes("use math\n"), vec!["E-RESOLVE-USE"]);
}

// ---------------------------------------------------------------- 切片

#[test]
fn the_slice_resolves_with_a_library() {
    let libs = FakeLibraries::new(&[("uart", &["init", "put"])]);
    let src = r#"
use uart::init
use uart::put

#[entry]
fn _start() ! {
    init()
    put('M')
    loop {}
}

#[naked]
fn context_switch(old: *mut u32, new: *const u32) {
}
"#;
    let out = run_with_libs(src, &libs);
    assert!(out.diags.is_empty(), "{:#?}", out.diags);

    let f = out.hir.fn_by_name("_start").unwrap();
    assert_eq!(f.attrs, vec!["entry".to_string()]);
    assert!(matches!(out.types.data(f.ret), TyData::Never));
}

// ---------------------------------------------------------------- B4-R2（GAP-25 P0）解析快路径回归

/// B4-R2：作用域预留 / `declare` 单次 `entry`（旧 `contains_key`+`insert` 两次哈希）/ 跳过缺省
/// `local_hints` / 无闭包快路径后：局部解析、重名报错、遮蔽、`W-UNUSED-VARIABLE` 语义保持不变。
/// 60 个 `let`：只读偶数下标（30 个）→ 30 个奇数变量各报一次未使用；`sum` 被读不报；重名仍
/// `E-RESOLVE-DUPLICATE`；下划线开头不报；内层遮蔽仍合法。
#[test]
fn scope_reserve_entry_declare_and_default_hint_skip_keep_semantics() {
    let mut src = String::from("fn f() i64 {\n");
    for i in 0..60 {
        src.push_str(&format!("    let v{i}: i64 = {i}i64\n"));
    }
    src.push_str("    let mut sum: i64 = 0i64\n");
    for i in (0..60).step_by(2) {
        src.push_str(&format!("    sum = sum + v{i}\n"));
    }
    src.push_str("    return sum\n}\n");
    let out = ok(&src);
    let unused: Vec<&str> = out
        .warnings
        .iter()
        .map(|w| w.code)
        .filter(|c| *c == "W-UNUSED-VARIABLE")
        .collect();
    assert_eq!(
        unused.len(),
        30,
        "只应报 30 个未使用（奇数 v_i）：{:#?}",
        out.warnings
    );
    let msgs: Vec<&str> = out.warnings.iter().map(|w| w.message.as_str()).collect();
    for i in (1..60).step_by(2) {
        let needle = format!("`v{i}`");
        assert!(
            msgs.iter().any(|m| m.contains(&needle)),
            "v{i} 应报未使用：{msgs:#?}"
        );
    }
    for i in (0..60).step_by(2) {
        let needle = format!("`v{i}`");
        assert!(
            !msgs.iter().any(|m| m.contains(&needle)),
            "v{i} 被读了不该报未使用：{msgs:#?}"
        );
    }
    assert!(
        !msgs.iter().any(|m| m.contains("`sum`")),
        "sum 被读不该报未使用：{msgs:#?}"
    );

    // 重名（同一作用域）：仍报 E-RESOLVE-DUPLICATE，且不覆盖首个绑定。
    assert_eq!(
        codes("fn f() {\n    let a = 1\n    let a = 2\n}\n"),
        vec!["E-RESOLVE-DUPLICATE"]
    );
    // 下划线开头：故意不用，不报未使用。
    let out = ok("fn f() i64 {\n    let _x: i64 = 1i64\n    return 0i64\n}\n");
    assert!(
        out.warnings.is_empty(),
        "`_x` 不应报未使用：{:#?}",
        out.warnings
    );
    // 内层遮蔽：仍合法（不是重复定义）。
    ok("fn f() {\n    let a: i64 = 1i64\n    loop {\n        let a: i64 = 2i64\n    }\n}\n");
}

/// B4-R2：跳过缺省 `local_hints`（旧每次 `let` 都 `String clone` + `HashMap insert`）后，
/// `local_hints` 的唯一消费者（闭包 `&mut self` 方法调用自动判写）行为不变：
/// `let mut c = C(0)` + 只以 `&mut self` 声明的方法 `c.inc()` → 按 `&mut` 引用捕获（闭包体接收者
/// 为 `Unary{Deref}` 包裹的影子局部）；`let c`（非 mut）→ 不自动判写（接收者仍是普通 `Local`，
/// 留给 checker 报「`&mut self` 方法要求接收者可写（`let mut`）」）。两者的 hint 差异正是旧
/// `{mutable:true}` vs `{mutable:false}`：默认 hint 跳过登记后与旧缺省等价。
#[test]
fn mut_let_hint_still_triggers_mut_capture_and_default_hint_skip_is_safe() {
    let mk = |binding: &str| {
        format!(
            "struct C {{\n    n: i64,\n}}\nimpl C {{\n    fn inc(&mut self) {{\n        self.n = self.n + 1i64\n    }}\n}}\nfn f() i64 {{\n    let {binding} = C(0i64)\n    let g = || -> i64 {{\n        c.inc()\n        return 0i64\n    }}\n    let r: i64 = g()\n    return c.n + r - r\n}}\n"
        )
    };
    let recv_is_deref = |f: &l_hir::HirFn| match &f.body.stmts[0] {
        HirStmt::Semi(e) => match &e.kind {
            HirExprKind::MethodCall { recv, .. } => matches!(recv.kind, HirExprKind::Unary { .. }),
            _ => panic!("闭包体第一条应为方法调用：{:#?}", f.body.stmts[0]),
        },
        _ => panic!("闭包体第一条应为 Semi：{:#?}", f.body.stmts[0]),
    };
    let mut_out = run(&mk("mut c"));
    assert!(
        mut_out.diags.is_empty(),
        "`let mut c` 闭包应能解析：{:#?}",
        mut_out.diags
    );
    let mut_closure = mut_out
        .hir
        .fns
        .iter()
        .find(|f| f.name.starts_with("__closure_"))
        .expect("应有闭包 __closure_*");
    assert!(
        recv_is_deref(mut_closure),
        "`let mut c` 的 `&mut self` 方法调用应触发 `&mut` 捕获（接收者 `*__cap` = Unary）"
    );

    let immut_out = run(&mk("c"));
    assert!(
        immut_out.diags.is_empty(),
        "`let c` 闭包应能解析（可写性由 checker 报）：{:#?}",
        immut_out.diags
    );
    let immut_closure = immut_out
        .hir
        .fns
        .iter()
        .find(|f| f.name.starts_with("__closure_"))
        .expect("应有闭包 __closure_*");
    assert!(
        !recv_is_deref(immut_closure),
        "`let c`（非 mut）不应被自动判写（缺省 hint 与旧缺省等价）：接收者不该被 `*` 包裹"
    );
}
