//! 峰值内存计算（Man 的立身之本）。
//!
//! 模型（v0.1，边界如实写在下面）：
//!
//! - **帧大小** = 参数 + 函数体内全部局部变量。v0.1 不区分作用域，同一函数里
//!   兄弟块中的变量也会被加在一起 —— 对局部变量而言这是**上界**（保守，不会漏报）。
//! - **编译器临时槽没有计入**：那要等代码生成定型。这意味着真实栈用量可能比报告更高，
//!   所以这个数字是「已知占用」而不是「保证够用」。阶段五的运行时防火墙负责兜底。
//! - **峰值** `Peak(f) = F(f) + max(Peak(被调函数))`，沿调用图取最深的一条链。
//! - 调用图有环（递归）时峰值无界，`peak` 为 `None`，由 W0203 提示，运行时栈上限兜底。

use std::collections::HashMap;

use man_frontend::{Type, TypeName};

/// 调用图里的一个节点。
#[derive(Clone, Debug, PartialEq)]
pub struct MemFn {
    pub name: String,
    /// 栈帧字节数
    pub frame: u64,
    /// 直接调用的函数（去重后有序）
    pub callees: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// 源码里没写 `budget`
    NoBudget,
    Ok,
    NearBudget,
    OverBudget,
    /// 递归导致峰值无法静态界定
    Unknown,
}

impl Verdict {
    pub fn as_str(self) -> &'static str {
        match self {
            Verdict::NoBudget => "NO BUDGET",
            Verdict::Ok => "OK",
            Verdict::NearBudget => "NEAR BUDGET",
            Verdict::OverBudget => "OVER BUDGET",
            Verdict::Unknown => "UNBOUNDED",
        }
    }
}

