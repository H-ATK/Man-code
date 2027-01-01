//! 整数常量求值的共享纯函数（GL-11a R1/R3）。
//!
//! 为什么放在 `l-types`：`l-mir` 的常量求值器（`eval_const_expr`）与 `l-hir` 的数组长度解析
//! 都要按**同一套** Man 整数语义算常量（溢出/除零/`MIN÷-1`/移位越界/回绕/截断）。
//! 放在这里后两边共用同一实现，避免两套语义漂移。`l-types` 不依赖 HIR/MIR/LLVM。

/// 整数位宽掩码（`bits >= 64` 时全 1）。
pub fn int_mask(bits: u16) -> u64 {
    if bits >= 64 {
        u64::MAX
    } else {
        (1u64 << bits) - 1
    }
}

/// 把位宽内的补码按有符号解释（符号扩展）。
pub fn int_sext(value: u64, bits: u16) -> i64 {
    let bits = bits.min(64);
    let shift = 64 - bits;
    ((value & int_mask(bits)) << shift) as i64 >> shift
}

/// 整数二元运算（不含比较；比较由调用方按 `int_sext`/掩码做）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
}

/// 整数二元运算的常量求值（与 Man 默认运行语义一致）：
/// - `+ - *` 溢出报错（默认 `--overflow-checks=on` 的 panic 语义，编译期前置为诊断）；
/// - `/ %` 除零、有符号 `MIN / -1`、`MIN % -1` 报错；
/// - `<< >>` 移位量必须 `0 <= amt < bits`；左移按位宽截断（同运行期 `shl`）；右移有符号算术、无符号逻辑；
/// - 位运算按位宽截断。
pub fn int_binop(op: IntOp, a: u64, b: u64, bits: u16, signed: bool) -> Result<u64, String> {
    let mask = int_mask(bits);
    let ua = a & mask;
    let ub = b & mask;
    match op {
        IntOp::Add | IntOp::Sub | IntOp::Mul => {
            if signed {
                let lo = -(1i128 << (bits.saturating_sub(1)));
                let hi = (1i128 << (bits.saturating_sub(1))) - 1;
                let x = int_sext(ua, bits) as i128;
                let y = int_sext(ub, bits) as i128;
                let r = match op {
                    IntOp::Add => x.checked_add(y),
                    IntOp::Sub => x.checked_sub(y),
                    _ => x.checked_mul(y),
                };
                match r {
                    Some(r) if r >= lo && r <= hi => Ok((r as i64 as u64) & mask),
                    _ => Err("常量表达式溢出".to_string()),
                }
            } else {
                let x = ua as u128;
                let y = ub as u128;
                let r = match op {
                    IntOp::Add => x.checked_add(y),
                    IntOp::Sub => x.checked_sub(y),
                    _ => x.checked_mul(y),
                };
                match r {
                    Some(r) if r <= mask as u128 => Ok(r as u64),
                    _ => Err("常量表达式溢出".to_string()),
                }
            }
        }
        IntOp::Div | IntOp::Rem => {
            if ub == 0 {
                return Err("常量表达式除零".to_string());
            }
            if signed {
                let x = int_sext(ua, bits);
                let y = int_sext(ub, bits);
                let min = -(1i128 << (bits.saturating_sub(1)));
                if i128::from(x) == min && y == -1 {
                    return Err("常量表达式溢出（有符号最小值除以 -1 / 取余）".to_string());
                }
                let r = if matches!(op, IntOp::Div) {
                    x / y
                } else {
                    x % y
                };
                Ok((r as u64) & mask)
            } else {
                let r = if matches!(op, IntOp::Div) {
                    ua / ub
                } else {
                    ua % ub
                };
                Ok(r)
            }
        }
        IntOp::BitAnd => Ok((ua & ub) & mask),
        IntOp::BitOr => Ok((ua | ub) & mask),
        IntOp::BitXor => Ok((ua ^ ub) & mask),
        IntOp::Shl | IntOp::Shr => {
            let amt = if signed {
                let s = int_sext(ub, bits);
                if s < 0 {
                    return Err("常量表达式移位量越界（负数）".to_string());
                }
                s as u64
            } else {
                ub
            };
            if amt >= u64::from(bits) {
                return Err(format!("常量表达式移位量越界（{amt} >= {bits}）"));
            }
            let amt = amt as u32;
            if matches!(op, IntOp::Shl) {
                Ok((ua << amt) & mask)
            } else if signed {
                let s = int_sext(ua, bits);
                Ok(((s >> amt) as u64) & mask)
            } else {
                Ok(ua >> amt)
            }
        }
    }
}

