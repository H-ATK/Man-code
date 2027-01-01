//! GAP-25（第 159–171 轮）：编译器正确性 conformance。
//!
//! 覆盖六类证据（都在 `check.cmd` 里跑，不是 `#[ignore]` 长跑）：
//! 1. **语义 conformance 矩阵**：108 个语言特性用例（核心 39 + 第 164 轮扩展 61 + 第 229 轮 Vec/owned 扩展 8），
//!    每个 `-O0/-O1/-O2/-O3/-Os` 各跑一次，
//!    **stdout 必须与期望完全一致、退出码 0、五个优化级输出逐字节相同**；
//! 2. **负例 conformance**：118 个必须被拒的用例（核心 34 + 第 164 轮扩展 77 + 第 229 轮 7；
//!    类型/借用/移动/能力/并发/ISR/域/属性/格式/匹配/trait/原子规则），
//!    `--check` 必须失败且报出预期诊断码；
//! 3. **Man↔C 差分 smoke**：6 个纯整数/分支/循环程序**十路**退出码一致（Man/clang × `-O0/-O1/-O2/-O3/-Os`；
//!    R39 起含 `-Os`；新一批 R3 起含 `-O1/-O3`）；第 166 轮新增 2 个打印程序，Man `-O0/-O1/-O2/-O3/-Os` 与
//!    clang 五档**十路 stdout + 退出码**一致并等于手算期望
//!    （H2 差分的最小常驻集；H2 长跑仍是 `#[ignore]` + 夜间脚本）；
//! 4. **IR/MIR 确定性 + 可复现产物**：同一输入多次 `--emit-ir`/`--emit-mir` 逐字节相同；
//!    宿主 exe（`-O0`/`-O2`，Windows `/Brepro`；**第 165 轮起 `-g` 也可复现**）与
//!    **freestanding 内核镜像/裸内核 ELF** 两次构建逐字节相同；
//! 5. **多目标 smoke**：7 个 target 在 `-O0/-O1/-O2/-O3/-Os` 五档都能出 IR 且含 target triple；
//!    `-O2` 二次发射逐字节相同；
//! 6. **目标机运行（QEMU）**：第 167 轮加 aarch64/riscv64/riscv32 × `-O0/-O2` 实跑同一计算
//!    程序，串口输出必须等于计算期望；**R11 起五档 `-O0/-O1/-O2/-O3/-Os`（15 次）**；仍不是真机，
//!    缺 QEMU 时如实跳过并打印 `target_runs=0`。
//! 7. **系统分组（第 171 轮；第 229 轮扩到 226 例）**：226 例按 `docs/l9.5/conformance-groups.json` 的 9 类前缀税则
//!    分组（capability/concurrency/borrow/abi/pattern/control/aggregate/tooling/type）；
//!    5 个套件各打印一行 `CONFORMANCE_GROUPS`，未匹配任一类别即测试失败；报告脚本汇总并校验
//!    `min_total`。
//!
//! 历史 P0 错编译探针在 `tests/miscompile_probes.rs`（第 163 轮）。
//! 第 164 轮扩量抓到并修复：f32↔f64 的 `as` 发非法 `bitcast`（P0；改为 fpext/fptrunc，
//! 见 `l-codegen-llvm/src/emit.rs` 的 `int_bits` 与 `checks::float_width_casts_emit_fpext_and_fptrunc`）、
//! 重复结构体字段未被拒绝（`l-hir/src/resolve.rs::fill_struct_decl` +
//! `checks::duplicate_struct_fields_are_rejected`）。
//! 规模已到 ≥200（第 229 轮起 108 正 + 118 负 = 226）；第 164 轮补探针 P0-20/21（7 测试；P0-24 由 l-mir 回归覆盖），
//! 第 165 轮修 `-g` 宿主 exe 可复现（Windows `/debug:none` + `/debug:dwarf`，见本文件
//! `host_debug_executable_build_is_reproducible`）；第 166 轮加 H2 stdout 差分、多目标五档，
//! 并在 5 个用例组测试打印 `CONFORMANCE_INVENTORY` 供 `scripts/conformance-report.ps1` 汇总
//! （证据报告 `docs/l9.5/conformance-report.json`）；第 167 轮加目标机 QEMU 运行，并打印
//! `CONFORMANCE_INVENTORY target_runs=...`；第 169–171 轮补机器可读文法/判定规则、失败最小化归档、
//! parser 代表样本、系统分组；仍缺真机、CI 实跑、Linux/ELF 宿主产物哈希、证据进 CI、
//! parser 与文法完整等价性。
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Duration;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn workdir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("lanc-conformance-{tag}"));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建 conformance 临时目录");
    d
}

fn find_tool(name: &str) -> Option<PathBuf> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Ok(path) = std::env::var("PATH") {
        dirs.extend(std::env::split_paths(&path));
    }
    if let Ok(home) = std::env::var("USERPROFILE") {
        dirs.push(PathBuf::from(&home).join("llvm").join("bin"));
    }
    for dir in dirs {
        for candidate in [dir.join(format!("{name}.exe")), dir.join(name)] {
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

/// QEMU 不在 `find_tool` 的 LLVM 搜索路径里：先查 PATH，再查 Windows 默认安装目录。
fn find_qemu(name: &str) -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(path) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path) {
            candidates.push(dir.join(format!("{name}.exe")));
            candidates.push(dir.join(name));
        }
    }
    candidates.push(PathBuf::from(format!(r"C:\Program Files\qemu\{name}.exe")));
    candidates.into_iter().find(|p| p.is_file())
}

/// 已知环境 flake：杀软/并发会锁住刚生成的 exe，lld-link 报 permission denied。
/// 只对这条**特定**错误重试（最多 3 次，间隔 300ms）；其它链接失败照常暴露。
fn transient_link_failure(stderr: &str) -> bool {
    stderr.contains("permission denied")
        && (stderr.contains("lld-link")
            || stderr.contains("failed to write output")
            || stderr.contains("unable to remove file"))
}

fn run_with_link_retry(build: impl Fn() -> Command) -> std::process::Output {
    let mut attempt = 0;
    loop {
        let out = build().output().expect("启动命令");
        if attempt < 3 && transient_link_failure(&String::from_utf8_lossy(&out.stderr)) {
            attempt += 1;
            std::thread::sleep(Duration::from_millis(300));
            continue;
        }
        return out;
    }
}

const HEADER: &str = "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n";

/// 第 171 轮：conformance 用例的系统分组税则（按 `categories` 顺序做名字前缀匹配）。
/// 未匹配任何类别的用例直接失败；每套件打印一行 `CONFORMANCE_GROUPS` 供报告聚合。
struct ConformanceGroup {
    id: String,
    prefixes: Vec<String>,
}

fn load_conformance_groups() -> Vec<ConformanceGroup> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("docs")
        .join("l9.5")
        .join("conformance-groups.json");
    let src = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("读不到分组税则 {}：{e}", path.display()));
    let v: serde_json::Value =
        serde_json::from_str(&src).unwrap_or_else(|e| panic!("分组税则 JSON 解析失败：{e}"));
    assert_eq!(v["schema"], 1, "分组税则 schema 必须为 1");
    let cats = v["categories"].as_array().expect("categories 必须是数组");
    assert!(cats.len() >= 8, "分组税则类别太少：{}", cats.len());
    cats.iter()
        .map(|c| ConformanceGroup {
            id: c["id"].as_str().expect("缺 id").to_string(),
            prefixes: c["prefixes"]
                .as_array()
                .expect("缺 prefixes")
                .iter()
                .map(|p| p.as_str().expect("prefix 必须是字符串").to_string())
                .collect(),
        })
        .collect()
}

fn report_case_groups<'a>(kind: &str, suite: &str, names: impl Iterator<Item = &'a str>) {
    let groups = load_conformance_groups();
    let mut counts = vec![0usize; groups.len()];
    let mut total = 0usize;
    let mut unmatched: Vec<String> = Vec::new();
    for name in names {
        total += 1;
        let mut hit = None;
        for (i, g) in groups.iter().enumerate() {
            if g.prefixes.iter().any(|p| name.starts_with(p)) {
                hit = Some(i);
                break;
            }
        }
        match hit {
            Some(i) => counts[i] += 1,
            None => unmatched.push(name.to_string()),
        }
    }
    assert!(
        unmatched.is_empty(),
        "{kind}/{suite} 有未分组用例（需在 docs/l9.5/conformance-groups.json 增补前缀）：{unmatched:?}"
    );
    let mut line = format!("CONFORMANCE_GROUPS kind={kind} suite={suite} total={total}");
    for (g, c) in groups.iter().zip(counts.iter()) {
        line.push_str(&format!(" {}={}", g.id, c));
    }
    println!("{line}");
}