/// 报告里的一行。
#[derive(Clone, Debug, PartialEq)]
pub struct FnEntry {
    pub name: String,
    pub frame: u64,
    /// 从入口到它的调用链长度（1 = 直接被入口调用）
    pub depth: u32,
    pub peak: Option<u64>,
    pub callees: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MemReport {
    /// 按名字排序，保证输出稳定
    pub functions: Vec<FnEntry>,
    /// 入口函数的峰值；`None` 表示无界
    pub peak: Option<u64>,
    pub static_bytes: u64,
    pub budget: Option<u64>,
    pub verdict: Verdict,
    pub entry: Option<String>,
}

impl MemReport {
    /// 无法静态界定峰值的函数（位于递归环上或调用了环上的函数）。
    pub fn unbounded(&self) -> Vec<&str> {
        self.functions
            .iter()
            .filter(|f| f.peak.is_none())
            .map(|f| f.name.as_str())
            .collect()
    }
}

/// 类型的栈上大小（字节）。
pub fn size_of(ty: Type) -> u64 {
    match ty {
        // 指针就是 64 位地址
        Type::Ptr(_) | Type::PtrStruct(_) => 8,
        Type::Scalar(name) => size_of_scalar(name),
        // 结构体布局在 v0.3 第 2 步接入；现在还没有能持有结构体的变量
        Type::Struct(_) => 0,
    }
}

fn size_of_scalar(ty: TypeName) -> u64 {
    match ty {
        TypeName::I8 | TypeName::U8 | TypeName::Bool => 1,
        TypeName::I16 | TypeName::U16 => 2,
        TypeName::I32 | TypeName::U32 | TypeName::F32 => 4,
        TypeName::I64 | TypeName::U64 | TypeName::F64 => 8,
        // 指针 + 长度
        TypeName::Str => 16,
        TypeName::Void => 0,
    }
}

pub fn align8(bytes: u64) -> u64 {
    bytes.div_ceil(8) * 8
}

/// 汇总成报告。
pub fn build(
    mut frames: HashMap<String, MemFn>,
    entry: Option<String>,
    static_bytes: u64,
    budget: Option<u64>,
) -> MemReport {
    for node in frames.values_mut() {
        node.callees.sort();
        node.callees.dedup();
    }

    let mut peak_memo: HashMap<String, Option<u64>> = HashMap::new();
    let peak = match &entry {
        Some(name) => peak_of(name, &frames, &mut peak_memo, &mut Vec::new()),
        None => Some(0),
    };

    let mut depth_memo: HashMap<String, u32> = HashMap::new();
    let mut functions = Vec::new();
    for node in frames.values() {
        let depth = depth_of(&node.name, &frames, &mut depth_memo, &mut Vec::new());
        let fn_peak = peak_of(&node.name, &frames, &mut peak_memo, &mut Vec::new());
        functions.push(FnEntry {
            name: node.name.clone(),
            frame: node.frame,
            depth,
            peak: fn_peak,
            callees: node.callees.clone(),
        });
    }
    functions.sort_by(|a, b| a.name.cmp(&b.name));

    let verdict = match (budget, peak) {
        // 无界优先于「有没有预算」：这是内存状态，不是预算判定
        (_, None) => Verdict::Unknown,
        (None, Some(_)) => Verdict::NoBudget,
        (Some(limit), Some(p)) if p > limit => Verdict::OverBudget,
        (Some(limit), Some(p)) if p * 100 >= limit * 80 => Verdict::NearBudget,
        (Some(_), Some(_)) => Verdict::Ok,
    };

    MemReport {
        functions,
        peak,
        static_bytes,
        budget,
        verdict,
        entry,
    }
}

/// `Peak(f) = F(f) + max(Peak(被调))`；遇到环返回 `None`。
fn peak_of(
    name: &str,
    frames: &HashMap<String, MemFn>,
    memo: &mut HashMap<String, Option<u64>>,
    stack: &mut Vec<String>,
) -> Option<u64> {
    if let Some(cached) = memo.get(name) {
        return *cached;
    }

    // 还在栈上 = 成环 = 无界
    if stack.iter().any(|n| n == name) {
        return None;
    }

    let Some(node) = frames.get(name) else {
        return Some(0);
    };

    stack.push(name.to_string());

    let mut worst: Option<u64> = Some(0);
    for callee in &node.callees {
        match peak_of(callee, frames, memo, stack) {
            None => {
                worst = None;
                break;
            }
            Some(value) => {
                if let Some(current) = worst {
                    if value > current {
                        worst = Some(value);
                    }
                }
            }
        }
    }

    stack.pop();

    let result = worst.map(|w| node.frame + w);
    memo.insert(name.to_string(), result);
    result
}

fn depth_of(
    name: &str,
    frames: &HashMap<String, MemFn>,
    memo: &mut HashMap<String, u32>,
    stack: &mut Vec<String>,
) -> u32 {
    if let Some(cached) = memo.get(name) {
        return *cached;
    }
    if stack.iter().any(|n| n == name) {
        return 0;
    }

    let Some(node) = frames.get(name) else {
        return 0;
    };

    stack.push(name.to_string());
    let mut deepest = 0;
    for callee in &node.callees {
        let d = depth_of(callee, frames, memo, stack);
        if d > deepest {
            deepest = d;
        }
    }
    stack.pop();

    let depth = deepest + 1;
    memo.insert(name.to_string(), depth);
    depth
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(name: &str, frame: u64, callees: &[&str]) -> (String, MemFn) {
        (
            name.to_string(),
            MemFn {
                name: name.to_string(),
                frame,
                callees: callees.iter().map(|s| s.to_string()).collect(),
            },
        )
    }

    #[test]
    fn sizes_and_alignment() {
        assert_eq!(size_of(Type::Scalar(TypeName::I8)), 1);
        assert_eq!(size_of(Type::Scalar(TypeName::I64)), 8);
        assert_eq!(size_of(Type::Scalar(TypeName::Str)), 16);
        assert_eq!(size_of(Type::Scalar(TypeName::Void)), 0);
        assert_eq!(align8(0), 0);
        assert_eq!(align8(12), 16);
        assert_eq!(align8(16), 16);
    }

    #[test]
    fn peak_follows_the_longest_chain() {
        let frames: HashMap<String, MemFn> = [
            node("main", 16, &["a", "b"]),
            node("a", 8, &[]),
            node("b", 32, &["c"]),
            node("c", 64, &[]),
        ]
        .into_iter()
        .collect();

        let report = build(frames, Some("main".to_string()), 0, None);
        // 16 + max(8, 32 + 64)
        assert_eq!(report.peak, Some(112));
    }

    #[test]
    fn recursion_is_unbounded() {
        let frames: HashMap<String, MemFn> =
            [node("main", 16, &["fib"]), node("fib", 32, &["fib"])]
                .into_iter()
                .collect();

        let report = build(frames, Some("main".to_string()), 0, None);
        assert_eq!(report.peak, None);
        assert_eq!(report.verdict, Verdict::Unknown);
    }

    #[test]
    fn budget_verdicts() {
        let frames: HashMap<String, MemFn> = [node("main", 100, &[])].into_iter().collect();

        let ok = build(frames.clone(), Some("main".to_string()), 0, Some(1000));
        assert_eq!(ok.verdict, Verdict::Ok);

        let near = build(frames.clone(), Some("main".to_string()), 0, Some(120));
        assert_eq!(near.verdict, Verdict::NearBudget);

        let over = build(frames.clone(), Some("main".to_string()), 0, Some(80));
        assert_eq!(over.verdict, Verdict::OverBudget);

        let none = build(frames, Some("main".to_string()), 0, None);
        assert_eq!(none.verdict, Verdict::NoBudget);
    }
}
