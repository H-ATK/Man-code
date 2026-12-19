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
}