/// 语义 conformance 用例：`(名字, 源码主体, 期望 stdout)`。
///
/// 每个主体都自带 `#[panic_handler]` 之后的内容（含 `main`），期望 stdout 是不带换行的值。
fn conformance_cases() -> Vec<(&'static str, &'static str, &'static str)> {
    vec![
        (
            "arith_precedence",
            "fn main() i64 {\n    let a = 2i64 + 3i64 * 4i64 - 6i64 / 2i64\n    let b = a % 5i64\n    print(\"@{b}\")\n    return 0i64\n}\n",
            "1",
        ),
        (
            "while_sum",
            "fn main() i64 {\n    let mut i = 1i64\n    let mut s = 0i64\n    while i <= 10i64 {\n        s = s + i\n        i = i + 1i64\n    }\n    print(\"@{s}\")\n    return 0i64\n}\n",
            "55",
        ),
        (
            "for_range_sum",
            "fn main() i64 {\n    let mut s = 0i64\n    for i in 0i64..10i64 {\n        s = s + i\n    }\n    print(\"@{s}\")\n    return 0i64\n}\n",
            "45",
        ),
        (
            "for_continue_break",
            "fn main() i64 {\n    let mut s = 0i64\n    for i in 1i64..20i64 {\n        if i % 2i64 == 0i64 {\n            continue\n        }\n        if i > 15i64 {\n            break\n        }\n        s = s + i\n    }\n    print(\"@{s}\")\n    return 0i64\n}\n",
            "64",
        ),
        (
            "recursion_factorial",
            "fn fact(n: i64) i64 {\n    if n <= 1i64 {\n        return 1i64\n    }\n    return n * fact(n - 1i64)\n}\nfn main() i64 {\n    print(\"@{fact(6i64)}\")\n    return 0i64\n}\n",
            "720",
        ),
        (
            "fib_loop",
            "fn main() i64 {\n    let mut a = 0i64\n    let mut b = 1i64\n    let mut i = 0i64\n    while i < 10i64 {\n        let t = a + b\n        a = b\n        b = t\n        i = i + 1i64\n    }\n    print(\"@{a}\")\n    return 0i64\n}\n",
            "55",
        ),
        (
            "struct_field_mutate",
            "struct P {\n    x: i64,\n    y: i64,\n}\nfn main() i64 {\n    let mut p = P(3i64, 4i64)\n    p.x = p.x + p.y\n    print(\"@{p.x * p.y}\")\n    return 0i64\n}\n",
            "28",
        ),
        (
            "enum_match_payload",
            "enum E {\n    A,\n    B(i64),\n    C(i64, i64),\n}\nfn val(e: E) i64 {\n    return match e {\n        E::A => 1i64,\n        E::B(x) => x,\n        E::C(x, y) => x + y,\n    }\n}\nfn main() i64 {\n    print(\"@{val(E::A) + val(E::B(7i64)) + val(E::C(2i64, 3i64))}\")\n    return 0i64\n}\n",
            "13",
        ),
        (
            "array_for_each_sum",
            "fn main() i64 {\n    let a = [1i64, 2i64, 3i64, 4i64, 5i64]\n    let mut s = 0i64\n    for x in a {\n        s = s + x\n    }\n    print(\"@{s}\")\n    return 0i64\n}\n",
            "15",
        ),
        (
            "slice_param_sum",
            "fn sum(xs: &[i64]) i64 {\n    let mut s = 0i64\n    for x in xs {\n        s = s + x\n    }\n    return s\n}\nfn main() i64 {\n    let a = [1i64, 2i64, 3i64, 4i64]\n    print(\"@{sum(&a)}\")\n    return 0i64\n}\n",
            "10",
        ),
        (
            "vec_push_for_each_sum",
            "fn main() i64 {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 10i64)\n    vec_push(v, 20i64)\n    vec_push(v, 30i64)\n    let mut s = 0i64\n    for x in v {\n        s = s + x\n    }\n    print(\"@{s}\")\n    return 0i64\n}\n",
            "60",
        ),
        (
            "closure_capture",
            "fn main() i64 {\n    let n = 10i64\n    let c = |x: i64| -> i64 {\n        return x + n\n    }\n    print(\"@{c(5i64)}\")\n    return 0i64\n}\n",
            "15",
        ),
        (
            "fn_pointer_call",
            "fn add1(x: i64) i64 {\n    return x + 1i64\n}\nfn main() i64 {\n    let f: fn(i64) -> i64 = add1\n    print(\"@{f(41i64)}\")\n    return 0i64\n}\n",
            "42",
        ),
        (
            "trait_static_dispatch",
            "trait Area {\n    fn area(&self) i64\n}\nstruct Sq {\n    s: i64,\n}\nimpl Area for Sq {\n    fn area(&self) i64 {\n        return self.s * self.s\n    }\n}\nfn main() i64 {\n    let q = Sq(5i64)\n    print(\"@{q.area()}\")\n    return 0i64\n}\n",
            "25",
        ),
        (
            "dyn_trait_dispatch",
            "trait Shape {\n    fn area(&self) i64\n}\nstruct Circle {\n    r: i64,\n}\nimpl Shape for Circle {\n    fn area(&self) i64 {\n        return self.r * self.r\n    }\n}\nstruct Square {\n    s: i64,\n}\nimpl Shape for Square {\n    fn area(&self) i64 {\n        return self.s * self.s\n    }\n}\nfn measure(x: &dyn Shape) i64 {\n    return x.area()\n}\nfn main() i64 {\n    let c = Circle(3i64)\n    let s = Square(4i64)\n    print(\"@{measure(&c as &dyn Shape) + measure(&s as &dyn Shape)}\")\n    return 0i64\n}\n",
            "25",
        ),
        (
            "result_match",
            "fn make(ok: bool) Result<i64, i64> {\n    if ok {\n        return Result::Ok(7i64)\n    }\n    return Result::Err(9i64)\n}\nfn get(r: Result<i64, i64>) i64 {\n    return match r {\n        Result::Ok(v) => v,\n        Result::Err(e) => e,\n    }\n}\nfn main() i64 {\n    print(\"@{get(make(true)) + get(make(false))}\")\n    return 0i64\n}\n",
            "16",
        ),
        (
            "option_match",
            "fn opt(o: bool) Option<i64> {\n    if o {\n        return Option::Some(5i64)\n    }\n    return Option::None\n}\nfn get(x: Option<i64>) i64 {\n    return match x {\n        Option::Some(v) => v,\n        Option::None => 0i64,\n    }\n}\nfn main() i64 {\n    print(\"@{get(opt(true)) + get(opt(false))}\")\n    return 0i64\n}\n",
            "5",
        ),
        (
            "try_operator",
            "fn step(x: i64) Result<i64, i64> {\n    if x > 0i64 {\n        return Result::Ok(x * 2i64)\n    }\n    return Result::Err(99i64)\n}\nfn add(x: i64) Result<i64, i64> {\n    let a = step(x)?\n    let b = step(a)?\n    return Result::Ok(a + b)\n}\nfn main() i64 {\n    let ok = match add(1i64) {\n        Result::Ok(v) => v,\n        Result::Err(e) => e,\n    }\n    let bad = match add(-1i64) {\n        Result::Ok(v) => v,\n        Result::Err(e) => e,\n    }\n    print(\"@{ok} @{bad}\")\n    return 0i64\n}\n",
            "6 99",
        ),
        (
            "mut_ref_param",
            "fn inc(p: &mut i64) {\n    *p = *p + 1i64\n}\nfn main() i64 {\n    let mut x = 4i64\n    inc(&mut x)\n    print(\"@{x}\")\n    return 0i64\n}\n",
            "5",
        ),
        (
            "atomics_rmw",
            "static mut A: AtomicU64 = 0\nfn main() i64 {\n    unsafe {\n        atomic_store_u64(A, 10u64, 4u32)\n        let _ = atomic_fetch_add_u64(A, 5u64, 4u32)\n        let v = atomic_load_u64(A, 4u32)\n        print(\"@{v}\")\n    }\n    return 0i64\n}\n",
            "15",
        ),
        (
            "bitops",
            "fn main() i64 {\n    let a = (1i64 << 10i64) | 5i64\n    let b = (a ^ 3i64) & 4095i64\n    print(\"@{b}\")\n    return 0i64\n}\n",
            "1030",
        ),
        (
            "float_format_and_cast",
            "fn main() i64 {\n    let x = 1.5 + 2.25\n    let y = (3.9) as i64\n    print(\"@{x} @{y}\")\n    return 0i64\n}\n",
            "3.75 3",
        ),
        (
            "char_cast",
            "fn main() i64 {\n    let c = 'A'\n    let n = c as i64\n    print(\"@{n}\")\n    return 0i64\n}\n",
            "65",
        ),
        (
            "short_circuit_avoid_rhs",
            "static mut HIT: i64 = 0\nfn bump() bool {\n    unsafe {\n        let p = HIT as *mut i64\n        *p = *p + 1i64\n    }\n    return true\n}\nfn main() i64 {\n    let a = false && bump()\n    let b = true || bump()\n    let _ = a\n    let _ = b\n    unsafe {\n        let p = HIT as *mut i64\n        print(\"@{*p}\")\n    }\n    return 0i64\n}\n",
            "0",
        ),
        (
            "bool_and_else",
            "fn main() i64 {\n    let a = 3i64 < 5i64\n    let b = 2i64 != 2i64\n    let mut r = 0i64\n    if a && !b {\n        r = 1i64\n    } else {\n        r = 2i64\n    }\n    print(\"@{r}\")\n    return 0i64\n}\n",
            "1",
        ),
        (
            "early_returns_chain",
            "fn grade(n: i64) i64 {\n    if n >= 90i64 { return 4i64 }\n    if n >= 75i64 { return 3i64 }\n    if n >= 60i64 { return 2i64 }\n    return 1i64\n}\nfn main() i64 {\n    print(\"@{grade(95i64) + grade(80i64) + grade(60i64) + grade(10i64)}\")\n    return 0i64\n}\n",
            "10",
        ),
        (
            "array_index_write",
            "fn main() i64 {\n    let mut a = [0i64; 4]\n    let mut i = 0i64\n    while i < 4i64 {\n        a[i] = i * i\n        i = i + 1i64\n    }\n    print(\"@{a[0] + a[1] + a[2] + a[3]}\")\n    return 0i64\n}\n",
            "14",
        ),
        (
            "nested_loops",
            "fn main() i64 {\n    let mut s = 0i64\n    for i in 1i64..5i64 {\n        for j in 1i64..5i64 {\n            s = s + i * j\n        }\n    }\n    print(\"@{s}\")\n    return 0i64\n}\n",
            "100",
        ),
        (
            "array_by_value",
            "fn sum(a: [i64; 3]) i64 {\n    return a[0] + a[1] + a[2]\n}\nfn main() i64 {\n    print(\"@{sum([1i64, 2i64, 3i64])}\")\n    return 0i64\n}\n",
            "6",
        ),
        (
            "struct_method",
            "struct P {\n    x: i64,\n    y: i64,\n}\nimpl P {\n    fn total(&self) i64 {\n        return self.x + self.y\n    }\n}\nfn main() i64 {\n    let p = P(3i64, 4i64)\n    print(\"@{p.total()}\")\n    return 0i64\n}\n",
            "7",
        ),
        (
            "while_break_continue",
            "fn main() i64 {\n    let mut i = 0i64\n    let mut s = 0i64\n    while i < 20i64 {\n        i = i + 1i64\n        if i % 2i64 != 0i64 {\n            continue\n        }\n        if i > 14i64 {\n            break\n        }\n        s = s + i\n    }\n    print(\"@{s}\")\n    return 0i64\n}\n",
            "56",
        ),
        (
            "enum_unit_match",
            "enum Dir {\n    N,\n    E,\n    S,\n    W,\n}\nfn score(d: Dir) i64 {\n    return match d {\n        Dir::N => 10i64,\n        Dir::E => 20i64,\n        Dir::S => 30i64,\n        Dir::W => 40i64,\n    }\n}\nfn main() i64 {\n    print(\"@{score(Dir::N) + score(Dir::E) + score(Dir::S) + score(Dir::W)}\")\n    return 0i64\n}\n",
            "100",
        ),
        (
            "mutual_recursion",
            "fn is_even(n: i64) i64 {\n    if n == 0i64 {\n        return 1i64\n    }\n    return is_odd(n - 1i64)\n}\nfn is_odd(n: i64) i64 {\n    if n == 0i64 {\n        return 0i64\n    }\n    return is_even(n - 1i64)\n}\nfn main() i64 {\n    print(\"@{is_even(10i64)}@{is_odd(7i64)}\")\n    return 0i64\n}\n",
            "11",
        ),
        (
            "struct_method_args",
            "struct P {\n    x: i64,\n    y: i64,\n}\nimpl P {\n    fn scaled(&self, k: i64) i64 {\n        return self.x * k + self.y\n    }\n}\nfn main() i64 {\n    let p = P(2i64, 5i64)\n    print(\"@{p.scaled(4i64)}\")\n    return 0i64\n}\n",
            "13",
        ),
        (
            "bit_ops",
            "fn main() i64 {\n    let a = 0xF0i32\n    let b = 0x0Fi32\n    print(\"@{a & b} @{a | b} @{a ^ b} @{a >> 4i32} @{b << 4i32}\")\n    return 0i64\n}\n",
            "0 255 255 15 240",
        ),
        (
            "array_of_structs",
            "struct P {\n    x: i64,\n    y: i64,\n}\nfn main() i64 {\n    let a = [P(1i64, 2i64), P(3i64, 4i64)]\n    print(\"@{a[0].x + a[1].y}\")\n    return 0i64\n}\n",
            "5",
        ),
        (
            "else_if_chain",
            "fn grade(n: i64) i64 {\n    if n > 90i64 {\n        return 4i64\n    }\n    if n > 80i64 {\n        return 3i64\n    }\n    if n > 70i64 {\n        return 2i64\n    }\n    return 1i64\n}\nfn main() i64 {\n    print(\"@{grade(95i64)}@{grade(85i64)}@{grade(75i64)}@{grade(50i64)}\")\n    return 0i64\n}\n",
            "4321",
        ),
        (
            "float_ops",
            "fn main() i64 {\n    let a = 1.5f64\n    let b = 2.25f64\n    let s = a + b\n    let c = 3.9f64 as i64\n    print(\"@{s} @{c}\")\n    return 0i64\n}\n",
            "3.75 3",
        ),
        (
            "bool_vars",
            "fn main() i64 {\n    let t = 1i64 < 2i64\n    let f = 2i64 < 1i64\n    print(\"@{t} @{f} @{true} @{false}\")\n    return 0i64\n}\n",
            "true false true false",
        ),
        // ---- 第 229 轮：GAP-25 扩面（223–228 新能力进正例矩阵，五优化级一致）----
        (
            "vec_index_rw",
            "fn main() i64 {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 10i64)\n    vec_push(v, 20i64)\n    vec_push(v, 30i64)\n    let i: usize = 1usize\n    let a = v[i]\n    v[2] = 7i64\n    let b = v[2]\n    print(\"@{a + b + v[0]}\")\n    return 0i64\n}\n",
            "37",
        ),
        (
            "vec_ref_index",
            "fn sum(v: &Vec<i64>) i64 {\n    return v[0] + v[1]\n}\nfn bump(v: &mut Vec<i64>) {\n    v[0] = 10i64\n    v[1] += 5i64\n}\nfn main() i64 {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    vec_push(v, 2i64)\n    let a = sum(&v)\n    bump(&mut v)\n    print(\"@{a + v[0] + v[1]}\")\n    return 0i64\n}\n",
            "20",
        ),
        (
            "vec_insert_remove_copy",
            "fn main() i64 {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    vec_push(v, 3i64)\n    vec_insert(v, 1usize, 2i64)\n    let a = vec_remove(v, 1usize)\n    let b = vec_remove(v, 0usize)\n    let c = vec_get(v, 0usize)\n    print(\"@{a * 100i64 + b * 10i64 + c}\")\n    return 0i64\n}\n",
            "213",
        ),
        (
            "vec_insert_remove_owned",
            "fn main() i64 {\n    let mut s: Vec<String> = vec_new()\n    vec_push(s, string_from(\"bb\"))\n    vec_push(s, string_from(\"dd\"))\n    vec_insert(s, 1usize, string_from(\"cc\"))\n    let x = vec_remove(s, 0usize)\n    let y = vec_remove(s, 0usize)\n    let z = vec_remove(s, 0usize)\n    let n = vec_len(s)\n    print(\"@{string_len(x) + string_len(y) + string_len(z) + n}\")\n    return 0i64\n}\n",
            "6",
        ),
        (
            "vec_insert_growth",
            "fn main() i64 {\n    let mut v: Vec<i64> = vec_new()\n    let mut i = 0i64\n    while i < 8i64 {\n        vec_insert(v, 0usize, i)\n        i = i + 1i64\n    }\n    let mut s = 0i64\n    let mut j: usize = 0usize\n    while j < vec_len(v) {\n        s = s + v[j]\n        j = j + 1usize\n    }\n    print(\"@{s}\")\n    return 0i64\n}\n",
            "28",
        ),
        (
            "vec_clear_owned_free",
            "fn main() i64 {\n    let mut v: Vec<String> = vec_new()\n    vec_push(v, string_from(\"aa\"))\n    vec_push(v, string_from(\"bbb\"))\n    vec_clear(v)\n    let a = vec_len(v)\n    vec_push(v, string_from(\"z\"))\n    let b = vec_len(v)\n    unsafe { vec_free(v) }\n    print(\"@{a} @{b}\")\n    return 0i64\n}\n",
            "0 1",
        ),
        (
            "vec_set_owned",
            "fn main() i64 {\n    let mut v: Vec<String> = vec_new()\n    vec_push(v, string_from(\"aaa\"))\n    vec_push(v, string_from(\"bb\"))\n    let s = string_from(\"longer\")\n    vec_set(v, 0usize, s)\n    let p = vec_pop(v)\n    let q = vec_pop(v)\n    print(\"@{string_len(p) * 10usize + string_len(q)}\")\n    return 0i64\n}\n",
            "26",
        ),
        (
            "vec_insert_str_coerce",
            "fn main() i64 {\n    let a = string_from(\"aaa\")\n    let b = string_from(\"bb\")\n    let c = string_from(\"cccc\")\n    let mut v: Vec<&str> = vec_new()\n    vec_push(v, &a)\n    vec_push(v, &b)\n    vec_insert(v, 1usize, &c)\n    let x = vec_pop(v)\n    let y = vec_pop(v)\n    let z = vec_pop(v)\n    print(\"@{x.len + y.len + z.len}\")\n    return 0i64\n}\n",
            "9",
        ),
    ]
}

/// 1) 语义 conformance 矩阵：`-O0/-O1/-O2/-O3/-Os` 都跑，stdout/退出码/五优化级一致。
#[test]
fn conformance_semantics_matrix_is_consistent_across_optimization_levels() {
    let d = workdir("matrix");
    let cases = conformance_cases();
    report_case_groups("positive", "core", cases.iter().map(|c| c.0));
    assert!(
        cases.len() >= 30,
        "conformance 矩阵至少要 30 例（当前 {}）",
        cases.len()
    );
    println!("CONFORMANCE_INVENTORY positive={}", cases.len());
    let opts = ["-O0", "-O1", "-O2", "-O3", "-Os"];
    let mut checked = 0usize;
    for (name, body, expected) in &cases {
        let path = d.join(format!("{name}.man"));
        std::fs::write(&path, format!("{HEADER}{body}")).expect("写 conformance 源");
        let mut outputs: Vec<(String, Option<i32>)> = Vec::new();
        for opt in opts {
            let out = run_with_link_retry(|| {
                let mut c = Command::new(lanc());
                c.args([opt, "--run"]).arg(&path);
                c
            });
            let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
            let code = out.status.code();
            assert!(
                out.status.success(),
                "{name} {opt} 退出码 {code:?}，stderr={}",
                String::from_utf8_lossy(&out.stderr)
            );
            assert_eq!(
                stdout,
                *expected,
                "{name} {opt} 输出不对（stderr={}）",
                String::from_utf8_lossy(&out.stderr)
            );
            outputs.push((stdout, code));
            checked += 1;
        }
        for (i, o) in outputs.iter().enumerate().skip(1) {
            assert_eq!(
                outputs[0], *o,
                "{name}: {} 与 -O0 输出/退出码不一致",
                opts[i]
            );
        }
    }
    assert_eq!(checked, cases.len() * opts.len());
    let _ = std::fs::remove_dir_all(&d);
}