/// GL-11a（2027-01-01）：浮点常量二元运算种类（`+ - * / %`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FloatOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
}

/// GL-11a（2027-01-01）：常量比较种类（`== != < <= > >=`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompareOp {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

/// 按类型位宽把 f64 规整到 f32（32 位）或保留 f64（64 位）。
/// 与 l-mir 常量求值/R2 语义一致；长度表达式与 const 泛型实参共用。
pub fn float_round(v: f64, bits: u16) -> f64 {
    if bits <= 32 {
        (v as f32) as f64
    } else {
        v
    }
}

/// 浮点二元运算（`+ - * / %`），按 f32/f64 精度与运行期 `fadd/fsub/fmul/fdiv/frem` 一致。
/// IEEE 语义：除零/NaN/inf 不报错（与整数不同）；结果仍是常量。
pub fn float_binop(op: FloatOp, a: f64, b: f64, bits: u16) -> Result<f64, String> {
    let (a, b) = (float_round(a, bits), float_round(b, bits));
    if bits <= 32 {
        let (x, y) = (a as f32, b as f32);
        let r = match op {
            FloatOp::Add => x + y,
            FloatOp::Sub => x - y,
            FloatOp::Mul => x * y,
            FloatOp::Div => x / y,
            FloatOp::Rem => x % y,
        };
        Ok(r as f64)
    } else {
        let r = match op {
            FloatOp::Add => a + b,
            FloatOp::Sub => a - b,
            FloatOp::Mul => a * b,
            FloatOp::Div => a / b,
            FloatOp::Rem => a % b,
        };
        Ok(r)
    }
}

/// 浮点比较（与运行期 `fcmp` 谓词一致：`==`→oeq、`!=`→une、`<`→olt 等；NaN 语义同 IEEE）。
pub fn float_compare(op: CompareOp, a: f64, b: f64, bits: u16) -> bool {
    let (a, b) = (float_round(a, bits), float_round(b, bits));
    if bits <= 32 {
        let (x, y) = (a as f32, b as f32);
        match op {
            CompareOp::Eq => x == y,
            CompareOp::Ne => x != y,
            CompareOp::Lt => x < y,
            CompareOp::Le => x <= y,
            CompareOp::Gt => x > y,
            CompareOp::Ge => x >= y,
        }
    } else {
        match op {
            CompareOp::Eq => a == b,
            CompareOp::Ne => a != b,
            CompareOp::Lt => a < b,
            CompareOp::Le => a <= b,
            CompareOp::Gt => a > b,
            CompareOp::Ge => a >= b,
        }
    }
}

/// 浮点→整数常量转换（截断向零）。
/// NaN/无穷/越界在运行期 `fptosi/fptoui` 是 UB——**不在编译期给确定值**，直接报错（不静默错值）。
pub fn float_to_int(x: f64, bits: u16, signed: bool) -> Result<u64, String> {
    if !x.is_finite() {
        return Err("常量转换：NaN/无穷大不能转成整数".to_string());
    }
    let t = x.trunc();
    if signed {
        let (min, lim) = if bits >= 64 {
            (-9223372036854775808.0_f64, 9223372036854775808.0_f64)
        } else {
            let half = 1u64 << (bits - 1);
            (-(half as f64), half as f64)
        };
        if t < min {
            return Err("常量转换越界（浮点→有符号整数）".to_string());
        }
        if t >= lim {
            return Err("常量转换越界（浮点→有符号整数）".to_string());
        }
        Ok((t as i64 as u64) & int_mask(bits))
    } else {
        if t < 0.0 {
            return Err("常量转换越界（浮点→无符号整数为负）".to_string());
        }
        let lim = 2f64.powi(bits as i32);
        if t >= lim {
            return Err("常量转换越界（浮点→无符号整数）".to_string());
        }
        let v = t as u64;
        Ok(if bits < 64 { v & int_mask(bits) } else { v })
    }
}