/// 2) Man↔C 差分 smoke：纯整数/分支/循环，**十路**退出码（Man/clang × `-O0/-O1/-O2/-O3/-Os`；R39 起含 `-Os`，新批 R3 起含 `-O1/-O3`）必须一致。
#[test]
fn man_vs_c_differential_smoke_matches_across_optimization_levels() {
    let Some(clang) = find_tool("clang") else {
        eprintln!("跳过：没有 clang");
        return;
    };
    // (name, Man 主体, C 主体)：两边算同一个 v0，返回 v0 & 255。
    let cases: &[(&str, &str, &str)] = &[
        (
            "sum_loop",
            "    let mut v0 = 0i64\n    let mut i = 0i64\n    while i < 100i64 {\n        v0 = (v0 + i) & 1023i64\n        i = i + 1i64\n    }\n",
            "    long long v0 = 0;\n    long long i = 0;\n    while (i < 100) {\n        v0 = (v0 + i) & 1023;\n        i = i + 1;\n    }\n",
        ),
        (
            "bit_mix",
            "    let mut v0 = (1i64 << 8i64) & 1023i64\n    v0 = (v0 ^ 77i64) & 1023i64\n    v0 = (v0 | 3i64) & 1023i64\n    v0 = (v0 << 2i64) & 1023i64\n",
            "    long long v0 = (1LL << 8) & 1023;\n    v0 = (v0 ^ 77) & 1023;\n    v0 = (v0 | 3) & 1023;\n    v0 = (v0 << 2) & 1023;\n",
        ),
        (
            "branches",
            "    let mut v0 = 0i64\n    let mut i = 0i64\n    while i < 40i64 {\n        if i % 3i64 == 0i64 {\n            v0 = (v0 + 7i64) & 1023i64\n        } else {\n            if i % 3i64 == 1i64 {\n                v0 = (v0 - 2i64) & 1023i64\n            } else {\n                v0 = (v0 * 2i64) & 1023i64\n            }\n        }\n        i = i + 1i64\n    }\n",
            "    long long v0 = 0;\n    long long i = 0;\n    while (i < 40) {\n        if (i % 3 == 0) {\n            v0 = (v0 + 7) & 1023;\n        } else {\n            if (i % 3 == 1) {\n                v0 = (v0 - 2) & 1023;\n            } else {\n                v0 = (v0 * 2) & 1023;\n            }\n        }\n        i = i + 1;\n    }\n",
        ),
        (
            "division_modulo",
            "    let mut v0 = 123i64\n    let mut i = 1i64\n    while i <= 9i64 {\n        v0 = (v0 / i + v0 % (i + 2i64)) & 1023i64\n        i = i + 1i64\n    }\n",
            "    long long v0 = 123;\n    long long i = 1;\n    while (i <= 9) {\n        v0 = (v0 / i + v0 % (i + 2)) & 1023;\n        i = i + 1;\n    }\n",
        ),
        (
            "recursion",
            "    let mut v0 = 0i64\n    let mut i = 1i64\n    while i <= 6i64 {\n        v0 = (v0 + fact(i)) & 1023i64\n        i = i + 1i64\n    }\n",
            "    long long v0 = 0;\n    long long i = 1;\n    while (i <= 6) {\n        v0 = (v0 + fact(i)) & 1023;\n        i = i + 1;\n    }\n",
        ),
        (
            "shift_mask",
            "    let mut v0 = 5i64\n    let mut i = 0i64\n    while i < 8i64 {\n        v0 = ((v0 << (i & 3i64)) ^ (v0 >> 1i64)) & 1023i64\n        i = i + 1i64\n    }\n",
            "    long long v0 = 5;\n    long long i = 0;\n    while (i < 8) {\n        v0 = ((v0 << (i & 3)) ^ (v0 >> 1)) & 1023;\n        i = i + 1;\n    }\n",
        ),
        (
            "gcd_mix",
            "    let mut v0 = 0i64\n    let mut i = 1i64\n    while i <= 20i64 {\n        let mut a = i * 6i64\n        let mut b = 84i64 + i\n        while b != 0i64 {\n            let t = a % b\n            a = b\n            b = t\n        }\n        v0 = (v0 + a) & 1023i64\n        i = i + 1i64\n    }\n",
            "    long long v0 = 0;\n    long long i = 1;\n    while (i <= 20) {\n        long long a = i * 6;\n        long long b = 84 + i;\n        while (b != 0) {\n            long long t = a % b;\n            a = b;\n            b = t;\n        }\n        v0 = (v0 + a) & 1023;\n        i = i + 1;\n    }\n",
        ),
        (
            "array_checksum",
            "    let mut a: [i64; 8] = [3i64, 1i64, 4i64, 1i64, 5i64, 9i64, 2i64, 6i64]\n    let mut v0 = 0i64\n    let mut i = 0i64\n    while i < 8i64 {\n        let idx = i as usize\n        a[idx] = (a[idx] * 3i64 + i) & 1023i64\n        v0 = (v0 + a[idx]) & 1023i64\n        i = i + 1i64\n    }\n",
            "    long long a[8] = {3, 1, 4, 1, 5, 9, 2, 6};\n    long long v0 = 0;\n    long long i = 0;\n    while (i < 8) {\n        a[i] = (a[i] * 3 + i) & 1023;\n        v0 = (v0 + a[i]) & 1023;\n        i = i + 1;\n    }\n",
        ),
        (
            "nested_loops",
            "    let mut v0 = 0i64\n    let mut i = 0i64\n    while i < 10i64 {\n        let mut j = 0i64\n        while j < 10i64 {\n            if (i + j) % 3i64 == 0i64 {\n                v0 = (v0 + i * j) & 1023i64\n            }\n            j = j + 1i64\n        }\n        i = i + 1i64\n    }\n",
            "    long long v0 = 0;\n    long long i = 0;\n    while (i < 10) {\n        long long j = 0;\n        while (j < 10) {\n            if ((i + j) % 3 == 0) {\n                v0 = (v0 + i * j) & 1023;\n            }\n            j = j + 1;\n        }\n        i = i + 1;\n    }\n",
        ),
        (
            "bit_rotate",
            "    let mut v0 = 2766i64\n    let mut i = 0i64\n    while i < 16i64 {\n        v0 = ((v0 << 3i64) ^ (v0 >> 2i64) ^ i) & 1023i64\n        i = i + 1i64\n    }\n",
            "    long long v0 = 2766;\n    long long i = 0;\n    while (i < 16) {\n        v0 = ((v0 << 3) ^ (v0 >> 2) ^ i) & 1023;\n        i = i + 1;\n    }\n",
        ),
        (
            "division_chain",
            "    let mut v0 = 999i64\n    let mut i = 1i64\n    while i <= 12i64 {\n        v0 = (v0 / (i + 1i64) + v0 % 7i64 + i) & 1023i64\n        i = i + 1i64\n    }\n",
            "    long long v0 = 999;\n    long long i = 1;\n    while (i <= 12) {\n        v0 = (v0 / (i + 1) + v0 % 7 + i) & 1023;\n        i = i + 1;\n    }\n",
        ),
        (
            "even_odd_branch",
            "    let mut v0 = 0i64\n    let mut i = 0i64\n    while i < 50i64 {\n        if i % 2i64 == 0i64 {\n            v0 = (v0 + i) & 1023i64\n        } else {\n            v0 = (v0 ^ (i * 3i64)) & 1023i64\n        }\n        i = i + 1i64\n    }\n",
            "    long long v0 = 0;\n    long long i = 0;\n    while (i < 50) {\n        if (i % 2 == 0) {\n            v0 = (v0 + i) & 1023;\n        } else {\n            v0 = (v0 ^ (i * 3)) & 1023;\n        }\n        i = i + 1;\n    }\n",
        ),
    ];
    let d = workdir("diff");
    let mut compared = 0usize;
    for (name, man_body, c_body) in cases {
        let man_src = format!(
            "{HEADER}fn fact(n: i64) i64 {{\n    if n <= 1i64 {{\n        return 1i64\n    }}\n    return (n * fact(n - 1i64)) & 1023i64\n}}\nfn main() i64 {{\n{man_body}    return v0 & 255i64\n}}\n"
        );
        let man_path = d.join(format!("{name}.man"));
        std::fs::write(&man_path, man_src).expect("写 Man 差分源");
        let c_src = format!(
            "static long long fact(long long n) {{\n    if (n <= 1) return 1;\n    return (n * fact(n - 1)) & 1023;\n}}\nint main(void) {{\n{c_body}    return (int)(v0 & 255);\n}}\n"
        );
        let c_path = d.join(format!("{name}.c"));
        std::fs::write(&c_path, c_src).expect("写 C 差分源");

        let mut codes: Vec<(&str, Option<i32>)> = Vec::new();
        for opt in ["-O0", "-O1", "-O2", "-O3", "-Os"] {
            let out = run_with_link_retry(|| {
                let mut c = Command::new(lanc());
                c.args([opt, "--run"]).arg(&man_path);
                c
            });
            let err = String::from_utf8_lossy(&out.stderr);
            // `--run` 转发程序退出码（这里是非零的 v0 & 255），所以不能要求 status.success()；
            // 编译失败会带 "error[" 诊断，运行时 panic 会带 "panicked"，都要排除。
            assert!(
                !err.contains("error[") && !err.contains("panicked"),
                "{name}: Man {opt} 编译/运行失败：{err}"
            );
            codes.push((
                match opt {
                    "-O0" => "man -O0",
                    "-O1" => "man -O1",
                    "-O2" => "man -O2",
                    "-O3" => "man -O3",
                    _ => "man -Os",
                },
                out.status.code(),
            ));
        }
        for opt in ["-O0", "-O1", "-O2", "-O3", "-Os"] {
            let exe = d.join(format!("{name}-{opt}.exe"));
            let built = run_with_link_retry(|| {
                let mut c = Command::new(&clang);
                c.arg(opt).arg(&c_path).arg("-o").arg(&exe);
                c
            });
            assert!(
                built.status.success(),
                "{name}: clang {opt} 编译失败：{}",
                String::from_utf8_lossy(&built.stderr)
            );
            let run = Command::new(&exe).output().expect("跑 C 产物");
            codes.push((
                match opt {
                    "-O0" => "clang -O0",
                    "-O1" => "clang -O1",
                    "-O2" => "clang -O2",
                    "-O3" => "clang -O3",
                    _ => "clang -Os",
                },
                run.status.code(),
            ));
        }
        let first = codes[0].1;
        for (label, code) in &codes {
            assert_eq!(
                *code, first,
                "{name}: 十路退出码不一致（{label}={code:?}，基准 man -O0={first:?}）"
            );
        }
        compared += 1;
    }
    assert_eq!(compared, cases.len());
    println!("CONFORMANCE_INVENTORY diff_exit={}", cases.len());
    println!("CONFORMANCE_INVENTORY diff_opt_levels=5");
    let _ = std::fs::remove_dir_all(&d);
}

/// 2b) Man↔C **stdout** 差分（R33 扩到 8 个打印程序：循环/分支/数组/位运算/嵌套循环/gcd/除法取余/递归），Man `-O0/-O1/-O2/-O3/-Os` 与 clang 五档
/// **十路** stdout + 退出码必须完全一致，并等于手算期望（H2 语义级差分；R39 起含 `-Os`；新批 R3 起含 `-O1/-O3`）。
#[test]
fn man_vs_c_stdout_differential_smoke() {
    let Some(clang) = find_tool("clang") else {
        eprintln!("跳过：没有 clang");
        return;
    };
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "sum_loop_stdout",
            "fn main() i64 {\n    let mut s = 0i64\n    for i in 0i64..100i64 {\n        s = s + i\n    }\n    print(\"sum=@{s} mod=@{s % 7i64} ok=@{s == 4950i64}\")\n    return 0i64\n}\n",
            "#include <stdio.h>\nint main(void) {\n    long long s = 0;\n    for (long long i = 0; i < 100; i++) s += i;\n    printf(\"sum=%lld mod=%lld ok=%s\", s, s % 7, s == 4950 ? \"true\" : \"false\");\n    return 0;\n}\n",
            "sum=4950 mod=1 ok=true",
        ),
        (
            "recursion_stdout",
            "fn fact(n: i64) i64 {\n    if n <= 1i64 {\n        return 1i64\n    }\n    return (n * fact(n - 1i64)) & 1023i64\n}\nfn main() i64 {\n    let mut s = 0i64\n    let mut i = 1i64\n    while i <= 6i64 {\n        s = (s + fact(i)) & 1023i64\n        i = i + 1i64\n    }\n    print(\"fact_sum=@{s} ok=@{s == 873i64}\")\n    return 0i64\n}\n",
            "#include <stdio.h>\nstatic long long fact(long long n) {\n    if (n <= 1) return 1;\n    return (n * fact(n - 1)) & 1023;\n}\nint main(void) {\n    long long s = 0;\n    long long i = 1;\n    while (i <= 6) {\n        s = (s + fact(i)) & 1023;\n        i++;\n    }\n    printf(\"fact_sum=%lld ok=%s\", s, s == 873 ? \"true\" : \"false\");\n    return 0;\n}\n",
            "fact_sum=873 ok=true",
        ),
        (
            "branches_stdout",
            "fn main() i64 {\n    let mut a = 0i64\n    let mut b = 0i64\n    let mut c = 0i64\n    for i in 0i64..60i64 {\n        if i % 3i64 == 0i64 {\n            a = a + 1i64\n        }\n        if i % 5i64 == 0i64 {\n            b = b + 1i64\n        }\n        if i % 7i64 == 0i64 {\n            c = c + i\n        }\n    }\n    print(\"a=@{a} b=@{b} c=@{c}\")\n    return 0i64\n}\n",
            "#include <stdio.h>\nint main(void) {\n    long long a = 0, b = 0, c = 0;\n    for (long long i = 0; i < 60; i++) {\n        if (i % 3 == 0) a++;\n        if (i % 5 == 0) b++;\n        if (i % 7 == 0) c += i;\n    }\n    printf(\"a=%lld b=%lld c=%lld\", a, b, c);\n    return 0;\n}\n",
            "a=20 b=12 c=252",
        ),
        (
            "array_loop_stdout",
            "fn main() i64 {\n    let mut a: [i64; 8] = [3i64, 1i64, 4i64, 1i64, 5i64, 9i64, 2i64, 6i64]\n    let mut s = 0i64\n    for i in 0i64..8i64 {\n        let idx = i as usize\n        a[idx] = (a[idx] * 2i64 + i) & 255i64\n        s = s + a[idx]\n    }\n    print(\"sum=@{s}\")\n    return 0i64\n}\n",
            "#include <stdio.h>\nint main(void) {\n    long long a[8] = {3, 1, 4, 1, 5, 9, 2, 6};\n    long long s = 0;\n    for (long long i = 0; i < 8; i++) {\n        a[i] = (a[i] * 2 + i) & 255;\n        s += a[i];\n    }\n    printf(\"sum=%lld\", s);\n    return 0;\n}\n",
            "sum=90",
        ),
        (
            "bit_ops_stdout",
            "fn main() i64 {\n    let mut x = 12345i64\n    let mut i = 0i64\n    while i < 30i64 {\n        x = ((x << 1i64) ^ (x >> 2i64) ^ (i * 7i64)) & 65535i64\n        i = i + 1i64\n    }\n    print(\"x=@{x}\")\n    return 0i64\n}\n",
            "#include <stdio.h>\nint main(void) {\n    long long x = 12345;\n    long long i = 0;\n    while (i < 30) {\n        x = ((x << 1) ^ (x >> 2) ^ (i * 7)) & 65535;\n        i++;\n    }\n    printf(\"x=%lld\", x);\n    return 0;\n}\n",
            "x=233",
        ),
        (
            "nested_loop_stdout",
            "fn main() i64 {\n    let mut s = 0i64\n    for i in 1i64..10i64 {\n        for j in 1i64..10i64 {\n            if (i + j) % 3i64 == 0i64 {\n                s = (s + i * j) & 4095i64\n            }\n        }\n    }\n    print(\"s=@{s}\")\n    return 0i64\n}\n",
            "#include <stdio.h>\nint main(void) {\n    long long s = 0;\n    for (long long i = 1; i < 10; i++) {\n        for (long long j = 1; j < 10; j++) {\n            if ((i + j) % 3 == 0) s = (s + i * j) & 4095;\n        }\n    }\n    printf(\"s=%lld\", s);\n    return 0;\n}\n",
            "s=684",
        ),
        (
            "gcd_stdout",
            "fn gcd(a: i64, b: i64) i64 {\n    let mut x = a\n    let mut y = b\n    while y != 0i64 {\n        let t = x % y\n        x = y\n        y = t\n    }\n    return x\n}\nfn main() i64 {\n    let mut s = 0i64\n    for i in 1i64..30i64 {\n        s = s + gcd(i * 6i64, 84i64 + i)\n    }\n    print(\"gcd_sum=@{s}\")\n    return 0i64\n}\n",
            "#include <stdio.h>\nstatic long long gcd(long long a, long long b) {\n    long long x = a, y = b;\n    while (y != 0) {\n        long long t = x % y;\n        x = y;\n        y = t;\n    }\n    return x;\n}\nint main(void) {\n    long long s = 0;\n    for (long long i = 1; i < 30; i++) s += gcd(i * 6, 84 + i);\n    printf(\"gcd_sum=%lld\", s);\n    return 0;\n}\n",
            "gcd_sum=241",
        ),
        (
            "division_stdout",
            "fn main() i64 {\n    let mut q = 0i64\n    let mut r = 0i64\n    for i in 1i64..30i64 {\n        let a = i * 37i64 + 11i64\n        q = q + a / (i + 3i64)\n        r = r + a % (i + 5i64)\n    }\n    print(\"q=@{q} r=@{r}\")\n    return 0i64\n}\n",
            "#include <stdio.h>\nint main(void) {\n    long long q = 0, r = 0;\n    for (long long i = 1; i < 30; i++) {\n        long long a = i * 37 + 11;\n        q += a / (i + 3);\n        r += a % (i + 5);\n    }\n    printf(\"q=%lld r=%lld\", q, r);\n    return 0;\n}\n",
            "q=837 r=269",
        ),
    ];
    let d = workdir("diff-stdout");
    let mut compared = 0usize;
    for (name, man_body, c_body, expected) in cases {
        let man_path = d.join(format!("{name}.man"));
        let c_path = d.join(format!("{name}.c"));
        std::fs::write(&man_path, format!("{HEADER}{man_body}")).expect("写 Man stdout 差分源");
        std::fs::write(&c_path, c_body).expect("写 C stdout 差分源");
        let mut observed: Vec<(&str, String, Option<i32>)> = Vec::new();
        for opt in ["-O0", "-O1", "-O2", "-O3", "-Os"] {
            let out = run_with_link_retry(|| {
                let mut c = Command::new(lanc());
                c.args([opt, "--run"]).arg(&man_path);
                c
            });
            assert!(
                out.status.success(),
                "{name}: Man {opt} 运行失败：{}",
                String::from_utf8_lossy(&out.stderr)
            );
            observed.push((
                match opt {
                    "-O0" => "man -O0",
                    "-O1" => "man -O1",
                    "-O2" => "man -O2",
                    "-O3" => "man -O3",
                    _ => "man -Os",
                },
                String::from_utf8_lossy(&out.stdout).trim().to_string(),
                out.status.code(),
            ));
        }
        for opt in ["-O0", "-O1", "-O2", "-O3", "-Os"] {
            let exe = d.join(format!("{name}-{opt}.exe"));
            let built = run_with_link_retry(|| {
                let mut c = Command::new(&clang);
                c.arg(opt).arg(&c_path).arg("-o").arg(&exe);
                c
            });
            assert!(
                built.status.success(),
                "{name}: clang {opt} 编译失败：{}",
                String::from_utf8_lossy(&built.stderr)
            );
            let run = Command::new(&exe).output().expect("跑 C stdout 产物");
            observed.push((
                match opt {
                    "-O0" => "clang -O0",
                    "-O1" => "clang -O1",
                    "-O2" => "clang -O2",
                    "-O3" => "clang -O3",
                    _ => "clang -Os",
                },
                String::from_utf8_lossy(&run.stdout).trim().to_string(),
                run.status.code(),
            ));
        }
        for (label, stdout, code) in &observed {
            assert_eq!(stdout, expected, "{name}: {label} stdout 与期望不一致");
            assert_eq!(*code, Some(0), "{name}: {label} 退出码不对");
        }
        let first = &observed[0].1;
        for (label, stdout, _) in &observed[1..] {
            assert_eq!(stdout, first, "{name}: {label} stdout 与 man -O0 不一致");
        }
        compared += 1;
    }
    assert_eq!(compared, cases.len());
    println!("CONFORMANCE_INVENTORY stdout_diff={}", cases.len());
    let _ = std::fs::remove_dir_all(&d);
}

/// 2c) **R35：H2 生成式差分（常驻小规模确定性种子）**——同一 seed 生成 Man 与 C 两侧同参数程序
/// （乘法/加法/取模分支/位旋转/异或混合，全部掩码防溢出、无除零、移位合法）；6 个种子 ×
/// Man `-O0/-O1/-O2/-O3/-Os` + clang 五档 **十路退出码必须一致**（R39 起含 `-Os`；新批 R3 起含 `-O1/-O3`）。与手写 12 例互补（生成式覆盖参数变化；
/// 仍非 H2 全量随机——`fuzz_h2.rs` 的 30 例夜间跑保持 `#[ignore]`）。
#[test]
fn man_vs_c_generated_differential_small_seeds() {
    let Some(clang) = find_tool("clang") else {
        eprintln!("跳过：没有 clang");
        return;
    };
    // 确定性 LCG（同 fuzz_h2 族但独立小生成器；固定种子 → 可复算）
    fn next(state: &mut u64) -> u64 {
        *state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        *state >> 33
    }
    let seeds: [u64; 6] = [1, 7, 42, 99, 1234, 0xBEEF];
    let d = workdir("diff-generated");
    let mut compared = 0usize;
    for seed in seeds {
        let mut st = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        let init = next(&mut st) % 1024;
        let n = 8 + (next(&mut st) % 12);
        let mult = 3 + (next(&mut st) % 7);
        let add = next(&mut st) % 97;
        let k = next(&mut st) % 1024;
        let m = 2 + (next(&mut st) % 5);
        let q = next(&mut st) % 53;
        let sh1 = 1 + (next(&mut st) % 4);
        let sh2 = 1 + (next(&mut st) % 3);
        let name = format!("gen_{seed}");
        let man_body = format!(
            "    let mut v0 = {init}i64\n    let mut i = 0i64\n    while i < {n}i64 {{\n        v0 = (v0 * {mult}i64 + {add}i64 + i) & 1023i64\n        if i % {m}i64 == 0i64 {{\n            v0 = (v0 + {q}i64) & 1023i64\n        }}\n        v0 = ((v0 << {sh1}i64) ^ (v0 >> {sh2}i64) ^ {k}i64) & 1023i64\n        i = i + 1i64\n    }}\n"
        );
        let c_body = format!(
            "    long long v0 = {init};\n    long long i = 0;\n    while (i < {n}) {{\n        v0 = (v0 * {mult} + {add} + i) & 1023;\n        if (i % {m} == 0) {{\n            v0 = (v0 + {q}) & 1023;\n        }}\n        v0 = ((v0 << {sh1}) ^ (v0 >> {sh2}) ^ {k}) & 1023;\n        i = i + 1;\n    }}\n"
        );
        let man_src = format!("{HEADER}fn main() i64 {{\n{man_body}    return v0 & 255i64\n}}\n");
        let c_src = format!("int main(void) {{\n{c_body}    return (int)(v0 & 255);\n}}\n");
        let man_path = d.join(format!("{name}.man"));
        let c_path = d.join(format!("{name}.c"));
        std::fs::write(&man_path, man_src).expect("写 Man 生成差分源");
        std::fs::write(&c_path, c_src).expect("写 C 生成差分源");

        let mut codes: Vec<(&str, Option<i32>)> = Vec::new();
        for opt in ["-O0", "-O1", "-O2", "-O3", "-Os"] {
            let out = run_with_link_retry(|| {
                let mut c = Command::new(lanc());
                c.args([opt, "--run"]).arg(&man_path);
                c
            });
            let err = String::from_utf8_lossy(&out.stderr);
            assert!(
                !err.contains("error[") && !err.contains("panicked"),
                "{name}: Man {opt} 编译/运行失败：{err}"
            );
            codes.push((
                match opt {
                    "-O0" => "man -O0",
                    "-O1" => "man -O1",
                    "-O2" => "man -O2",
                    "-O3" => "man -O3",
                    _ => "man -Os",
                },
                out.status.code(),
            ));
        }
        for opt in ["-O0", "-O1", "-O2", "-O3", "-Os"] {
            let exe = d.join(format!("{name}-{opt}.exe"));
            let built = run_with_link_retry(|| {
                let mut c = Command::new(&clang);
                c.arg(opt).arg(&c_path).arg("-o").arg(&exe);
                c
            });
            assert!(
                built.status.success(),
                "{name}: clang {opt} 编译失败：{}",
                String::from_utf8_lossy(&built.stderr)
            );
            let run = Command::new(&exe).output().expect("跑 C 生成产物");
            codes.push((
                match opt {
                    "-O0" => "clang -O0",
                    "-O1" => "clang -O1",
                    "-O2" => "clang -O2",
                    "-O3" => "clang -O3",
                    _ => "clang -Os",
                },
                run.status.code(),
            ));
        }
        let first = codes[0].1;
        for (label, code) in &codes {
            assert_eq!(
                *code, first,
                "{name}（seed={seed}）: 十路退出码不一致（{label}={code:?}，基准 man -O0={first:?}）"
            );
        }
        compared += 1;
    }
    assert_eq!(compared, seeds.len());
    println!("CONFORMANCE_INVENTORY generated_diff={}", compared);
    let _ = std::fs::remove_dir_all(&d);
}

/// R11：H2 生成式差分公共生成器（与 `man_vs_c_generated_differential_small_seeds` 同族；供随机种子常驻复用）。
///
/// 同一 seed 生成 Man 与 C 两侧同参数程序（乘法/加法/取模分支/位旋转/异或混合；全部掩码防溢出、
/// 无除零、移位合法）；确定性 LCG → 可复算。
fn h2_gen_pair(
    seed: u64,
    name: &str,
    d: &std::path::Path,
) -> (std::path::PathBuf, std::path::PathBuf) {
    fn next(state: &mut u64) -> u64 {
        *state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        *state >> 33
    }
    let mut st = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let init = next(&mut st) % 1024;
    let n = 8 + (next(&mut st) % 12);
    let mult = 3 + (next(&mut st) % 7);
    let add = next(&mut st) % 97;
    let k = next(&mut st) % 1024;
    let m = 2 + (next(&mut st) % 5);
    let q = next(&mut st) % 53;
    let sh1 = 1 + (next(&mut st) % 4);
    let sh2 = 1 + (next(&mut st) % 3);
    let man_body = format!(
        "    let mut v0 = {init}i64\n    let mut i = 0i64\n    while i < {n}i64 {{\n        v0 = (v0 * {mult}i64 + {add}i64 + i) & 1023i64\n        if i % {m}i64 == 0i64 {{\n            v0 = (v0 + {q}i64) & 1023i64\n        }}\n        v0 = ((v0 << {sh1}i64) ^ (v0 >> {sh2}i64) ^ {k}i64) & 1023i64\n        i = i + 1i64\n    }}\n"
    );
    let c_body = format!(
        "    long long v0 = {init};\n    long long i = 0;\n    while (i < {n}) {{\n        v0 = (v0 * {mult} + {add} + i) & 1023;\n        if (i % {m} == 0) {{\n            v0 = (v0 + {q}) & 1023;\n        }}\n        v0 = ((v0 << {sh1}) ^ (v0 >> {sh2}) ^ {k}) & 1023;\n        i = i + 1;\n    }}\n"
    );
    let man_src = format!("{HEADER}fn main() i64 {{\n{man_body}    return v0 & 255i64\n}}\n");
    let c_src = format!("int main(void) {{\n{c_body}    return (int)(v0 & 255);\n}}\n");
    let man_path = d.join(format!("{name}.man"));
    let c_path = d.join(format!("{name}.c"));
    std::fs::write(&man_path, man_src).expect("写 Man 生成差分源");
    std::fs::write(&c_path, c_src).expect("写 C 生成差分源");
    (man_path, c_path)
}

/// R11：Man 五档 + clang 五档共十路退出码必须一致（与 `man_vs_c_generated_differential_small_seeds` 同规则）。
fn h2_assert_ten_way(
    clang: &std::path::Path,
    d: &std::path::Path,
    name: &str,
    seed: u64,
    man_path: &std::path::Path,
    c_path: &std::path::Path,
) {
    let mut codes: Vec<(&str, Option<i32>)> = Vec::new();
    for opt in ["-O0", "-O1", "-O2", "-O3", "-Os"] {
        let out = run_with_link_retry(|| {
            let mut c = Command::new(lanc());
            c.args([opt, "--run"]).arg(man_path);
            c
        });
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(
            !err.contains("error[") && !err.contains("panicked"),
            "{name}: Man {opt} 编译/运行失败：{err}"
        );
        codes.push((
            match opt {
                "-O0" => "man -O0",
                "-O1" => "man -O1",
                "-O2" => "man -O2",
                "-O3" => "man -O3",
                _ => "man -Os",
            },
            out.status.code(),
        ));
    }
    for opt in ["-O0", "-O1", "-O2", "-O3", "-Os"] {
        let exe = d.join(format!("{name}-{opt}.exe"));
        let built = run_with_link_retry(|| {
            let mut c = Command::new(clang);
            c.arg(opt).arg(c_path).arg("-o").arg(&exe);
            c
        });
        assert!(
            built.status.success(),
            "{name}: clang {opt} 编译失败：{}",
            String::from_utf8_lossy(&built.stderr)
        );
        let run = Command::new(&exe).output().expect("跑 C 生成产物");
        codes.push((
            match opt {
                "-O0" => "clang -O0",
                "-O1" => "clang -O1",
                "-O2" => "clang -O2",
                "-O3" => "clang -O3",
                _ => "clang -Os",
            },
            run.status.code(),
        ));
    }
    let first = codes[0].1;
    for (label, code) in &codes {
        assert_eq!(
            *code, first,
            "{name}（seed={seed}）: 十路退出码不一致（{label}={code:?}，基准 man -O0={first:?}）"
        );
    }
}

/// 2d) **R11：H2 随机种子常驻差分**——4 个**非顺序随机种子**（`0x5EED2026`/`0xA5A55A5A`/
/// `0x13579BDF`/`0xDEADBEEF`）× Man `-O0/-O1/-O2/-O3/-Os` + clang 五档 **十路退出码必须一致**。
///
/// 与 2c 的 6 个顺序种子互补：随机种子直接走 LCG 派生参数，避免「固定小种子只覆盖特定参数形状」；
/// 常驻 `check.cmd`（不是 `#[ignore]`），夜间 `fuzz_h2` 另由 `MAN_H2_SEED_BASE` 取随机基（见 `scripts/fuzz-long.ps1`）。
#[test]
fn man_vs_c_random_seed_differential_is_resident() {
    let Some(clang) = find_tool("clang") else {
        eprintln!("跳过：没有 clang");
        return;
    };
    let seeds: [u64; 4] = [0x5EED_2026, 0xA5A5_5A5A, 0x1357_9BDF, 0xDEAD_BEEF];
    let d = workdir("diff-random-seeds");
    let mut compared = 0usize;
    for seed in seeds {
        let name = format!("rnd_{seed:016x}");
        let (man_path, c_path) = h2_gen_pair(seed, &name, &d);
        h2_assert_ten_way(&clang, &d, &name, seed, &man_path, &c_path);
        compared += 1;
    }
    assert_eq!(compared, seeds.len());
    println!("CONFORMANCE_INVENTORY random_seed_diff={}", compared);
    let _ = std::fs::remove_dir_all(&d);
}

/// 3) IR/MIR 确定性：同一输入多次发射逐字节相同（可复现构建第一基线）。
#[test]
fn ir_and_mir_emission_is_deterministic() {
    let d = workdir("determinism");
    let src = d.join("sample.man");
    std::fs::write(
        &src,
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstruct P {\n    x: i64,\n    y: i64,\n}\nfn add(a: i64, b: i64) i64 {\n    return a + b\n}\nfn main() i64 {\n    let mut s = 0i64\n    for i in 0i64..10i64 {\n        s = add(s, i)\n    }\n    let p = P(3i64, 4i64)\n    return s + p.x * p.y\n}\n",
    )
    .expect("写确定性样例");

    let emit = |args: &[&str]| -> Vec<u8> {
        let out = Command::new(lanc())
            .args(args)
            .arg(&src)
            .output()
            .expect("跑 lanc 发射");
        assert!(
            out.status.success(),
            "lanc {args:?} 失败：{}",
            String::from_utf8_lossy(&out.stderr)
        );
        out.stdout
    };

    for opt in ["-O0", "-O2"] {
        let a = emit(&[opt, "--emit-ir"]);
        let b = emit(&[opt, "--emit-ir"]);
        assert!(
            a.len() > 200,
            "{opt} --emit-ir 输出异常短：{} 字节",
            a.len()
        );
        assert_eq!(a, b, "{opt} --emit-ir 两次输出不一致（不可复现）");
    }
    let m1 = emit(&["--emit-mir"]);
    let m2 = emit(&["--emit-mir"]);
    assert!(m1.len() > 100, "--emit-mir 输出异常短：{} 字节", m1.len());
    assert_eq!(m1, m2, "--emit-mir 两次输出不一致（不可复现）");
    let _ = std::fs::remove_dir_all(&d);
}