/// 整数→浮点常量转换（int→f32 必须**直接**做一次舍入，不能先转 f64 再转 f32（双重舍入））。
pub fn int_to_float(raw: u64, from_bits: u16, signed: bool, to_bits: u16) -> f64 {
    let masked = raw & int_mask(from_bits);
    if to_bits <= 32 {
        if signed {
            (int_sext(masked, from_bits) as f32) as f64
        } else {
            (masked as f32) as f64
        }
    } else if signed {
        int_sext(masked, from_bits) as f64
    } else {
        masked as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks_and_sign_extension() {
        assert_eq!(int_mask(8), 0xFF);
        assert_eq!(int_mask(64), u64::MAX);
        assert_eq!(int_sext(0xFF, 8), -1);
        assert_eq!(int_sext(0x80, 8), -128);
        assert_eq!(int_sext(0x7F, 8), 127);
        assert_eq!(int_sext(0xFFFF_FFFF_FFFF_FFFF, 64), -1);
        assert_eq!(int_sext(0x8000_0000_0000_0000, 64), i64::MIN);
    }

    #[test]
    fn binop_checked_and_wrapping_semantics() {
        // 有符号加溢出
        let e = int_binop(IntOp::Add, i64::MAX as u64, 1, 64, true).unwrap_err();
        assert!(e.contains("溢出"), "{e}");
        // 无符号下溢
        let e = int_binop(IntOp::Sub, 0, 1, 64, false).unwrap_err();
        assert!(e.contains("溢出"), "{e}");
        // 除零 / MIN÷-1
        assert!(int_binop(IntOp::Div, 1, 0, 64, true)
            .unwrap_err()
            .contains("除零"));
        let min = i64::MIN as u64;
        assert!(int_binop(IntOp::Div, min, u64::MAX, 64, true)
            .unwrap_err()
            .contains("最小值"));
        // 移位
        assert!(int_binop(IntOp::Shl, 1, 64, 64, true)
            .unwrap_err()
            .contains("移位量越界"));
        assert_eq!(int_binop(IntOp::Shr, 0x80, 7, 8, false).unwrap(), 1);
        assert_eq!(int_binop(IntOp::Shr, 0xFF, 7, 8, true).unwrap(), 0xFF);
        assert_eq!(int_binop(IntOp::Shl, 0xFF, 4, 8, false).unwrap(), 0xF0);
        assert_eq!(int_binop(IntOp::BitXor, 0xF0, 0xFF, 8, false).unwrap(), 15);
        assert_eq!(int_binop(IntOp::Mul, 7, 6, 8, true).unwrap(), 42);
    }

    #[test]
    fn float_const_helpers_match_runtime_semantics() {
        // f32 规整（长度/实参共用 l-mir R2 语义）
        assert_eq!(float_round(0.1, 32), (0.1f32 as f64));
        assert_eq!(float_round(0.1, 64), 0.1);
        assert_eq!(float_binop(FloatOp::Add, 1.5, 2.5, 32).unwrap(), 4.0);
        assert_eq!(float_binop(FloatOp::Mul, 2.5, 4.0, 64).unwrap(), 10.0);
        assert_eq!(float_binop(FloatOp::Rem, 7.5, 2.0, 64).unwrap(), 1.5);
        // IEEE：除零不报错（inf/NaN 仍是常量）
        assert!(float_binop(FloatOp::Div, 1.0, 0.0, 64)
            .unwrap()
            .is_infinite());
        assert!(float_binop(FloatOp::Div, 0.0, 0.0, 64).unwrap().is_nan());
        // 比较：NaN 语义（!= true，其余 false）
        assert!(float_compare(CompareOp::Ne, f64::NAN, f64::NAN, 64));
        assert!(!float_compare(CompareOp::Eq, f64::NAN, f64::NAN, 64));
        assert!(!float_compare(CompareOp::Lt, f64::NAN, 1.0, 64));
        assert!(float_compare(CompareOp::Lt, 1.5, 2.5, 32));
        // 浮点→整数：截断向零；NaN/无穷/越界报错
        assert_eq!(float_to_int(3.9, 64, true).unwrap(), 3);
        assert_eq!(float_to_int(-1.9, 64, true).unwrap(), (-1i64) as u64);
        assert_eq!(float_to_int(255.9, 8, false).unwrap(), 255);
        assert!(float_to_int(-1.0, 64, false).is_err());
        assert!(float_to_int(f64::NAN, 64, true).is_err());
        assert!(float_to_int(f64::INFINITY, 64, true).is_err());
        assert!(float_to_int(128.0, 8, true).is_err());
        assert!(float_to_int(256.0, 8, false).is_err());
        // 整数→浮点：f32 直接一次舍入（避免双重舍入）
        assert_eq!(int_to_float(u64::MAX, 64, false, 64), u64::MAX as f64);
        assert_eq!(int_to_float(i64::MIN as u64, 64, true, 64), i64::MIN as f64);
        assert_eq!(
            int_to_float(16_777_217, 64, false, 32),
            16_777_217f32 as f64
        );
    }
}