/// 4) 多目标 smoke：7 个 target 在 `-O0/-O1/-O2/-O3/-Os` 都能出 IR（含 target triple），且可复现。
#[test]
fn cross_target_ir_smoke_across_optimization_levels() {
    let d = workdir("targets");
    let src = d.join("cross.man");
    std::fs::write(
        &src,
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn add(a: i64, b: i64) i64 {\n    return a + b\n}\nfn main() i64 {\n    let mut s = 0i64\n    for i in 0i64..10i64 {\n        s = add(s, i)\n    }\n    return s\n}\n",
    )
    .expect("写多目标样例");
    let targets = [
        "aarch64-unknown-none",
        "riscv64-unknown-none-elf",
        "riscv32-unknown-elf",
        "thumbv8m.main-none-eabi",
        "wasm32-unknown-unknown",
        "x86_64-unknown-uefi",
        "i386-unknown-none",
    ];
    let mut checked = 0usize;
    for triple in targets {
        let mut first_o2: Option<Vec<u8>> = None;
        for opt in ["-O0", "-O1", "-O2", "-O3", "-Os"] {
            let out = Command::new(lanc())
                .args([opt, "--target", triple, "--emit-ir"])
                .arg(&src)
                .output()
                .expect("跑 lanc --target --emit-ir");
            assert!(
                out.status.success(),
                "{triple} {opt} 出 IR 失败：{}",
                String::from_utf8_lossy(&out.stderr)
            );
            let ir = String::from_utf8_lossy(&out.stdout);
            assert!(
                ir.contains("target triple") && ir.len() > 100,
                "{triple} {opt} IR 缺 target triple/内容异常短"
            );
            if opt == "-O2" {
                first_o2 = Some(out.stdout.clone());
            }
            checked += 1;
        }
        // 同一 target 再发一次 -O2，必须逐字节一致。
        let out = Command::new(lanc())
            .args(["-O2", "--target", triple, "--emit-ir"])
            .arg(&src)
            .output()
            .expect("跑 lanc --target --emit-ir（复现）");
        assert!(out.status.success(), "{triple} 复现运行失败");
        assert_eq!(
            first_o2.as_deref(),
            Some(out.stdout.as_slice()),
            "{triple} -O2 IR 两次输出不一致"
        );
    }
    assert_eq!(checked, targets.len() * 5);
    let _ = std::fs::remove_dir_all(&d);
}

/// 6) 目标机运行（QEMU）：3 个裸机 target × **五档 `-O0/-O1/-O2/-O3/-Os`（15 次）** 实跑同一计算程序（R11 起）。
///
/// 程序调用 `sum_to(10)`（循环累加 0..10 = 45），把 `45 + 65 = 110`（ASCII `n`）写进
/// 目标 UART。串口必须收到 `n`；不依赖宿主 libc/CRT，覆盖入口桩、链接地址、MMIO 与
/// 循环/函数调用代码生成。仍不是真机；缺 QEMU 时跳过并让 `target_runs` 如实为 0。
#[test]
fn cross_target_runs_in_qemu_at_five_opt_levels() {
    let cases: [(&str, &str, &str, &str, &[&str]); 3] = [
        (
            "aarch64-unknown-none",
            "qemu-system-aarch64",
            "0x40000000",
            "0x09000000",
            &["-machine", "virt", "-cpu", "cortex-a57"],
        ),
        (
            "riscv64-unknown-none-elf",
            "qemu-system-riscv64",
            "0x80000000",
            "0x10000000",
            &["-machine", "virt", "-bios", "none"],
        ),
        (
            "riscv32-unknown-none-elf",
            "qemu-system-riscv32",
            "0x80000000",
            "0x10000000",
            &["-machine", "virt", "-bios", "none"],
        ),
    ];
    let d = workdir("qemu-targets");
    let mut runs = 0usize;
    let mut skipped = 0usize;
    for (triple, qemu_name, base, uart, machine_args) in cases {
        let Some(qemu) = find_qemu(qemu_name) else {
            eprintln!("跳过目标机 {triple}：没有 {qemu_name}");
            skipped += 1;
            continue;
        };
        for opt in ["-O0", "-O1", "-O2", "-O3", "-Os"] {
            let tag = format!("{}-{}", triple.split('-').next().unwrap(), &opt[1..]);
            let src = d.join(format!("{tag}.man"));
            let elf = d.join(format!("{tag}.elf"));
            let serial = d.join(format!("{tag}.serial"));
            let _ = std::fs::remove_file(&serial);
            let source = format!(
                "#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\n\nfn sum_to(n: i64) i64 {{\n    let mut s: i64 = 0\n    let mut i: i64 = 0\n    while i < n {{\n        s = s + i\n        i = i + 1\n    }}\n    return s\n}}\n\n#[entry]\nfn _start() ! {{\n    let s: i64 = sum_to(10)\n    let addr: usize = {uart}\n    let p: *mut u32 = addr as *mut u32\n    unsafe {{ *p = (s + 65) as u32 }}\n    loop {{ }}\n}}\n"
            );
            std::fs::write(&src, source).expect("写目标机运行样例");
            let build = Command::new(lanc())
                .args([
                    "--target",
                    triple,
                    "--freestanding",
                    "--kernel-only",
                    "--image-base",
                    base,
                    opt,
                    "-o",
                ])
                .arg(&elf)
                .arg(&src)
                .output()
                .expect("跑 lanc 交叉构建");
            assert!(
                build.status.success(),
                "{triple} {opt} 构建失败：{}",
                String::from_utf8_lossy(&build.stderr)
            );

            let mut child = Command::new(&qemu)
                .args(machine_args)
                .args(["-nographic", "-monitor", "none", "-serial"])
                .arg(format!("file:{}", serial.display()))
                .args(["-kernel"])
                .arg(&elf)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .expect("启动 QEMU");
            let deadline = std::time::Instant::now() + Duration::from_secs(20);
            let mut out = String::new();
            while std::time::Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(200));
                out = String::from_utf8_lossy(&std::fs::read(&serial).unwrap_or_default())
                    .to_string();
                if out.contains('n') {
                    break;
                }
            }
            let _ = child.kill();
            let _ = child.wait();
            let _ = std::fs::remove_file(&serial);
            let _ = std::fs::remove_file(&elf);
            let _ = std::fs::remove_file(&src);
            assert!(
                out.contains('n'),
                "{triple} {opt} QEMU 串口未输出 'n'：{out:?}"
            );
            runs += 1;
        }
    }
    println!("CONFORMANCE_INVENTORY target_runs={runs}");
    assert_eq!(
        runs,
        (cases.len() - skipped) * 5,
        "目标机运行次数异常：runs={runs}, skipped={skipped}（应为 3 target × 五档 = 15）"
    );
    if skipped > 0 {
        eprintln!("目标机运行跳过 {skipped} 个 target（缺 QEMU）；已跑 {runs} 次");
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// 5) 负例 conformance：必须被拒的用例（类型/借用/移动/能力/并发/ISR/域），
///
/// `--check` 必须失败且报出预期诊断码。旧行为若有任何一条 exit 0 就是"该拒没拒"。
#[test]
fn negative_conformance_cases_are_rejected_with_expected_diagnostics() {
    // (名字, 源码主体, 期望诊断码, 额外编译参数)
    let cases: &[(&str, &str, &str, &[&str])] = &[
        (
            "cap_copy",
            "fn f(c: Cap<u8>) {\n    let b = c\n}\n",
            "E-CAP-COPY",
            &[],
        ),
        (
            "cap_forge",
            "fn f() {\n    let c: Cap<u8> = Cap(1)\n}\n",
            "E-CAP-FORGE",
            &[],
        ),
        (
            "cap_uninit",
            "fn f() {\n    let c: Cap<Mmio<u32>>\n}\n",
            "E-UNSUPPORTED",
            &[],
        ),
        (
            "cap_dup_array",
            "fn f() {\n    unsafe {\n        let cap: Cap<Mmio<u32>> = cap_from_mmio(0x1000usize)\n        let a = [cap, cap]\n    }\n}\n",
            "E-USE-AFTER-MOVE",
            &[],
        ),
        (
            "string_dup_array",
            "fn f() {\n    let a = string_new()\n    let b = [a, a]\n}\n",
            "E-USE-AFTER-MOVE",
            &[],
        ),
        (
            "use_after_move",
            "fn f() {\n    let s = string_new()\n    let t = s\n    let u = s\n}\n",
            "E-USE-AFTER-MOVE",
            &[],
        ),
        (
            "double_drop",
            "fn f() {\n    let s = string_new()\n    drop(s)\n    drop(s)\n}\n",
            "E-DOUBLE-DROP",
            &[],
        ),
        (
            "borrow_conflict",
            "fn f() {\n    let mut x = 1i64\n    let r = &x\n    x = 2i64\n    let _ = *r\n}\n",
            "E-BORROW-CONFLICT",
            &[],
        ),
        (
            "borrow_escape",
            "fn f() &i64 {\n    let x = 1i64\n    return &x\n}\n",
            "E-BORROW-ESCAPE",
            &[],
        ),
        (
            "index_oob",
            "fn f() i64 {\n    let a = [1i64, 2i64]\n    let v = a[5usize]\n    return v\n}\n",
            "E-INDEX-OOB",
            &[],
        ),
        (
            "cast_invalid",
            "struct P {\n    x: i64,\n}\nfn f(p: P) i64 {\n    return p as i64\n}\n",
            "E-CAST-INVALID",
            &[],
        ),
        (
            "type_mismatch",
            "fn f() {\n    let x: i64 = true\n}\n",
            "E-TYPE-MISMATCH",
            &[],
        ),
        (
            "domain_violation",
            "#[domain(user)]\nfn f(p: *const u32) {\n    unsafe {\n        let _ = *p\n    }\n}\n",
            "E-DOMAIN-VIOLATION",
            &[],
        ),
        (
            "unsafe_required",
            "fn f(addr: usize) {\n    let c: Cap<Mmio<u32>> = cap_from_mmio(addr)\n    let _ = c\n}\n",
            "E-UNSAFE-REQUIRED",
            &[],
        ),
        (
            "isr_bad_return",
            "#[interrupt(0)]\nfn h() i64 {\n    return 0i64\n}\n",
            "E-ISR-RET",
            &[],
        ),
        (
            "isr_alloc",
            "#[interrupt(0)]\nfn h() {\n    let s = string_new()\n    let _ = s\n}\n",
            "E-ISR-ALLOC",
            &[],
        ),
        (
            "isr_blocking_call",
            "#[blocking]\nfn b() {\n}\n#[interrupt(0)]\nfn h() {\n    b()\n}\n",
            "E-ISR-BLOCKING",
            &[],
        ),
        (
            "isr_indirect_call",
            "fn w() {\n    let _ = string_new()\n}\n#[interrupt(0)]\nfn h() {\n    let f: fn() = w\n    f()\n}\n",
            "E-ISR-INDIRECT",
            &[],
        ),
        (
            "isr_extern_call",
            "extern \"C\" fn ext_io(x: u32) u32\n#[interrupt(0)]\nfn h() {\n    let v = ext_io(1u32)\n    let _ = v\n}\n",
            "E-ISR-EXTERN",
            &[],
        ),
        (
            "isr_critical_section",
            "#[interrupt(0)]\nfn h() {\n    let cs = critical_section_enter()\n    let _ = cs\n}\n",
            "E-ISR-CS",
            &[],
        ),
        (
            "isr_non_x86_target",
            "#[interrupt(0)]\nfn h() {\n}\n",
            "E-ISR-TARGET",
            &["--target", "aarch64-unknown-none"],
        ),
        (
            "cs_effect",
            "fn f() {\n    let n = 1i64\n    let cs = critical_section_enter()\n    let s = format(\"x=@{n}\")\n    drop(cs)\n    let _ = s\n}\n",
            "E-CS-EFFECT",
            &[],
        ),
        (
            "shared_without_token",
            "fn f() {\n    let s: Shared<u64> = shared_new(0u64)\n    let v = shared_read(s, 0u64)\n    let _ = v\n}\n",
            "E-TYPE-MISMATCH",
            &[],
        ),
        (
            "semicolon",
            "fn f() {\n    let x = 1i64;\n}\n",
            "E-PARSE-SEMI",
            &[],
        ),
        (
            "unknown_attribute",
            "#[nope]\nfn f() {\n}\n",
            "E-ATTR-UNKNOWN",
            &[],
        ),
        (
            "isr_needs_reason",
            "static mut A: AtomicU64 = 0\n#[interrupt(0)]\nfn h() {\n    unsafe { atomic_store_u64(A, 1u64, 4u32) }\n}\n",
            "E-ISR-REASON",
            &[],
        ),
        (
            "shared_non_copy_payload",
            "fn f() {\n    let s: Shared<String> = shared_new(string_new())\n}\n",
            "E-UNSUPPORTED",
            &[],
        ),
        (
            "atomic_bad_order",
            "static mut A: AtomicU64 = 0\nfn f() {\n    unsafe {\n        let v = atomic_load_u64(A, 9u32)\n    }\n}\n",
            "E-UNSUPPORTED",
            &[],
        ),
        (
            "drop_shared",
            "fn f() {\n    let s: Shared<u64> = shared_new(1u64)\n    drop(s)\n}\n",
            "E-DROP-CAP",
            &[],
        ),
        (
            "match_nonexhaustive",
            "enum E {\n    A,\n    B,\n}\nfn f(e: E) i64 {\n    return match e {\n        E::A => 1i64,\n    }\n}\n",
            "E-MATCH-NON-EXHAUSTIVE",
            &[],
        ),
        (
            "format_string_let",
            "fn f() {\n    let n = 1i64\n    let s = \"x=@{n}\"\n}\n",
            "E-FORMAT-NEEDS-FORMAT",
            &[],
        ),
        (
            "no_alloc_allocates",
            "#[no_alloc]\nfn f() {\n    let s = string_new()\n}\n",
            "E-UNSUPPORTED",
            &[],
        ),
        (
            "borrow_read_write_conflict",
            "fn f() {\n    let mut x = 1i64\n    let r = &mut x\n    let q = &x\n    let _ = *r\n    let _ = *q\n}\n",
            "E-BORROW-CONFLICT",
            &[],
        ),
        (
            "static_pointer_not_sync",
            "static P: *const u64 = 0usize as *const u64\nfn f() {\n}\n",
            "E-STATIC-NOT-SYNC",
            &[],
        ),
        // ---- 第 229 轮：GAP-25 负例扩面（223–228 新诊断）----
        (
            "vec_get_owned",
            "fn f() {\n    let mut v: Vec<String> = vec_new()\n    vec_push(v, string_new())\n    let s = vec_get(v, 0usize)\n}\n",
            "E-UNSUPPORTED",
            &[],
        ),
        (
            "vec_index_owned",
            "fn f() {\n    let mut v: Vec<String> = vec_new()\n    vec_push(v, string_new())\n    let s = v[0usize]\n}\n",
            "E-UNSUPPORTED",
            &[],
        ),
        (
            "vec_index_bad_index",
            "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    let i = 0i64\n    let x = v[i]\n}\n",
            "E-UNSUPPORTED",
            &[],
        ),
        (
            "vec_insert_immut",
            "fn f() {\n    let v: Vec<i64> = vec_new()\n    vec_insert(v, 0usize, 1i64)\n}\n",
            "E-TYPE-MISMATCH",
            &[],
        ),
        (
            "vec_remove_bad_index",
            "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    let i = 0i64\n    let x = vec_remove(v, i)\n}\n",
            "E-TYPE-MISMATCH",
            &[],
        ),
        (
            "cs_vec_insert_effect",
            "fn f() {\n    let mut v: Vec<u64> = vec_new()\n    let cs = critical_section_enter()\n    vec_insert(v, 0usize, 1u64)\n}\n",
            "E-CS-EFFECT",
            &[],
        ),
        (
            "use_after_vec_insert",
            "fn f() {\n    let mut v: Vec<String> = vec_new()\n    let s = string_new()\n    vec_insert(v, 0usize, s)\n    let x = s\n}\n",
            "E-USE-AFTER-MOVE",
            &[],
        ),
    ];
    report_case_groups("negative", "core", cases.iter().map(|c| c.0));
    println!("CONFORMANCE_INVENTORY negative={}", cases.len());
    let d = workdir("negative");
    for (name, body, expected, extra) in cases {
        let path = d.join(format!("{name}.man"));
        std::fs::write(&path, format!("{HEADER}{body}")).expect("写负例源");
        let mut cmd = Command::new(lanc());
        cmd.arg("--check");
        cmd.args(*extra);
        let out = cmd.arg(&path).output().expect("跑 lanc --check");
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(
            !out.status.success(),
            "{name}: 该拒没拒（应报 {expected}，却 exit 0）"
        );
        assert!(
            err.contains(expected),
            "{name}: 期望 {expected}，实际 stderr={err}"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// 6) 宿主可执行文件可复现：同一源码相隔 >1 秒构建两次，产物逐字节相同（`-O0`/`-O2`）。
///
/// 第 160 轮前实测：Windows PE 只有 1 字节不同（COFF TimeDateStamp），其余逐字节相同；
/// 宿主链接加 `-Wl,/Brepro` 后两次构建 SHA256 一致（lld-link 用内容哈希派生时间戳）。
#[test]
fn host_executable_build_is_reproducible() {
    let d = workdir("repro");
    let src = d.join("repro.man");
    std::fs::write(
        &src,
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    let mut s = 0i64\n    for i in 0i64..10i64 {\n        s = s + i\n    }\n    return s\n}\n",
    )
    .expect("写可复现样例");
    for opt in ["-O0", "-O2"] {
        let a = d.join(format!("repro-{opt}-a.exe"));
        let b = d.join(format!("repro-{opt}-b.exe"));
        let build = |out: &std::path::Path| {
            let r = run_with_link_retry(|| {
                let mut c = Command::new(lanc());
                c.args([opt, "-o"]).arg(out).arg(&src);
                c
            });
            assert!(
                r.status.success(),
                "{opt} 构建失败：{}",
                String::from_utf8_lossy(&r.stderr)
            );
        };
        build(&a);
        std::thread::sleep(Duration::from_millis(1100));
        build(&b);
        let bytes_a = std::fs::read(&a).expect("读产物 A");
        let bytes_b = std::fs::read(&b).expect("读产物 B");
        assert!(
            bytes_a.len() > 1000,
            "{opt} 产物异常小：{} 字节",
            bytes_a.len()
        );
        assert_eq!(
            bytes_a, bytes_b,
            "{opt} 两次构建产物不一致（不可复现）——检查 PE 时间戳/路径嵌入"
        );
        let run = Command::new(&a).output().expect("跑产物");
        assert_eq!(
            run.status.code(),
            Some(45),
            "{opt} 产物运行退出码不对：{:?}",
            run.status.code()
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// 7) 第 165 轮：**-g 宿主 exe 可复现**（GAP-25）。
///
/// Windows 上 clang `-g` 默认走 CodeView/PDB：RSDS GUID、调试目录时间戳、PDB 路径让同一输入
/// 两次构建不同。宿主链接附加 `/debug:none`（关 CodeView/PDB）再 `/debug:dwarf`（保留 DWARF，
/// DAP 需要）后，`-O0`/`-O2` 两次构建逐字节相同。非 Windows 尚未验证，先如实跳过。
#[test]
fn host_debug_executable_build_is_reproducible() {
    if !cfg!(windows) {
        eprintln!("跳过：-g 宿主 exe 可复现目前只在 Windows 验证");
        return;
    }
    let d = workdir("repro-debug");
    let src = d.join("repro-debug.man");
    std::fs::write(
        &src,
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    let mut s = 0i64\n    for i in 0i64..10i64 {\n        s = s + i\n    }\n    return s\n}\n",
    )
    .expect("写 -g 可复现样例");
    for opt in ["-O0", "-O2"] {
        let a = d.join(format!("repro-debug-{opt}-a.exe"));
        let b = d.join(format!("repro-debug-{opt}-b.exe"));
        let build = |out: &std::path::Path| {
            let r = run_with_link_retry(|| {
                let mut c = Command::new(lanc());
                c.args([opt, "-g", "-o"]).arg(out).arg(&src);
                c
            });
            assert!(
                r.status.success(),
                "{opt} -g 构建失败：{}",
                String::from_utf8_lossy(&r.stderr)
            );
        };
        build(&a);
        std::thread::sleep(Duration::from_millis(1100));
        build(&b);
        let bytes_a = std::fs::read(&a).expect("读 -g 产物 A");
        let bytes_b = std::fs::read(&b).expect("读 -g 产物 B");
        assert!(
            bytes_a.len() > 1000,
            "{opt} -g 产物异常小：{} 字节",
            bytes_a.len()
        );
        assert_eq!(&bytes_a[..2], b"MZ", "{opt} -g 产物不是 PE");
        let text = String::from_utf8_lossy(&bytes_a);
        assert!(
            text.contains(".debug_info") && text.contains(".debug_line"),
            "{opt} -g 丢了 DWARF 段（DAP 会断）"
        );
        assert_eq!(
            bytes_a, bytes_b,
            "{opt} -g 两次构建产物不一致（不可复现）——检查 PDB/RSDS/时间戳"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// 8) 第 163 轮：**freestanding 产物可复现**（可启动内核镜像 + `--kernel-only` 裸内核 ELF）。
///
/// 同源码相隔 >1 秒两次构建逐字节相同（`ld.lld` 链接；Windows 宿主实测）。
#[test]
fn freestanding_kernel_build_is_reproducible() {
    let d = workdir("repro-elf");
    let src = d.join("k.man");
    std::fs::write(
        &src,
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n#[entry]\nfn _start() {\n    loop { }\n}\n",
    )
    .expect("写内核源");
    for (tag, extra) in [
        ("full", Vec::<&str>::new()),
        ("kernel", vec!["--kernel-only"]),
    ] {
        let a = d.join(format!("{tag}-a.elf"));
        let b = d.join(format!("{tag}-b.elf"));
        let build = |out: &std::path::Path| {
            let r = run_with_link_retry(|| {
                let mut cmd = Command::new(lanc());
                cmd.arg("--freestanding");
                cmd.args(&extra);
                cmd.arg("-o").arg(out).arg(&src);
                cmd
            });
            assert!(
                r.status.success(),
                "{tag} freestanding 构建失败：{}",
                String::from_utf8_lossy(&r.stderr)
            );
        };
        build(&a);
        std::thread::sleep(Duration::from_millis(1100));
        build(&b);
        let ba = std::fs::read(&a).expect("读 ELF A");
        let bb = std::fs::read(&b).expect("读 ELF B");
        assert!(ba.len() > 1000, "{tag} 产物异常小：{}", ba.len());
        assert_eq!(&ba[..4], b"\x7fELF", "{tag} 产物不是 ELF");
        assert_eq!(
            ba, bb,
            "{tag} 两次构建不一致（不可复现）——检查链接器时间戳/build-id/路径"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}

fn pos_case(name: &str, body: &str, expected: &str) -> (String, String, String) {
    (name.to_string(), body.to_string(), expected.to_string())
}

fn neg_case(name: &str, body: &str, expected: &str) -> (String, String, String) {
    (name.to_string(), body.to_string(), expected.to_string())
}

fn int_ops_case(name: &str, ty: &str, a: i64, b: i64) -> (String, String, String) {
    let body = format!(
        "fn main() i64 {{\n    let a: {ty} = {a}{ty}\n    let b: {ty} = {b}{ty}\n    let two: {ty} = 2\n    let sum: {ty} = a + b\n    let diff: {ty} = a - b\n    let prod: {ty} = a * two\n    let quot: {ty} = a / b\n    let rem: {ty} = a % b\n    print(\"@{{sum}} @{{diff}} @{{prod}} @{{quot}} @{{rem}}\")\n    return 0i64\n}}\n"
    );
    let expected = format!("{} {} {} {} {}", a + b, a - b, a * 2, a / b, a % b);
    (name.to_string(), body, expected)
}

fn cast_case(
    name: &str,
    from: &str,
    to: &str,
    lit: &str,
    expected: &str,
) -> (String, String, String) {
    let body = format!(
        "fn main() i64 {{\n    let x: {from} = {lit}{from}\n    let y: {to} = x as {to}\n    print(\"@{{y}}\")\n    return 0i64\n}}\n"
    );
    (name.to_string(), body, expected.to_string())
}

/// 额外正例（A 组，31 条）：8 种整数类型的算术矩阵、负数减法、一元负号、12 种整数转换、
/// bool/char 转换、浮点取负/转换/格式化、`unchecked`、while+continue。
fn extra_positive_cases_a() -> Vec<(String, String, String)> {
    let mut cases = Vec::new();
    for (ty, a, b) in [
        ("i8", 41i64, 7i64),
        ("i16", 1000i64, 7i64),
        ("i32", 100000i64, 7i64),
        ("i64", 1000000i64, 7i64),
        ("u8", 100i64, 7i64),
        ("u16", 1000i64, 7i64),
        ("u32", 1000000i64, 7i64),
        ("u64", 1000000i64, 7i64),
    ] {
        cases.push(int_ops_case(&format!("int_ops_{ty}"), ty, a, b));
    }
    cases.push(int_ops_case("int_ops_i8_negative", "i8", 7, 41));

    cases.push(pos_case(
        "unary_minus_i32",
        r#"fn main() i64 {
    let x: i32 = 5i32
    let y: i32 = -x
    print("@{y}")
    return 0i64
}
"#,
        "-5",
    ));

    for (name, from, to, lit, expected) in [
        ("cast_i8_to_i64", "i8", "i64", "-5", "-5"),
        ("cast_i8_to_i32", "i8", "i32", "-5", "-5"),
        ("cast_i16_to_i64", "i16", "i64", "-300", "-300"),
        ("cast_i32_to_i64", "i32", "i64", "-100000", "-100000"),
        ("cast_i64_to_i32", "i64", "i32", "100000", "100000"),
        ("cast_u8_to_u64", "u8", "u64", "200", "200"),
        ("cast_u8_to_i64", "u8", "i64", "200", "200"),
        ("cast_u16_to_u32", "u16", "u32", "60000", "60000"),
        ("cast_u32_to_u64", "u32", "u64", "4000000000", "4000000000"),
        ("cast_u64_to_u32", "u64", "u32", "4000000000", "4000000000"),
        ("cast_i64_to_u64", "i64", "u64", "123", "123"),
        ("cast_u32_to_i64", "u32", "i64", "3000000000", "3000000000"),
    ] {
        cases.push(cast_case(name, from, to, lit, expected));
    }

    cases.push(pos_case(
        "bool_to_i64",
        r#"fn main() i64 {
    let b = 1i64 < 2i64
    let n: i64 = b as i64
    print("@{n}")
    return 0i64
}
"#,
        "1",
    ));
    cases.push(pos_case(
        "char_to_u32",
        r#"fn main() i64 {
    let c = 'A'
    let n: u32 = c as u32
    print("@{n}")
    return 0i64
}
"#,
        "65",
    ));
    cases.push(pos_case(
        "f32_to_f64",
        r#"fn main() i64 {
    let x: f32 = 1.5f32
    let y: f64 = x as f64
    print("@{y}")
    return 0i64
}
"#,
        "1.5",
    ));
    cases.push(pos_case(
        "f64_to_f32",
        r#"fn main() i64 {
    let x: f64 = 2.25
    let y: f32 = x as f32
    print("@{y}")
    return 0i64
}
"#,
        "2.25",
    ));
    cases.push(pos_case(
        "int_to_f64",
        r#"fn main() i64 {
    let x: i64 = 5i64
    let y: f64 = x as f64 + 0.5
    print("@{y}")
    return 0i64
}
"#,
        "5.5",
    ));
    cases.push(pos_case(
        "float_negative_cast",
        r#"fn main() i64 {
    let x: f64 = 0.0 - 3.9
    let y: i64 = x as i64
    print("@{y}")
    return 0i64
}
"#,
        "-3",
    ));
    cases.push(pos_case(
        "float_neg",
        r#"fn main() i64 {
    let x: f64 = 1.5
    let y: f64 = 0.0 - x
    print("@{y}")
    return 0i64
}
"#,
        "-1.5",
    ));
    cases.push(pos_case(
        "unchecked_arith",
        r#"fn main() i64 {
    let mut x: i64 = 0i64
    unchecked {
        x = 2i64 + 3i64 * 4i64
    }
    print("@{x}")
    return 0i64
}
"#,
        "14",
    ));
    cases.push(pos_case(
        "while_continue_sum",
        r#"fn main() i64 {
    let mut i = 0i64
    let mut s = 0i64
    while i < 10i64 {
        if i % 3i64 == 0i64 {
            i = i + 1i64
            continue
        }
        s = s + i
        i = i + 1i64
    }
    print("@{s}")
    return 0i64
}
"#,
        "27",
    ));
    cases
}

/// 额外正例（B 组，30 条）：循环/递归、struct 方法/关联函数/嵌套/Copy、enum、trait/dyn Fn、
/// 切片/数组/Vec、String/format、原子/volatile/static/裸指针。
#[allow(clippy::vec_init_then_push)]
fn extra_positive_cases_b() -> Vec<(String, String, String)> {
    let mut cases = Vec::new();
    cases.push(pos_case(
        "loop_break_sum",
        r#"fn main() i64 {
    let mut i = 0i64
    let mut s = 0i64
    loop {
        i = i + 1i64
        if i > 10i64 {
            break
        }
        s = s + i
    }
    print("@{s}")
    return 0i64
}
"#,
        "55",
    ));
    cases.push(pos_case(
        "for_vars_range",
        r#"fn main() i64 {
    let a = 2i64
    let b = 6i64
    let mut s = 0i64
    for i in a..b {
        s = s + i
    }
    print("@{s}")
    return 0i64
}
"#,
        "14",
    ));
    cases.push(pos_case(
        "for_empty_range",
        r#"fn main() i64 {
    let a = 5i64
    let b = 5i64
    let mut s = 0i64
    for i in a..b {
        s = s + i
    }
    print("@{s}")
    return 0i64
}
"#,
        "0",
    ));
    cases.push(pos_case(
        "gcd_recursion",
        r#"fn gcd(a: i64, b: i64) i64 {
    if b == 0i64 {
        return a
    }
    return gcd(b, a % b)
}
fn main() i64 {
    print("@{gcd(48i64, 18i64)}")
    return 0i64
}
"#,
        "6",
    ));
    cases.push(pos_case(
        "sum_digits",
        r#"fn sum_digits(n: i64) i64 {
    let mut x = n
    let mut s = 0i64
    while x > 0i64 {
        s = s + x % 10i64
        x = x / 10i64
    }
    return s
}
fn main() i64 {
    print("@{sum_digits(12345i64)}")
    return 0i64
}
"#,
        "15",
    ));
    cases.push(pos_case(
        "nested_break_continue",
        r#"fn main() i64 {
    let mut s = 0i64
    for i in 0i64..4i64 {
        for j in 0i64..4i64 {
            if j == 2i64 {
                continue
            }
            if j == 3i64 {
                break
            }
            s = s + i * 10i64 + j
        }
    }
    print("@{s}")
    return 0i64
}
"#,
        "124",
    ));
    cases.push(pos_case(
        "early_return_in_loop",
        r#"fn find(n: i64) i64 {
    let mut i = 0i64
    while i < 100i64 {
        if i * i == n {
            return i
        }
        i = i + 1i64
    }
    return 0i64 - 1i64
}
fn main() i64 {
    print("@{find(49i64)} @{find(50i64)}")
    return 0i64
}
"#,
        "7 -1",
    ));
    cases.push(pos_case(
        "struct_method_mut",
        r#"struct Counter {
    n: i64,
}
impl Counter {
    fn inc(&mut self) {
        self.n = self.n + 1i64
    }
}
fn main() i64 {
    let mut c = Counter(41i64)
    c.inc()
    print("@{c.n}")
    return 0i64
}
"#,
        "42",
    ));
    cases.push(pos_case(
        "struct_assoc_new",
        r#"struct P {
    x: i64,
    y: i64,
}
impl P {
    fn new(x: i64, y: i64) P {
        return P(x, y)
    }
}
fn main() i64 {
    let p: P = P::new(2i64, 5i64)
    print("@{p.x + p.y}")
    return 0i64
}
"#,
        "7",
    ));
    cases.push(pos_case(
        "struct_mixed_fields",
        r#"struct S {
    a: u8,
    b: bool,
    c: i64,
}
fn main() i64 {
    let s = S(7u8, true, 0i64 - 3i64)
    print("@{s.a} @{s.b} @{s.c}")
    return 0i64
}
"#,
        "7 true -3",
    ));
    cases.push(pos_case(
        "nested_struct",
        r#"struct Inner {
    v: i64,
}
struct Outer {
    inner: Inner,
    k: i64,
}
fn main() i64 {
    let o = Outer(Inner(3i64), 4i64)
    print("@{o.inner.v + o.k}")
    return 0i64
}
"#,
        "7",
    ));
    cases.push(pos_case(
        "struct_copy",
        r#"struct P {
    x: i64,
}
fn main() i64 {
    let p = P(5i64)
    let q = p
    print("@{p.x + q.x}")
    return 0i64
}
"#,
        "10",
    ));
    cases.push(pos_case(
        "enum_match_sum",
        r#"enum E {
    A,
    B(i64),
    C(i64, i64),
}
fn val(e: E) i64 {
    return match e {
        E::A => 0i64,
        E::B(x) => x * 2i64,
        E::C(x, y) => x + y,
    }
}
fn main() i64 {
    print("@{val(E::A) + val(E::B(4i64)) + val(E::C(2i64, 3i64))}")
    return 0i64
}
"#,
        "13",
    ));
    cases.push(pos_case(
        "trait_two_impls",
        r#"trait Val {
    fn val(&self) i64
}
struct A {
    n: i64,
}
struct B {
    n: i64,
}
impl Val for A {
    fn val(&self) i64 {
        return self.n + 1i64
    }
}
impl Val for B {
    fn val(&self) i64 {
        return self.n * 2i64
    }
}
fn main() i64 {
    let a = A(3i64)
    let b = B(4i64)
    print("@{a.val() + b.val()}")
    return 0i64
}
"#,
        "12",
    ));
    cases.push(pos_case(
        "dyn_fn_closure",
        r#"fn apply(f: &dyn Fn(i64) -> i64, x: i64) i64 {
    return f(x)
}
fn main() i64 {
    let n = 10i64
    let c = |x: i64| -> i64 {
        return x + n
    }
    let f: &dyn Fn(i64) -> i64 = &c as &dyn Fn(i64) -> i64
    print("@{apply(f, 5i64)}")
    return 0i64
}
"#,
        "15",
    ));
    cases.push(pos_case(
        "slice_mut_param",
        r#"fn inc_all(xs: &mut [i64]) {
    let mut i = 0usize
    while i < xs.len {
        xs[i] = xs[i] + 1i64
        i = i + 1usize
    }
}
fn main() i64 {
    let mut a: [i64; 3] = [1i64, 2i64, 3i64]
    inc_all(&mut a)
    print("@{a[0]}@{a[1]}@{a[2]}")
    return 0i64
}
"#,
        "234",
    ));
    cases.push(pos_case(
        "slice_len_index",
        r#"fn info(xs: &[i64]) i64 {
    let n = xs.len
    return xs[n - 1usize] + (n as i64)
}
fn main() i64 {
    let a: [i64; 4] = [10i64, 20i64, 30i64, 40i64]
    print("@{info(&a)}")
    return 0i64
}
"#,
        "44",
    ));
    cases.push(pos_case(
        "array_var_index_sum",
        r#"fn main() i64 {
    let a = [1i64, 2i64, 3i64, 4i64, 5i64]
    let mut i = 0usize
    let mut s = 0i64
    while i < 5usize {
        s = s + a[i]
        i = i + 1usize
    }
    print("@{s}")
    return 0i64
}
"#,
        "15",
    ));
    cases.push(pos_case(
        "array_u8_sum",
        r#"fn main() i64 {
    let a: [u8; 4] = [1u8, 2u8, 3u8, 4u8]
    let mut s: u8 = 0u8
    for x in a {
        s = s + x
    }
    print("@{s}")
    return 0i64
}
"#,
        "10",
    ));
    cases.push(pos_case(
        "vec_ops",
        r#"fn main() i64 {
    let mut v: Vec<i64> = vec_new()
    vec_push(v, 10i64)
    vec_push(v, 20i64)
    let len1 = vec_len(v)
    let got = vec_get(v, 1usize)
    vec_set(v, 0usize, 11i64)
    let got0 = vec_get(v, 0usize)
    print("@{len1} @{got} @{got0}")
    return 0i64
}
"#,
        "2 20 11",
    ));
    cases.push(pos_case(
        "vec_pop_clear",
        r#"fn main() i64 {
    let mut v: Vec<i64> = vec_new()
    vec_push(v, 7i64)
    vec_push(v, 8i64)
    let p = vec_pop(v)
    let len1 = vec_len(v)
    vec_clear(v)
    let len2 = vec_len(v)
    print("@{p} @{len1} @{len2}")
    return 0i64
}
"#,
        "8 1 0",
    ));
    cases.push(pos_case(
        "string_ops",
        r#"fn main() i64 {
    let mut s: String = string_new()
    string_push_str(s, "ab")
    string_push_str(s, "cd")
    let n = string_len(s)
    let eq = string_eq_str(s, "abcd")
    unsafe { string_free(s) }
    print("@{n} @{eq}")
    return 0i64
}
"#,
        "4 true",
    ));
    cases.push(pos_case(
        "string_from_eq",
        r#"fn main() i64 {
    let mut a: String = string_from("hello")
    let mut b: String = string_from("world")
    let eq = string_eq(a, b)
    let sc = str_eq("abc", "abc")
    let ne = str_eq("abc", "abd")
    unsafe { string_free(a) }
    unsafe { string_free(b) }
    print("@{eq} @{sc} @{ne}")
    return 0i64
}
"#,
        "false true false",
    ));
    cases.push(pos_case(
        "format_string",
        r#"fn main() i64 {
    let n = 7i64
    let s: String = format("x=@{n}")
    let eq = string_eq_str(s, "x=7")
    unsafe { string_free(s) }
    print("@{eq}")
    return 0i64
}
"#,
        "true",
    ));
    cases.push(pos_case(
        "format_into_err",
        r#"fn main() i64 {
    let mut buf: [u8; 4] = [0u8; 4]
    let r: Result<usize, usize> = format_into(&mut buf, "@{12345}")
    let code = match r {
        Result::Ok(n) => n as i64,
        Result::Err(e) => e as i64,
    }
    print("@{code}")
    return 0i64
}
"#,
        "5",
    ));
    cases.push(pos_case(
        "atomic_xchg_cmpxchg",
        r#"static mut A: AtomicU64 = 0
fn main() i64 {
    unsafe {
        let a1 = atomic_fetch_add_u64(A, 5u64, 4u32)
        let a2 = atomic_xchg_u64(A, 9u64, 4u32)
        let a3 = atomic_cmpxchg_u64(A, 9u64, 11u64, 4u32)
        let a4 = atomic_cmpxchg_u64(A, 9u64, 13u64, 4u32)
        let v = atomic_load_u64(A, 4u32)
        print("@{a1} @{a2} @{a3} @{a4} @{v}")
    }
    return 0i64
}
"#,
        "0 5 9 11 11",
    ));
    cases.push(pos_case(
        "atomic_u32_orders",
        r#"static mut B: AtomicU32 = 0
fn main() i64 {
    unsafe {
        atomic_store_u32(B, 3u32, 0u32)
        let a = atomic_load_u32(B, 0u32)
        atomic_store_u32(B, 4u32, 4u32)
        let b = atomic_load_u32(B, 4u32)
        let c = atomic_fetch_add_u32(B, 6u32, 4u32)
        let d = atomic_load_u32(B, 4u32)
        print("@{a} @{b} @{c} @{d}")
    }
    return 0i64
}
"#,
        "3 4 4 10",
    ));
    cases.push(pos_case(
        "volatile_ops",
        r#"fn main() i64 {
    let mut reg: Volatile<u32> = volatile_new(0u32)
    unsafe {
        volatile_write(reg, 7u32)
    }
    let mut v: u32 = 0u32
    unsafe {
        v = volatile_read(reg)
    }
    print("@{v}")
    return 0i64
}
"#,
        "7",
    ));
    cases.push(pos_case(
        "static_read",
        r#"static X: u64 = 7
fn main() i64 {
    unsafe {
        print("@{*X}")
    }
    return 0i64
}
"#,
        "7",
    ));
    cases.push(pos_case(
        "raw_pointer_write",
        r#"fn main() i64 {
    let mut x = 5i64
    unsafe {
        let p = (&mut x) as *mut i64
        *p = *p + 2i64
    }
    print("@{x}")
    return 0i64
}
"#,
        "7",
    ));
    cases
}

/// 额外负例（77 条）：类型/名字/语法/泛型/属性、借用/移动/Cap、unsafe/域/asm/ISR/CS/原子、
/// trait/format/static。全部要求 `--check` 非 0 且 stderr 含预期诊断码。
#[allow(clippy::vec_init_then_push)]
fn extra_negative_cases() -> Vec<(String, String, String)> {
    let mut cases = Vec::new();
    cases.push(neg_case(
        "assign_immutable",
        r#"fn f() {
    let x = 1i64
    x = 2i64
}
"#,
        "E-ASSIGN-IMMUTABLE",
    ));
    cases.push(neg_case(
        "assign_immutable_field",
        r#"struct P {
    x: i64,
}
fn f() {
    let p = P(1i64)
    p.x = 2i64
}
"#,
        "E-ASSIGN-IMMUTABLE",
    ));
    cases.push(neg_case(
        "assign_immutable_array_elem",
        r#"fn f() {
    let a = [1i64, 2i64]
    a[0] = 3i64
}
"#,
        "E-ASSIGN-IMMUTABLE",
    ));
    cases.push(neg_case(
        "call_arity_few",
        r#"fn g(a: i64) {
}
fn f() {
    g()
}
"#,
        "E-CALL-ARITY",
    ));
    cases.push(neg_case(
        "call_arity_many",
        r#"fn g() {
}
fn f() {
    g(1i64)
}
"#,
        "E-CALL-ARITY",
    ));
    cases.push(neg_case(
        "return_type_mismatch",
        r#"fn f() i64 {
    return true
}
"#,
        "E-TYPE-MISMATCH",
    ));
    cases.push(neg_case(
        "add_mixed_types",
        r#"fn f() {
    let x = 1i64 + 1i32
}
"#,
        "E-TYPE-MISMATCH",
    ));
    cases.push(neg_case(
        "if_cond_not_bool",
        r#"fn f() {
    if 1i64 {
    }
}
"#,
        "E-TYPE-MISMATCH",
    ));
    cases.push(neg_case(
        "undefined_name",
        r#"fn f() {
    let x = nope
}
"#,
        "E-RESOLVE-UNDEFINED",
    ));
    cases.push(neg_case(
        "duplicate_function",
        r#"fn g() {
}
fn g() {
}
"#,
        "E-RESOLVE-DUPLICATE",
    ));
    cases.push(neg_case(
        "duplicate_struct_field",
        r#"struct P {
    x: i64,
    x: i64,
}
"#,
        "E-RESOLVE-DUPLICATE",
    ));
    cases.push(neg_case(
        "unknown_dyn_trait",
        r#"fn take(s: &dyn Nope) i64 {
    return 0i64
}
"#,
        "E-TYPE-UNKNOWN",
    ));
    cases.push(neg_case(
        "missing_type",
        r#"fn f() {
    let x
}
"#,
        "E-MISSING-TYPE",
    ));
    cases.push(neg_case(
        "infer_ambiguous",
        r#"fn f() {
    let a = []
}
"#,
        "E-INFER-AMBIGUOUS",
    ));
    cases.push(neg_case(
        "vec_new_no_context",
        r#"fn f() {
    let v = vec_new()
    let _ = v
}
"#,
        "E-INFER-AMBIGUOUS",
    ));
    cases.push(neg_case(
        "lit_range",
        r#"fn f() {
    let x = 5000000000
}
"#,
        "E-LIT-RANGE",
    ));
    cases.push(neg_case(
        "lex_char",
        r#"fn f() {
    let c = 'ab'
}
"#,
        "E-LEX-CHAR",
    ));
    cases.push(neg_case(
        "parse_error",
        r#"fn f(x: i64) i64 {
    return match x {
        Result::Ok(v) => {
            return v
        },
    }
}
"#,
        "E-PARSE",
    ));
    cases.push(neg_case(
        "generic_rc",
        r#"fn f(r: Rc<u32>) i64 {
    let _ = r
    return 0i64
}
"#,
        "E-UNSUPPORTED",
    ));
    // 2027-01-01 GL-04f 修正：原 `user_generic` 负例（`struct Foo<T>` 期望 E-UNSUPPORTED）是
    // GL-04b 用户泛型落地（S2，2027-01-01）前的陈旧期望——泛型 struct 已支持，负例改测
    // 仍未实现的泛型 trait 声明（GL-04b 后续切片 → E-UNSUPPORTED）。
    cases.push(neg_case(
        "user_generic_trait_decl",
        r#"trait Tr<T> {
    fn f(&self) i64
}
fn main() i64 {
    return 0i64
}
"#,
        "E-UNSUPPORTED",
    ));
    cases.push(neg_case(
        "packed_enum",
        r#"#[repr(packed)]
enum E {
    A,
    B,
}
"#,
        "E-UNSUPPORTED",
    ));
    cases.push(neg_case(
        "bare_slice",
        r#"fn f() {
    let x: [i64] = 0
}
"#,
        "E-UNSUPPORTED",
    ));
    cases.push(neg_case(
        "by_value_recursive",
        r#"struct A {
    b: B,
}
struct B {
    a: A,
}
"#,
        "E-UNSUPPORTED",
    ));
    cases.push(neg_case(
        "repr_rust_struct",
        r#"#[repr(Rust)]
struct S {
    x: i32,
}
"#,
        "E-ATTR-UNSUPPORTED",
    ));
    cases.push(neg_case(
        "repr_c_on_fn",
        r#"#[repr(C)]
fn f() {
}
"#,
        "E-ATTR-UNSUPPORTED",
    ));
    cases.push(neg_case(
        "deprecated_on_struct",
        r#"#[deprecated]
struct S {
    a: i64,
}
"#,
        "E-ATTR-UNSUPPORTED",
    ));
    cases.push(neg_case(
        "undersized_align_static",
        r#"#[repr(align(4))]
static X: u64 = 0
"#,
        "E-ATTR-VALUE",
    ));
    cases.push(neg_case(
        "borrow_two_mut",
        r#"fn f() {
    let mut x = 1i64
    let a = &mut x
    let b = &mut x
    let _ = a
    let _ = b
}
"#,
        "E-BORROW-CONFLICT",
    ));
    cases.push(neg_case(
        "borrow_move_conflict",
        r#"fn f() {
    let s = string_new()
    let r: &String = &s
    let t = s
    let _ = t
    let _ = r
}
"#,
        "E-BORROW-CONFLICT",
    ));
    cases.push(neg_case(
        "borrow_return_mut_ref",
        r#"fn f() &mut i64 {
    let mut x = 1i64
    return &mut x
}
"#,
        "E-BORROW-ESCAPE",
    ));
    cases.push(neg_case(
        "ref_arith",
        r#"fn f() i64 {
    let x = 1i64
    let r = &x
    return r + 1i64
}
"#,
        "E-REF-ARITH",
    ));
    cases.push(neg_case(
        "move_struct_with_string",
        r#"struct S {
    s: String,
}
fn f() {
    let a = S(string_new())
    let b = a
    let c = a
}
"#,
        "E-USE-AFTER-MOVE",
    ));
    cases.push(neg_case(
        "move_vec",
        r#"fn f() {
    let v: Vec<i64> = vec_new()
    let w = v
    let x = v
}
"#,
        "E-USE-AFTER-MOVE",
    ));
    cases.push(neg_case(
        "use_after_drop",
        r#"fn f() {
    let s = string_new()
    drop(s)
    let n = string_len(s)
}
"#,
        "E-USE-AFTER-MOVE",
    ));
    cases.push(neg_case(
        "cap_use_after_move",
        r#"fn take(c: Cap<Mmio<u32>>) {
}
fn f() {
    unsafe {
        let c: Cap<Mmio<u32>> = cap_from_mmio(0x1000usize)
        take(c)
        take(c)
    }
}
"#,
        "E-USE-AFTER-MOVE",
    ));
    cases.push(neg_case(
        "double_drop_vec",
        r#"fn f() {
    let v: Vec<i64> = vec_new()
    drop(v)
    drop(v)
}
"#,
        "E-DOUBLE-DROP",
    ));
    cases.push(neg_case(
        "drop_copy",
        r#"fn f() {
    let x = 1i64
    drop(x)
}
"#,
        "E-DROP-COPY",
    ));
    cases.push(neg_case(
        "drop_cap",
        r#"fn f() {
    unsafe {
        let c: Cap<Mmio<u32>> = cap_from_mmio(0x1000usize)
        drop(c)
    }
}
"#,
        "E-DROP-CAP",
    ));
    cases.push(neg_case(
        "shared_copy",
        r#"fn f() {
    let s: Shared<u64> = shared_new(1u64)
    let t = s
    let u = s
}
"#,
        "E-USE-AFTER-MOVE",
    ));
    cases.push(neg_case(
        "volatile_read_needs_unsafe",
        r#"fn f(v: Volatile<u32>) u32 {
    return volatile_read(v)
}
"#,
        "E-UNSAFE-REQUIRED",
    ));
    cases.push(neg_case(
        "static_mut_needs_unsafe",
        r#"static mut X: u64 = 0
fn f() u64 {
    return *X
}
"#,
        "E-UNSAFE-REQUIRED",
    ));
    cases.push(neg_case(
        "atomic_needs_unsafe",
        r#"static mut A: AtomicU64 = 0
fn f() u64 {
    return atomic_load_u64(A, 0u32)
}
"#,
        "E-UNSAFE-REQUIRED",
    ));
    cases.push(neg_case(
        "asm_needs_unsafe",
        r#"fn f() {
    asm!("nop")
}
"#,
        "E-UNSAFE-REQUIRED",
    ));
    cases.push(neg_case(
        "domain_asm",
        r#"#[domain(user)]
fn f() {
    unsafe {
        asm!("nop")
    }
}
"#,
        "E-DOMAIN-VIOLATION",
    ));
    cases.push(neg_case(
        "asm_bad_option",
        r#"fn f() {
    unsafe {
        asm!("nop", options(bogus))
    }
}
"#,
        "E-ASM-OPTION",
    ));
    cases.push(neg_case(
        "isr_ref_signature",
        r#"#[interrupt(0)]
fn h(x: &u64) {
}
"#,
        "E-ISR-REF-SIGNATURE",
    ));
    cases.push(neg_case(
        "isr_static_mut_read",
        r#"static mut X: u64 = 0
#[interrupt(0)]
fn h() {
    let mut v = 0u64
    unsafe {
        v = *X
    }
    let _ = v
}
"#,
        "E-ISR-STATIC-MUT",
    ));
    cases.push(neg_case(
        "isr_alloc_indirect",
        r#"fn make() *mut u8 {
    return alloc(8usize, 8usize)
}
#[interrupt(0)]
fn h() {
    let p = make()
    let _ = p
}
"#,
        "E-ISR-ALLOC",
    ));
    cases.push(neg_case(
        "isr_blocking_indirect",
        r#"#[blocking]
fn b() {
}
fn helper() {
    b()
}
#[interrupt(0)]
fn h() {
    helper()
}
"#,
        "E-ISR-BLOCKING",
    ));
    cases.push(neg_case(
        "isr_indirect_ptr",
        r#"fn w() {
}
#[interrupt(0)]
fn h() {
    let f: fn() = w
    f()
}
"#,
        "E-ISR-INDIRECT",
    ));
    cases.push(neg_case(
        "cs_vec_push",
        r#"fn f() {
    let mut v: Vec<u64> = vec_new()
    let cs = critical_section_enter()
    vec_push(v, 1u64)
}
"#,
        "E-CS-EFFECT",
    ));
    cases.push(neg_case(
        "cs_print",
        r#"fn f() {
    let cs = critical_section_enter()
    print("x=@{1}")
    drop(cs)
}
"#,
        "E-CS-EFFECT",
    ));
    cases.push(neg_case(
        "shared_write_no_token",
        r#"fn f() {
    let s: Shared<u64> = shared_new(1u64)
    shared_write(s, 0u64, 2u64)
}
"#,
        "E-TYPE-MISMATCH",
    ));
    cases.push(neg_case(
        "load_release",
        r#"static mut A: AtomicU64 = 0
fn f() u64 {
    unsafe {
        return atomic_load_u64(A, 2u32)
    }
}
"#,
        "E-UNSUPPORTED",
    ));
    cases.push(neg_case(
        "store_acquire",
        r#"static mut A: AtomicU64 = 0
fn f() {
    unsafe {
        atomic_store_u64(A, 1u64, 1u32)
    }
}
"#,
        "E-UNSUPPORTED",
    ));
    cases.push(neg_case(
        "fence_bad_order",
        r#"fn f() {
    unsafe {
        fence(5u32)
    }
}
"#,
        "E-UNSUPPORTED",
    ));
    cases.push(neg_case(
        "load_nonconst",
        r#"static mut A: AtomicU64 = 0
fn f(o: u32) u64 {
    unsafe {
        return atomic_load_u64(A, o)
    }
}
"#,
        "E-UNSUPPORTED",
    ));
    cases.push(neg_case(
        "load_plain_ptr",
        r#"fn f(p: *mut u64) u64 {
    unsafe {
        return atomic_load_u64(p, 0u32)
    }
}
"#,
        "E-TYPE-MISMATCH",
    ));
    cases.push(neg_case(
        "store_wrong_width",
        r#"static mut A: AtomicU64 = 0
fn f() {
    unsafe {
        atomic_store_u64(A, 1u32, 0u32)
    }
}
"#,
        "E-TYPE-MISMATCH",
    ));
    cases.push(neg_case(
        "cmpxchg_arity",
        r#"static mut A: AtomicU64 = 0
fn f() u64 {
    unsafe {
        return atomic_cmpxchg_u64(A, 1u64, 0u32)
    }
}
"#,
        "E-CALL-ARITY",
    ));
    cases.push(neg_case(
        "load_wrong_atomic_ty",
        r#"fn f(p: *mut AtomicU32) u64 {
    unsafe {
        return atomic_load_u64(p, 0u32)
    }
}
"#,
        "E-TYPE-MISMATCH",
    ));
    cases.push(neg_case(
        "fence_wrong_ty",
        r#"fn f() {
    unsafe {
        fence(4i32)
    }
}
"#,
        "E-TYPE-MISMATCH",
    ));
    cases.push(neg_case(
        "format_plain_string",
        r#"fn f() {
    let s: String = format("plain")
}
"#,
        "E-FORMAT",
    ));
    cases.push(neg_case(
        "print_plain_string",
        r#"fn f() {
    print("plain")
}
"#,
        "E-FORMAT",
    ));
    cases.push(neg_case(
        "format_refchar_type",
        r#"fn f() {
    let c = 'A'
    let r: &char = &c
    let s = format("@{r}")
}
"#,
        "E-FORMAT-TYPE",
    ));
    cases.push(neg_case(
        "format_refstring_type",
        r#"fn f() {
    let s: String = string_new()
    let r: &String = &s
    let t = format("@{r}")
}
"#,
        "E-FORMAT-TYPE",
    ));
    cases.push(neg_case(
        "format_into_plain",
        r#"fn f() {
    let mut b: [u8; 4] = [0u8; 4]
    let r: Result<usize, usize> = format_into(&mut b, "plain")
    let _ = r
}
"#,
        "E-FORMAT",
    ));
    cases.push(neg_case(
        "format_into_non_buffer",
        r#"fn f() {
    let r: Result<usize, usize> = format_into(1i64, "@{1}")
    let _ = r
}
"#,
        "E-TYPE-MISMATCH",
    ));
    cases.push(neg_case(
        "kprint_host",
        r#"fn f() {
    kprint("x=@{1}")
}
"#,
        "E-UNSUPPORTED",
    ));
    cases.push(neg_case(
        "static_volatile_not_sync",
        r#"static V: Volatile<u32> = volatile_new(0u32)
"#,
        "E-STATIC-NOT-SYNC",
    ));
    cases.push(neg_case(
        "static_mmio_not_sync",
        r#"static M: Mmio<u16> = mmio_new(0u16)
"#,
        "E-STATIC-NOT-SYNC",
    ));
    cases.push(neg_case(
        "trait_missing_method",
        r#"trait Shape {
    fn area(&self) i64
    fn name(&self) i64
}
struct Circle {
    r: i64,
}
impl Shape for Circle {
    fn area(&self) i64 {
        return self.r
    }
}
"#,
        "E-TRAIT-METHOD-MISSING",
    ));
    cases.push(neg_case(
        "trait_sig_mismatch",
        r#"trait Shape {
    fn area(&self) i64
}
struct Circle {
    r: i64,
}
impl Shape for Circle {
    fn area(&self, extra: i64) i64 {
        return self.r + extra
    }
}
"#,
        "E-TYPE-MISMATCH",
    ));
    cases.push(neg_case(
        "trait_unknown",
        r#"struct Circle {
    r: i64,
}
impl Nope for Circle {
    fn area(&self) i64 {
        return self.r
    }
}
"#,
        "E-RESOLVE-UNDEFINED",
    ));
    cases.push(neg_case(
        "trait_dup_impl",
        r#"trait Shape {
    fn area(&self) i64
}
struct Circle {
    r: i64,
}
impl Shape for Circle {
    fn area(&self) i64 {
        return self.r
    }
}
impl Shape for Circle {
    fn area(&self) i64 {
        return 0i64
    }
}
"#,
        "E-RESOLVE-DUPLICATE",
    ));
    cases.push(neg_case(
        "method_not_found",
        r#"struct Circle {
    r: i64,
}
fn f() {
    let c = Circle(1i64)
    let _a = c.area()
}
"#,
        "E-METHOD-NOT-FOUND",
    ));
    cases.push(neg_case(
        "dyn_not_object_safe",
        r#"trait Shape {
    fn area(&self) i64
    fn make() i64
}
fn take(s: &dyn Shape) i64 {
    return 0i64
}
"#,
        "E-DYN-NOT-OBJECT-SAFE",
    ));
    cases
}

/// 跑一组正例：`-O0/-O1/-O2/-O3/-Os` 各一次，stdout 与期望一致、退出码 0、五档输出一致。
fn check_semantics_cases(tag: &str, cases: &[(String, String, String)]) {
    let d = workdir(tag);
    let opts = ["-O0", "-O1", "-O2", "-O3", "-Os"];
    let mut checked = 0usize;
    for (name, body, expected) in cases {
        let path = d.join(format!("{name}.man"));
        std::fs::write(&path, format!("{HEADER}{body}")).expect("写 conformance 源");
        let mut outputs: Vec<(String, Option<i32>)> = Vec::new();
        for opt in opts {
            let out = run_with_link_retry(|| {
                let mut c = Command::new(lanc());
                c.args([opt, "--run"]).arg(&path);
                c
            });
            let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
            let code = out.status.code();
            assert!(
                out.status.success(),
                "{name} {opt} 退出码 {code:?}，stderr={}",
                String::from_utf8_lossy(&out.stderr)
            );
            assert_eq!(
                stdout,
                *expected,
                "{name} {opt} 输出不对（stderr={}）",
                String::from_utf8_lossy(&out.stderr)
            );
            outputs.push((stdout, code));
            checked += 1;
        }
        for (i, o) in outputs.iter().enumerate().skip(1) {
            assert_eq!(
                outputs[0], *o,
                "{name}: {} 与 -O0 输出/退出码不一致",
                opts[i]
            );
        }
    }
    assert_eq!(checked, cases.len() * opts.len());
    let _ = std::fs::remove_dir_all(&d);
}

/// 第 164 轮：conformance 扩量（A 组 31 条正例）。
#[test]
fn extra_positive_conformance_a_is_consistent_across_optimization_levels() {
    let cases = extra_positive_cases_a();
    report_case_groups("positive", "a", cases.iter().map(|c| c.0.as_str()));
    assert_eq!(cases.len(), 31, "A 组正例数变了：{}", cases.len());
    println!("CONFORMANCE_INVENTORY positive={}", cases.len());
    check_semantics_cases("matrix-extra-a", &cases);
}

/// 第 164 轮：conformance 扩量（B 组 30 条正例）。
#[test]
fn extra_positive_conformance_b_is_consistent_across_optimization_levels() {
    let cases = extra_positive_cases_b();
    report_case_groups("positive", "b", cases.iter().map(|c| c.0.as_str()));
    assert_eq!(cases.len(), 30, "B 组正例数变了：{}", cases.len());
    println!("CONFORMANCE_INVENTORY positive={}", cases.len());
    check_semantics_cases("matrix-extra-b", &cases);
}

/// 第 164 轮：conformance 扩量（77 条负例）。
#[test]
fn extra_negative_conformance_cases_are_rejected_with_expected_diagnostics() {
    let cases = extra_negative_cases();
    report_case_groups("negative", "extra", cases.iter().map(|c| c.0.as_str()));
    assert!(
        cases.len() >= 66,
        "额外负例至少 66 条（当前 {}）",
        cases.len()
    );
    println!("CONFORMANCE_INVENTORY negative={}", cases.len());
    let d = workdir("negative-extra");
    for (name, body, expected) in &cases {
        let path = d.join(format!("{name}.man"));
        std::fs::write(&path, format!("{HEADER}{body}")).expect("写负例源");
        let out = Command::new(lanc())
            .arg("--check")
            .arg(&path)
            .output()
            .expect("跑 lanc --check");
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(
            !out.status.success(),
            "{name}: 该拒没拒（应报 {expected}，却 exit 0）"
        );
        assert!(
            err.contains(expected.as_str()),
            "{name}: 期望 {expected}，实际 stderr={err}"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}
