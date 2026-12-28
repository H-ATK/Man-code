# 18 附录：诊断码、属性、关键字、CLI 总表

> 性质：信息性实现现状（附录·单一源汇总索引；语言语义以 01–19 规范正文为准）
> 状态源：status/manifest.json + HANDOFF.md（本文校准 2026-12-22，R-01 复核）
> 本次大改：2026-12-14（对齐事实、去自评、去多真源、标 GAP）

> 本章是"单一源"的汇总索引：03 章定属性/关键字/内建名的**语义**，04/05 章定词法与文法，14 章定 CLI 细节；本章只做**全量清单 + 状态**，供实现者/评审/契约测试对表。
> 数据来源（历史：2026-12-11 第 2 轮自动抽取；2026-12-14 按源码重新核对）：`crates/l-frontend/src/diag.rs` 的 `codes` 常量与 `codes::ALL`、各 crate 的 `codes::*` 使用点、`crates/lanc/src/*` 的 CLI 字面量、各章正文。
>
> **2026-12-22 复核**：源码 `codes::ALL` = **102 条**（`E-*` 99 + `W-*` 3；新批 R7 新增 `E-UNINIT-USE`；此前新批 R4 新增 `E-MOVE-OUT-OF-REF`、`E-ASSERT-FAILED`）。§3.0 为全量清单（102 条）；§3.1–§3.8 的 **58 条旧表仅作历史详细说明**，不是当前总数；新增 39 条已由 §3.0 覆盖，逐条触发说明待补（见 §11）。

## 1. 范围与目标

- **管**：诊断码全表（源码 `codes::ALL` **102 条**）、属性索引（30 条：已登记 27 项 + 规划 `no_std` 1 项）、关键字索引（1.0=27；L9 目标 29）、内建名索引（32）、CLI 索引（15 个子命令 + 全局参数；现状见 §8）、契约测试与单一源机制、待补清单。
- **不管**：每条码的详细触发语义与示例（03/04/05/07/08/09/12 章）、CLI 参数完整释义（14 章）。

## 2. 单一源与维护规则

### 2.1 当前单一源

| 数据 | 唯一源 | 契约测试 | 状态 |
|---|---|---|---|
| 诊断码 | `crates/l-frontend/src/diag.rs` 的 `pub const *_CODE: &str` + `codes::ALL` | `crates/l-frontend/tests/contract.rs`（遍历 `codes::ALL` 校验格式/不重复/文档一致） | ✅ 主线（§3.0 由 `scripts/gen-diag-list.ps1` 生成，当前 98） |
| 诊断码（旧原型） | `crates/man-frontend/src/diag.rs` 的 `ALL` + `PLANNED` | `crates/man-frontend/tests/contract.rs` | 🟡 仅原型，不新增 |
| 关键字 | 03 章表 + `crates/l-frontend/src/token.rs` 的 `KEYWORDS`（27） | `crates/l-frontend/tests/contract.rs` 已锁 27 与顺序（生成式对照 ⬜） | 🟡 手写双源，契约已锁 |
| 属性 | 03 章表 + `crates/l-hir/src/resolve.rs` 的 `KNOWN_ATTRS`/`UNSUPPORTED_ATTRS` | 属性名对照（🟡 部分） | 🟡 手写双源，待生成 |
| 语法 | 05 章 EBNF + `crates/l-frontend/src/parser.rs` | 每产生式正/负例（🟡 部分） | 🟡 |
| CLI | 14 章表 + `crates/lanc/src/main.rs` 分支 | 目标：`--help` 生成 + 对照（⬜） | 🟡 |

**规则（INV-10 / C-KW-05）**：
1. 新增/修改诊断码：**先**改 `diag.rs`（常量 + `codes::ALL`），**再**写发射点与测试，**最后**改 18 章与相关章。
2. 新增属性/关键字：先 03 章编号（AT-/KP-），再 token/parser/resolve 实现，再 18 章索引。
3. 本章禁止自创与 `codes::ALL` 不一致的码；工具级码（`E-PKG-*`/`E-UNSAFE-REASON`）单列 §4。
4. 任何"文档有、代码没有"或"代码有、文档没有"，必须在 §4/§11 登记，不许静默。

### 2.2 `codes::ALL` 结构（契约测试口径）

- `codes::ALL`：编译器诊断码总表（**100** 条：`E-*` 97 + `W-*` 3；旧表 58 条仅为历史详细说明，不再代表当前总数；2026-12-19 主线 R7 新增 `E-ASSERT-FAILED`）。
- 契约测试至少校验：格式（`E-<域>-<细节>`）、无重复、与文档清单一致、每个码至少 1 个正例/负例（🟡 当前未逐码强制）。
- **诊断级别**：`E-*` = 错误（影响退出码）；`W-*` = 警告（单独通道，不影响退出码，见 08 章 `W-UNUSED-VARIABLE`）。

## 3. 诊断码全表（源码 102 条；§3.0 全量清单；§3.1–§3.8 旧表 58 条仅作历史）

> 列说明：**码**；**常量**（`codes::` 后的名字）；**发出文件数**（除 `diag.rs` 外使用 `codes::CONST` 或字符串字面量的文件数；0 = 已注册但从未发出，见 §4）；**触发**（一句话；以各章详细规则为准）；**主责章**。

### 3.0 全量生成清单（102，源码 `codes::ALL`）

> 由 `scripts/gen-diag-list.ps1` 从 `crates/l-frontend/src/diag.rs` 生成；不要手改本表。
> 旧表 58 条保留详细触发说明；本表只保证 **码/常量/数量** 与源码一致，新增 39 条（E-*，相对 58 条旧表）+ 3 个 `W-*` 的消息/触发待补。

| # | 码 | 常量 |
|---:|---|---|
| 1 | `E-ASM-OPTION` | `ASM_OPTION` |
| 2 | `E-ASSERT-FAILED` | `ASSERT_FAILED` |
| 3 | `E-ASSIGN-IMMUTABLE` | `ASSIGN_IMMUTABLE` |
| 4 | `E-ATTR-UNKNOWN` | `ATTR_UNKNOWN` |
| 5 | `E-ATTR-UNSUPPORTED` | `ATTR_UNSUPPORTED` |
| 6 | `E-ATTR-VALUE` | `ATTR_VALUE` |
| 7 | `E-BORROW-CONFLICT` | `BORROW_CONFLICT` |
| 8 | `E-BORROW-ESCAPE` | `BORROW_ESCAPE` |
| 9 | `E-CALL-ARITY` | `WRONG_ARITY` |
| 10 | `E-CAP-COPY` | `CAP_COPY` |
| 11 | `E-CAP-FORGE` | `CAP_FORGE` |
| 12 | `E-CAST-INVALID` | `CAST_INVALID` |
| 13 | `E-CS-EFFECT` | `CS_EFFECT` |
| 14 | `E-DOCTOR-CACHE` | `DOCTOR_CACHE` |
| 15 | `E-DOCTOR-CLANG` | `DOCTOR_CLANG` |
| 16 | `E-DOCTOR-HOME` | `DOCTOR_HOME` |
| 17 | `E-DOCTOR-LLD` | `DOCTOR_LLD` |
| 18 | `E-DOCTOR-LLVM` | `DOCTOR_LLVM` |
| 19 | `E-DOCTOR-LSP` | `DOCTOR_LSP` |
| 20 | `E-DOCTOR-MANIFEST` | `DOCTOR_MANIFEST` |
| 21 | `E-DOCTOR-PKG` | `DOCTOR_PKG` |
| 22 | `E-DOCTOR-SELF` | `DOCTOR_SELF` |
| 23 | `E-DOCTOR-SMOKE` | `DOCTOR_SMOKE` |
| 24 | `E-DOCTOR-TARGET` | `DOCTOR_TARGET` |
| 25 | `E-DOMAIN-VIOLATION` | `DOMAIN_VIOLATION` |
| 26 | `E-DOUBLE-DROP` | `DOUBLE_DROP` |
| 27 | `E-DROP-CAP` | `DROP_CAP` |
| 28 | `E-DROP-COPY` | `DROP_COPY` |
| 29 | `E-DROP-REF` | `DROP_REF` |
| 30 | `E-DYN-NOT-OBJECT-SAFE` | `DYN_NOT_OBJECT_SAFE` |
| 31 | `E-FIELD-UNKNOWN` | `FIELD_UNKNOWN` |
| 32 | `E-FORMAT-MISUSE` | `FORMAT_MISUSE` |
| 33 | `E-FORMAT-NEEDS-FORMAT` | `FORMAT_NEEDS_FORMAT` |
| 34 | `E-FORMAT-TYPE` | `FORMAT_TYPE` |
| 35 | `E-INDEX-OOB` | `INDEX_OUT_OF_BOUNDS` |
| 36 | `E-INFER-AMBIGUOUS` | `INFER_AMBIGUOUS` |
| 37 | `E-ISR-ALLOC` | `ISR_ALLOC` |
| 38 | `E-ISR-BLOCKING` | `ISR_BLOCKING` |
| 39 | `E-ISR-CS` | `ISR_CS` |
| 40 | `E-ISR-EXTERN` | `ISR_EXTERN` |
| 41 | `E-ISR-INDIRECT` | `ISR_INDIRECT` |
| 42 | `E-ISR-REASON` | `ISR_REASON` |
| 43 | `E-ISR-REF-SIGNATURE` | `ISR_REF_SIGNATURE` |
| 44 | `E-ISR-RET` | `ISR_RET` |
| 45 | `E-ISR-STATIC-MUT` | `ISR_STATIC_MUT` |
| 46 | `E-ISR-TARGET` | `ISR_TARGET` |
| 47 | `E-ITEM-INTERNAL` | `ITEM_INTERNAL` |
| 48 | `E-LEX-CHAR` | `UNEXPECTED_CHAR` |
| 49 | `E-LEX-CHAR-EMPTY` | `EMPTY_CHAR` |
| 50 | `E-LEX-CHAR-LIT` | `UNTERMINATED_CHAR` |
| 51 | `E-LEX-COMMENT` | `UNTERMINATED_COMMENT` |
| 52 | `E-LEX-ESCAPE` | `BAD_ESCAPE` |
| 53 | `E-LEX-NUMBER` | `BAD_NUMBER` |
| 54 | `E-LEX-STR` | `UNTERMINATED_STR` |
| 55 | `E-LIB-NOT-FOUND` | `LIB_NOT_FOUND` |
| 56 | `E-LIT-RANGE` | `LITERAL_RANGE` |
| 57 | `E-MATCH-NON-EXHAUSTIVE` | `MATCH_NON_EXHAUSTIVE` |
| 58 | `E-METHOD-NOT-FOUND` | `METHOD_NOT_FOUND` |
| 59 | `E-MIR-BLOCK` | `MIR_BAD_BLOCK` |
| 60 | `E-MIR-DEAD-NOT-LIVE` | `MIR_DEAD_NOT_LIVE` |
| 61 | `E-MIR-DOUBLE-LIVE` | `MIR_DOUBLE_LIVE` |
| 62 | `E-MIR-DROP` | `MIR_BAD_DROP` |
| 63 | `E-MIR-DUP-TARGET` | `MIR_DUP_TARGET` |
| 64 | `E-MIR-LOCAL` | `MIR_BAD_LOCAL` |
| 65 | `E-MIR-MISMATCH` | `MIR_TYPE_MISMATCH` |
| 66 | `E-MIR-NOT-LIVE` | `MIR_NOT_LIVE` |
| 67 | `E-MIR-SWITCH-NOT-INT` | `MIR_SWITCH_NOT_INT` |
| 68 | `E-MIR-TYPE` | `MIR_BAD_TYPE` |
| 69 | `E-MISSING-RETURN` | `MISSING_RETURN` |
| 70 | `E-MISSING-TYPE` | `MISSING_TYPE` |
| 71 | `E-MOVE-OUT-OF-REF` | `MOVE_OUT_OF_REF` |
| 72 | `E-NEST-DEPTH` | `NEST_DEPTH` |
| 73 | `E-NO-PANIC-HANDLER` | `NO_PANIC_HANDLER` |
| 74 | `E-NOT-A-PLACE` | `NOT_A_PLACE` |
| 75 | `E-OVERRIDE-NO-BASE` | `OVERRIDE_WITHOUT_BASE` |
| 76 | `E-PANIC-HANDLER-RET` | `PANIC_HANDLER_RET` |
| 77 | `E-PARSE-ASM-CONSTRAINT` | `ASM_CONSTRAINT` |
| 78 | `E-PARSE-ASM-PLACEHOLDER` | `ASM_PLACEHOLDER` |
| 79 | `E-PARSE-EXPR` | `EXPECTED_EXPR` |
| 80 | `E-PARSE-ITEM` | `EXPECTED_ITEM` |
| 81 | `E-PARSE-SEMI` | `PARSE_SEMI` |
| 82 | `E-PARSE-TOKEN` | `EXPECTED_TOKEN` |
| 83 | `E-PARSE-TYPE` | `EXPECTED_TYPE` |
| 84 | `E-REF-ARITH` | `REF_ARITH` |
| 85 | `E-RESOLVE-DUPLICATE` | `DUPLICATE_ITEM` |
| 86 | `E-RESOLVE-NOT-CALLABLE` | `NOT_CALLABLE` |
| 87 | `E-RESOLVE-UNDEFINED` | `UNDEFINED_NAME` |
| 88 | `E-RESOLVE-USE` | `BAD_USE_PATH` |
| 89 | `E-SHADOW-WITHOUT-OVERRIDE` | `SHADOW_WITHOUT_OVERRIDE` |
| 90 | `E-STATIC-NOT-SYNC` | `STATIC_NOT_SYNC` |
| 91 | `E-TRAIT-METHOD-MISSING` | `TRAIT_METHOD_MISSING` |
| 92 | `E-TYPE-MISMATCH` | `TYPE_MISMATCH` |
| 93 | `E-TYPE-UNKNOWN` | `UNKNOWN_TYPE` |
| 94 | `E-UNINIT-USE` | `UNINIT_USE` |
| 95 | `E-UNSAFE-REQUIRED` | `UNSAFE_REQUIRED` |
| 96 | `E-UNSUPPORTED` | `UNSUPPORTED` |
| 97 | `E-UNUSED-RESULT` | `UNUSED_RESULT` |
| 98 | `E-USE-AFTER-MOVE` | `USE_AFTER_MOVE` |
| 99 | `E-VARIANT-UNKNOWN` | `VARIANT_UNKNOWN` |
| 100 | `W-DEPRECATED` | `DEPRECATED` |
| 101 | `W-MUST-USE` | `MUST_USE` |
| 102 | `W-UNUSED-VARIABLE` | `UNUSED_VARIABLE` |

### 3.1 词法（7）

| 码 | 常量 | 发出 | 触发 | 章 |
|---|---|---:|---|---|
| `E-LEX-CHAR` | `UNEXPECTED_CHAR` | 1 | 非法字符/无法归类的字符 | 04 |
| `E-LEX-CHAR-EMPTY` | `EMPTY_CHAR` | 1 | `''` 空字符字面量 | 04 |
| `E-LEX-CHAR-LIT` | `UNTERMINATED_CHAR` | 1 | 字符字面量未闭合 | 04 |
| `E-LEX-COMMENT` | `UNTERMINATED_COMMENT` | 1 | 块注释未闭合（块注释可嵌套） | 04 |
| `E-LEX-ESCAPE` | `BAD_ESCAPE` | 1 | 非法转义序列 | 04 |
| `E-LEX-NUMBER` | `BAD_NUMBER` | 1 | 非法数字字面量（含 `0b12` 类；当前可能静默切 token，见 P1） | 04 |
| `E-LEX-STR` | `UNTERMINATED_STR` | 1 | 字符串字面量未闭合 | 04 |

### 3.2 语法（9：旧表 6 + 新增 3；新增行"发出"未统计）

| 码 | 常量 | 发出 | 触发 | 章 |
|---|---|---:|---|---|
| `E-PARSE-ASM-CONSTRAINT` | `ASM_CONSTRAINT` | 1 | asm 操作数约束非法/未实现 | 05/12 |
| `E-PARSE-ASM-PLACEHOLDER` | `ASM_PLACEHOLDER` | 1 | asm 模板占位符非法/越界 | 05/12 |
| `E-PARSE-EXPR` | `EXPECTED_EXPR` | 1 | 期望表达式 | 05 |
| `E-PARSE-ITEM` | `EXPECTED_ITEM` | 1 | 期望顶层项 | 05 |
| `E-PARSE-TOKEN` | `EXPECTED_TOKEN` | 1 | 期望某 token（含属性参数形式错误；字符串参数已支持） | 05 |
| `E-PARSE-TYPE` | `EXPECTED_TYPE` | 2 | 期望类型 | 05 |
| `E-PARSE-SEMI` | `PARSE_SEMI` | — | 出现 `;`（Man 不用分号）；报错后继续恢复解析（D38 已实现） | 05 |
| `E-NEST-DEPTH` | `NEST_DEPTH` | — | 嵌套深度超限（128 层） | 05 |
| `E-INDEX-OOB` | `INDEX_OUT_OF_BOUNDS` | — | 常量下标越界（编译期报错）；非恒定下标运行期 trap | 09 |

### 3.3 名字/属性/库/覆写（12）

| 码 | 常量 | 发出 | 触发 | 章 |
|---|---|---:|---|---|
| `E-ATTR-UNKNOWN` | `ATTR_UNKNOWN` | 2 | 未知属性名（拼错必须报） | 03/08 |
| `E-ATTR-UNSUPPORTED` | `ATTR_UNSUPPORTED` | 3 | 认得出但未实现（`UNSUPPORTED_ATTRS` 字面量 11 项、有效 8 项）；位置不支持 | 03/08 |
| `E-ATTR-VALUE` | `ATTR_VALUE` | 2 | 属性参数值非法（如 `align(3)`） | 03/08 |
| `E-LIB-NOT-FOUND` | `LIB_NOT_FOUND` | 1 | 未知根目录 `.mans` 库 | 07 |
| `E-RESOLVE-DUPLICATE` | `DUPLICATE_ITEM` | 3 | 同名重复定义 | 07/08 |
| `E-RESOLVE-NOT-CALLABLE` | `NOT_CALLABLE` | 1 | 把非函数当函数调用（含 `lib.func()` 现状） | 07/08 |
| `E-RESOLVE-UNDEFINED` | `UNDEFINED_NAME` | 3 | 未定义名字 | 07/08 |
| `E-RESOLVE-USE` | `BAD_USE_PATH` | 1 | `use` 路径非法 | 07 |
| `E-ITEM-INTERNAL` | `ITEM_INTERNAL` | **0** | 跨包访问 `#[internal]`（设计有、**未发射**，见 §4） | 07 |
| `E-OVERRIDE-NO-BASE` | `OVERRIDE_WITHOUT_BASE` | 2 | `#[override]` 但找不到同名同签名库函数 | 07 |
| `E-SHADOW-WITHOUT-OVERRIDE` | `SHADOW_WITHOUT_OVERRIDE` | 2 | 同名遮蔽库函数但缺 `#[override]` | 07 |
| `E-TYPE-UNKNOWN` | `UNKNOWN_TYPE` | 5 | 未知类型名 | 06/08 |

### 3.4 类型/常量/推断/格式/数组/匹配（12）

| 码 | 常量 | 发出 | 触发 | 章 |
|---|---|---:|---|---|
| `E-TYPE-MISMATCH` | `TYPE_MISMATCH` | 7 | 类型不匹配（最高频码） | 08 |
| `E-ASSIGN-IMMUTABLE` | `ASSIGN_IMMUTABLE` | 2 | 给不可变绑定/地点赋值 | 08 |
| `E-CALL-ARITY` | `WRONG_ARITY` | 4 | 调用参数个数不符 | 08 |
| `E-FIELD-UNKNOWN` | `FIELD_UNKNOWN` | 2 | 结构体字段不存在 | 08 |
| `E-LIT-RANGE` | `LITERAL_RANGE` | 3 | 字面量超出目标类型范围（禁止静默截断） | 06/08 |
| `E-INFER-AMBIGUOUS` | `INFER_AMBIGUOUS` | 2 | 推断歧义（`E-INFER-AMBIGUOUS`） | 06/08 |
| `E-MISSING-TYPE` | `MISSING_TYPE` | 2 | 缺类型注解（参数/返回/字段/const/static） | 06/08 |
| `E-MISSING-RETURN` | `MISSING_RETURN` | 3 | 非 `!` 返回类型但缺少返回路径 | 08 |
| `E-MATCH-NON-EXHAUSTIVE` | `MATCH_NON_EXHAUSTIVE` | 2 | `match` 不穷尽 | 08 |
| `E-VARIANT-UNKNOWN` | `VARIANT_UNKNOWN` | 2 | 枚举变体不存在 | 08 |
| `E-UNUSED-RESULT` | `UNUSED_RESULT` | 2 | 必须使用的返回值被丢弃 | 08 |
| `E-FORMAT-NEEDS-FORMAT` | `FORMAT_NEEDS_FORMAT` | 2 | 含 `@` 的 `Format` 被当 `str` 用（应 `format(...)`） | 13 |
| `E-FORMAT-TYPE` | `FORMAT_TYPE` | 2 | `@` 插值类型不支持 | 13 |
| `E-FORMAT-MISUSE` | `FORMAT_MISUSE` | 1 | `Format` 用在非 print/log/format 位置（lower） | 13 |

### 3.5 安全/域/能力/unsafe（5）

| 码 | 常量 | 发出 | 触发 | 章 |
|---|---|---:|---|---|
| `E-BORROW-CONFLICT` | `BORROW_CONFLICT` | 4 | 借用冲突（含 `&mut` 唯一性/字段拆分失败） | 10 |
| `E-DOMAIN-VIOLATION` | `DOMAIN_VIOLATION` | 3 | 域违规（user 域裸指针解引用/asm 等） | 10 |
| `E-CAP-FORGE` | `CAP_FORGE` | 2 | 能力伪造/非法构造 | 10 |
| `E-CAP-COPY` | `CAP_COPY` | **1+** | `Cap<T>` 被复制（**P0-21 已修**，`forbid_cap_copy` 发射） | 10 |
| `E-NOT-A-PLACE` | `NOT_A_PLACE` | 3 | 赋值目标不是 Place（含 `*(p+n)=v` 回归） | 09 |
| `E-UNSAFE-REQUIRED` | `UNSAFE_REQUIRED` | 2 | `static mut` 等需要 `unsafe` 的访问在 unsafe 外 | 10 |

> 注：上表实际 6 行（安全类）；`E-UNSAFE-REASON` 未注册，见 §4。

### 3.6 asm/属性值/通用（4）

| 码 | 常量 | 发出 | 触发 | 章 |
|---|---|---:|---|---|
| `E-ASM-OPTION` | `ASM_OPTION` | 2 | asm `options(...)` 非法/未知 | 12 |
| `E-UNSUPPORTED` | `UNSUPPORTED` | 2 | 通用"不支持"（部分路径的兜底，需逐条收敛） | 09/12 |
| `E-ATTR-*` | （见 §3.3） | — | — | — |
| `E-NO-PANIC-HANDLER` | `NO_PANIC_HANDLER` | 2 | 存在可达 panic 路径但无 `#[panic_handler]` | 12 |

### 3.7 MIR 验证器（9）

| 码 | 常量 | 发出 | 触发 | 章 |
|---|---|---:|---|---|
| `E-MIR-BLOCK` | `MIR_BAD_BLOCK` | 1 | 基本块/目标块非法 | 09 |
| `E-MIR-LOCAL` | `MIR_BAD_LOCAL` | 1 | 局部变量下标非法 | 09 |
| `E-MIR-TYPE` | `MIR_BAD_TYPE` | 1 | 类型 id 不在类型表 | 09 |
| `E-MIR-MISMATCH` | `MIR_TYPE_MISMATCH` | 1 | 指令操作数类型与 place 类型不符 | 09 |
| `E-MIR-NOT-LIVE` | `MIR_NOT_LIVE` | 1 | 使用未 StorageLive 的局部 | 09 |
| `E-MIR-DEAD-NOT-LIVE` | `MIR_DEAD_NOT_LIVE` | 1 | 对未存活局部 StorageDead | 09 |
| `E-MIR-DOUBLE-LIVE` | `MIR_DOUBLE_LIVE` | 1 | 同一局部 StorageLive 两次 | 09 |
| `E-MIR-DUP-TARGET` | `MIR_DUP_TARGET` | 1 | switch/分支目标重复/非法 | 09 |
| `E-MIR-SWITCH-NOT-INT` | `MIR_SWITCH_NOT_INT` | 1 | switch 判别式非整数 | 09 |

### 3.8 警告（1）

| 码 | 常量 | 发出 | 触发 | 章 |
|---|---|---:|---|---|
| `W-UNUSED-VARIABLE` | `UNUSED_VARIABLE` | 2 | 未读（含只写不读）的 `let` 绑定/参数；`_`/`_x` 豁免；不影响退出码 | 08 |

## 4. 未注册 / 未发出的码（缺口登记）

### 4.1 已注册但从未发出（更新后 1 项：`E-ITEM-INTERNAL`）

| 码 | 设计用途 | 现状 | 处理 |
|---|---|---|---|
| ~~`E-CAP-COPY`~~ | `Cap<T>` 不可 Copy，复制即错 | **P0-21 已修**：`forbid_cap_copy` 发射 + 负例 | ✅ 已完成 |
| `E-ITEM-INTERNAL` | 跨包访问 `#[internal]` | 全仓 0 发射点；`#[internal]` 语义未跨包执行 | P1：包/可见性实现时补发射 + 负例；在此之前文档标 🟡 |

### 4.2 已使用但未在 `codes::ALL` 注册（工具级/审计级，6+）

| 码 | 使用位置 | 说明 | 处理 |
|---|---|---|---|
| `E-UNSAFE-REASON` | `crates/lanc/src/main.rs:440`（audit 输出）、`lanc/tests/checks.rs:711` | unsafe 理由审计失败（工具级） | 建议进 `codes::ALL` 或建工具级码表（D37 待评审） |
| `E-PKG-TOML` | `crates/lanc/src/pkg.rs:78,87,99,106,113,120,133,144,148,155,163,174,175` | `mans.toml` 格式错误 | 同上 |
| `E-PKG-MANIFEST` | `pkg.rs:194` | manifest 读不到 | 同上 |
| `E-PKG-CYCLE` | `pkg.rs:229` | 依赖成环 | 同上 |
| `E-PKG-NAME` | `pkg.rs:240` | 包名非法/重复 | 同上 |
| `E-PKG-LOCK` | `main.rs:150` | lock 与依赖树不一致 | 同上 |
| `E-FORMAT`（测试串） | `checks.rs:1086` 的 `!stderr.contains("E-FORMAT")` | 仅测试断言里的前缀，不构成码 | 不改 |
| `E-DOCTOR-STD` | 14 章 D3（目标形态） | host std 缺失；D3 当前缺依赖如实 skip | 工具级计划码，未进 `codes::ALL`；工具码表单独维护 |
| `E-DOCTOR-TARGET-PKG` | 14 章 D13（目标形态） | 交叉 target 包未交付；D13 当前 skip | 同上 |
| `E-DOCTOR-DISK` | 14 章 D14（目标形态） | 磁盘空间检查；D14 当前 skip | 同上 |
| `E-DOCTOR-NET` | 14 章 D15（目标形态） | 网络检查（仅 component install 前）；D15 默认 skip | 同上 |

> **口径**：`codes::ALL` 的 102 条是**编译器诊断码**（`E-*` 99 + `W-*` 3）；工具级码（`E-PKG-*`/`E-UNSAFE-REASON`/上述 `E-DOCTOR-*`）不在 102 内，单独登记于本节。不要用 98/100 等旧值；当前以 `codes::ALL` 与 `status/manifest.json` 为准。

### 4.3 建议/规划码（历史：第 2 轮清单；状态按 2026-12-14 核对）

| 建议码 | 需求来源 | 用途 | 状态 |
|---|---|---|---|
| `E-CAST-INVALID` | 06/08（P0-20） | `as` 白名单外转换 | ✅ 已进 `codes::ALL`（§3.0 #10）；P0-20 已实现 |
| `E-MIR-PATH-SENSITIVE` 类（或复用 E-MIR-NOT-LIVE） | 09/17.10 | 路径敏感验证的失败码（分支/循环/join 负例） | 未加专用码；复用 `E-MIR-NOT-LIVE`（待定） |
| `E-ASM-OPERAND-UNSUPPORTED` | 12（P0-12） | `inout/lateout/clobber` 未实现必须报错，不许静默 | 已由 `E-UNSUPPORTED` 覆盖（P0-12 已实现）；专用码未加 |
| `E-ABI-*` / `E-TARGET-*` / `E-LINK-*` | 12/13（一个都不存在） | ABI/目标/链接契约失败 | 目标形态；当前链接受限于 `E-UNSUPPORTED`（见 22 章 GAP-16） |
| `E-BORROW-ESCAPE` | 10/11（P1-03） | 返回引用（v1 保守拒绝） | ✅ 已发射（第 133 轮，22 章 GAP-01 关闭） |
| `E-MOD-*` / `E-CFG-*` | 03/05/07 | 模块/条件编译专码（当前并入通用码） | 待评审 |

### 4.4 文档提到但代码不存在的诊断（需加码或改文档）

| 文档说法 | 实际 | 处理 |
|---|---|---|
| `#[repr(Rust)]` → `E-REPR-UNKNOWN`（D17） | 无此码；`repr` 走 `E-ATTR-UNSUPPORTED` | 实现 repr 时加码或改文档 |
| `E-CAP-REVOKED`（D15，syscall 返回） | **R34（OQ-U-10）登记为运行期错误码**：Cap 撤销后/旧世代/越权/越界/槽耗尽 → `@__man_cap_panic` → `call void @l.panic()`（有定义失败；`cap_valid` 可先查询）；**不加入 `codes::ALL`（编译诊断码仍 102）**；系统 syscall 返回码仍属系统侧 ABI（未实现） | 运行期 `E-CAP-REVOKED` 已登记；见 `docs/l9.5/gap-07-cap-lifecycle-2026-12-19.md`、10 §3.6.4 |
| `E-UNSAFE-REASON` | 未注册（见 §4.2） | 进码表或明确工具级 |
| `E-ITEM-INTERNAL` | 已注册未发射（见 §4.1） | 补发射 |
| `E-BORROW-ESCAPE`（10/11 章） | ✅ 已定义并发射（第 133 轮） | — |
| `E-MOVE-*` 家族（09 章/AGENTS 计划） | **只存在 `E-MOVE-OUT-OF-REF`**（新批 R4，2026-12-20；从引用/解引用后移出 owned = E0507）；其余计划 `E-MOVE-*` 不存在；move 违规用 `E-USE-AFTER-MOVE`/`E-DOUBLE-DROP`/`E-MOVE-OUT-OF-REF` | 文档按实际改写，不臆造 |
| `E-NO-ALLOC`（D68/09 §5.4） | **不存在**：`#[no_alloc]` 违规走 `E-UNSUPPORTED` | 文档按实际改写，不臆造 |

### 4.5 自动对照 extras 分诊（2026-12-22）

`scripts/gen-diag-list.ps1 -CheckOnly` 报告 18 正文出现、但 `codes::ALL` 没有的 28 个 token；**不是缺码**（102/102 全覆盖），是正文里的前缀/工具级/运行期/占位写法。分诊如下（脚本按 `(E|W)-[A-Z0-9-]+` 提取，故会把家族前缀与占位符也算进来）：

| 类别 | 数量 | 项 | 处理 |
|---|---:|---|---|
| 家族/正则前缀（非独立码） | 10 | `E-ABI-`、`E-ATTR-`、`E-CFG-`、`E-DOCTOR-`、`E-FORMAT`、`E-LINK-`、`E-MOD-`、`E-MOVE-`、`E-PKG-`、`E-TARGET-` | 文档写法/测试断言前缀；不是独立诊断码（§4.2/§4.3 已说明） |
| 工具级/审计级/包管理（不在 `codes::ALL`） | 11 | `E-ASM-OPERAND-UNSUPPORTED`、`E-DOCTOR-DISK`、`E-DOCTOR-NET`、`E-DOCTOR-STD`、`E-DOCTOR-TARGET-PKG`、`E-PKG-CYCLE`、`E-PKG-LOCK`、`E-PKG-MANIFEST`、`E-PKG-NAME`、`E-PKG-TOML`、`E-UNSAFE-REASON` | §4.2/§4.3 登记；工具码表（D37）待评审；不进 `codes::ALL` |
| 运行期码（不入 `codes::ALL`） | 1 | `E-CAP-REVOKED` | R34 登记（§4.4 / 10 §3.6.4） |
| 规划/历史/占位 | 6 | `E-MIR-PATH-SENSITIVE`（未加专用码，§4.3）、`E-NO-ALLOC`（不存在）、`E-REPR-UNKNOWN`（不存在）、`E-XXX`、`W-05`、`W-XXX`（示例占位） | 仅文档；不加入 `codes::ALL`；旧占位符后续可清理 |

> 结论：当前“18 有而 `codes::ALL` 无”的 28 项**均为已说明/非独立码**，不需要为消 extras 改 `codes::ALL`；`gen-diag-list.ps1 -CheckOnly` 只对“缺”失败（102/102 通过），extras 由本表 + `scripts/contract-all.ps1`（info）记录。

## 5. 属性总表索引（30 条：AT-01..AT-27 + AT-30..AT-32；已登记 27 项 = `KNOWN_ATTRS`，另有规划 `no_std` 1 项；语义见 03 章 §4）

| 编号 | 属性 | 状态 |
|---|---|---|
| AT-01 | `#[repr(C)]` | ✅ struct/enum 允许（P0-16）；fn/static 报 `E-ATTR-UNSUPPORTED` |
| AT-02 | `#[repr(packed)]` | ✅ 仅 struct；enum 拒绝 |
| AT-03 | `#[repr(align(N))]`（static/struct/enum） | ✅；多参数 `#[repr(C, align(16))]` 不支持 |
| AT-04 | `#[entry]` | ✅ |
| AT-05 | `#[interrupt(N)]` | ✅ |
| AT-06 | `#[naked]` | ✅ |
| AT-07 | `#[domain(kernel/user)]` | ✅（函数级；无链接/页表隔离，22 章 GAP-07） |
| AT-08 | `#[link_section("...")]` | ✅（static + 函数） |
| AT-09 | `#[no_mangle]` | ✅（`extern "C"` 定义/声明/块均已支持） |
| AT-10 | `#[no_alloc]` | ✅（MIR 调用图检查；2026-12-12） |
| AT-11 | `#[alloc]` | ⬜（`UNSUPPORTED_ATTRS` 有效未实现 8 项之一） |
| AT-12 | `#[opaque]` | ⬜（有效未实现 8 项） |
| AT-13 | `#[internal]` | 🟡 语义有；跨包 `E-ITEM-INTERNAL` 无发射点 |
| AT-14 | `#[override]` | ✅ |
| AT-15 | `#[unsafe(reason=...)]` | ✅（字符串参数已支持） |
| AT-16 | `#[panic_handler]` | ✅ 存在且必须发散（返回型 → `E-PANIC-HANDLER-RET`；第 133 轮 GAP-01 关闭） |
| AT-17 | `#[global_allocator]` | ⬜（有效未实现 8 项） |
| AT-18 | `#[used]` | ✅ |
| AT-19 | `#[inline]` | ✅（`inlinehint`） |
| AT-20 | `#[cold]` | ✅（`cold`） |
| AT-21 | `#[must_use]` | 🟡 函数已支持（`W-MUST-USE`）；类型未做 |
| AT-22 | `#[deprecated]` | 🟡 函数已支持（`W-DEPRECATED`）；类型/static 未做 |
| AT-23 | `#[cfg(...)]` | ⬜（有效未实现 8 项） |
| AT-24 | `#[derive(...)]` | ⬜（有效未实现 8 项） |
| AT-25 | `#[driver]`（SDK） | ⬜（有效未实现 8 项） |
| AT-26 | `#[task]`（SDK） | ⬜（有效未实现 8 项） |
| AT-27 | `#[fault_handler]`（SDK） | ⬜（有效未实现 8 项） |
| AT-30 | `#[test]` | ✅ 函数级：`lanc test` 收集并运行（`crates/lanc/src/test_runner.rs:86`；示例 `docs/manual/examples/16-tests.man` 实测 2 passed）；普通编译/`--run` 不执行测试入口 |
| AT-31 | `#![no_std]`（规划） | ⬜/⚠️ |
| AT-32 | `#[blocking]`（第 151 轮） | ✅ 函数级；ISR 调用图不得调到（`E-ISR-BLOCKING`，23 章 ISR-4）；只影响静态检查、不改代码生成 |

**属性契约（硬规则）**：`KNOWN_ATTRS` **27** 项 + `UNSUPPORTED_ATTRS` **字面量 11 项（有效未实现 8 项）**；未知 → `E-ATTR-UNKNOWN`；认得出未实现 → `E-ATTR-UNSUPPORTED`。任何“接受但无效果”都是 P0。
**计数口径**：AT-01..AT-27 + AT-30..AT-32 共 **30 行**，覆盖 `KNOWN_ATTRS` 27 个名字（`repr` 占 3 行：AT-01/02/03）；AT-30 `#[test]` 已实现（函数级；`lanc test` 收集），AT-31 `#![no_std]` 为规划/未实现（不在 `KNOWN_ATTRS`、不计入 27），AT-32 `#[blocking]` 已登记；AT-29 已删除（与 AT-18 `#[used]` 重复）。
**`UNSUPPORTED_ATTRS` 字面量 11 的构成**：`repr`（特殊处理：`repr(C)`/`repr(packed)`/`repr(align(N))` 允许，不落到 `E-ATTR-UNSUPPORTED`）+ `packed`/`align`（`repr(...)` 的参数名，不是顶层属性；顶层写会先报 `E-ATTR-UNKNOWN`）+ 8 个有效未实现（AT-11/12/17/23/24/25/26/27，均标 ⬜）。
**自动对照**：`scripts/contract-attrs.ps1`（只读）从 `crates/l-hir/src/resolve.rs` 解析 `KNOWN_ATTRS`/`UNSUPPORTED_ATTRS` 对照本节；2026-12-22 对齐后 0 fail（证据 `docs/l9.5/gl-07-contract-diff-2026-12-22.md`）。

## 6. 关键字总表索引（1.0 = 27；L9 目标 29，语义见 03 章）

| 类别 | 关键字（编号） |
|---|---|
| 声明 | `let`(KP-01) `mut`(KP-02) `fn`(KP-03) `struct`(KP-13) `enum`(KP-14) `const`(KP-20) `static`(KP-21) |
| 控制流 | `return`(04) `if`(05) `else`(06) `while`(07) `for`(08) `in`(09) `loop`(10) `break`(11) `continue`(12) `match`(15) |
| 模块/声明 | `impl`(16) `trait`(17) `use`(18) `mod`(19) |
| 安全/ABI | `unsafe`(22) `extern`(23) `asm`(24) |
| 运算/字面量 | `as`(25) `true`(26) `false`(27) |
| 上下文识别（**不在** `KEYWORDS`） | `dyn`（parser 上下文识别）、`unchecked`（`unchecked {}` 上下文关键字） |
| L9 目标（D46：1.0 非关键字） | `self`(KP-28) `Self`(KP-29) —— 当前是普通标识符（可作变量名/字段名） |

**计数**：1.0 = **27**（上表前五行：7+10+4+3+3）；L9 目标 = 29（+`self`/`Self`，D46 已裁决推迟）；≤40 预算。以源码 `KEYWORDS`（`token.rs:245-274`）为唯一源，契约测试 `contract.rs:85-115` 锁 27 与顺序。历史：旧文档在 26/27/29 间不一致，已按源码统一。未来词 `async/await/move/where` **v1 不占**（N9）；`dyn` 不在 `KEYWORDS`。

## 7. 内建名索引（32 条：BI-01..BI-32，语义见 03 章 §5）

> 计数：**32** 条（BI-01..BI-32；**新批 R10（2026-12-20）新增 BI-31 `mem_replace`、BI-32 `mem_swap`**；第 282 轮新增 BI-30 `HashMap`（**B2-R2（2026-12-20）行内 +3 函数名：`hashmap_get_or_insert`/`hashmap_shrink_to_fit`/`hashmap_try_reserve`；行数仍 32**）；第 150 轮新增 BI-22 `critical_section_enter`，第 152 轮新增 BI-23 `shared_new`/`shared_read`/`shared_write`，第 153 轮新增 BI-24 `CriticalSection` 类型名，第 157 轮新增 BI-25 `hashmap_new/insert/get/contains/remove/len/clear/with_capacity/capacity/reserve/keys/values`(30) `cap_from_mmio`/`cap_mmio_read`/`cap_mmio_write`，第 193 轮新增 BI-26 `assert`，第 203 轮新增 BI-27 `assert_eq`，第 233 轮新增 BI-28 `assert_ne`；**2026-12-22 docs-delivery 补 BI-09 的 6 个 `user_*` 函数名索引（与 03 §5 BI-09 一致；行数仍 32）**；**R-11（2026-12-27；docs-delivery；Lead 批准）补 BI-30 `hashmap_entries` 到 §7 索引（03/源码已实现；GL-11c B5-R15；§7 名称 84→85；仅最小索引补全，不改语义/其他）**）。

> **2026-12-27 R-04（task-132；docs-delivery）**：§7 索引改为由 03 §5（单一源）生成的 BI-INDEX 块 + 索引 JSON docs/l9.5/gl-07-bi-index-2026-12-27.json（scripts/contract-bi.ps1 -Sync 生成；-CheckOnly 只读校验 drift；-VerifyDrift 追加 git diff --exit-code；旧分类表为历史保留在上文/归档）；**9 个 source-missing 名保持 planned/未实现、不写成已支持、不补 BI**；BI 仍是 32 项概念索引；**R-04 已 verified（task-135 `95606387`/task-136 `8114de25`）；post-R-04 CI run `52104731344` verified（task-138 `4f9ba596`）；GL-07 已 CLOSED（D385；F1 限定；Lead 签核 2026-12-27；见 §10）**。

<!-- BI-INDEX:BEGIN generated-by=scripts/contract-bi.ps1 authority=03-section5 do-not-edit -->
> 生成索引（**单一源** = 03 §5 BI 表，即 设计文档/03-关键词、属性、内建名与语法总表.md；由 scripts/contract-bi.ps1 -Sync 生成、-CheckOnly 校验；**勿手改本块**）：**32** 条（BI-01..BI-32）；9 个 source-missing 名保持 **planned/未实现**，不写成已支持。

| BI | 形式/名称（全部；含 planned） | 类别 | 状态/说明（据 03 §5） |
|---|---|---|---|
| BI-01 | `i16` `i32` `i64` `i8` `isize` | 标量 | ✅ 已实现（详见 03 §5） |
| BI-02 | `u16` `u32` `u64` `u8` `usize` | 标量 | ✅ 已实现（详见 03 §5） |
| BI-03 | `f32` `f64` | 标量 | ✅ 已实现（详见 03 §5） |
| BI-04 | `bool` | 标量 | ✅ 已实现（详见 03 §5） |
| BI-05 | `char` | 标量 | ✅ 已实现（详见 03 §5） |
| BI-06 | `str` | 复合（胖指针 ptr+len） | 🟡 部分可用/有缺口（详见 03 §5） |
| BI-07 | `Format` | 编译器内建格式类型 | ✅ 已实现（详见 03 §5） |
| BI-08 | `Cap` | 能力 | ✅ 已实现（详见 03 §5） |
| BI-09 | `user_ptr_addr` `user_ptr_from` `user_read_bytes_checked` `user_slice_addr` `user_slice_from` `user_write_bytes_checked` `UserPtr` `UserSlice` | 内核用户指针 | 🟡 部分可用/有缺口（详见 03 §5） |
| BI-10 | `!` | 类型 | ✅ 已实现（详见 03 §5） |
| BI-11 | `Arc` `Atomic` `Box` `Cap` `Cell` `CStr` `MaybeUninit` `Mmio` `Option` `Rc` `RefCell` `Result` `Shared` `String` `UserPtr` `Vec` `Volatile` | 库 | 🟡 部分可用/有缺口（详见 03 §5）；**planned/未实现（source-missing）**：`Arc` `Cell` `CStr` `MaybeUninit` `Rc` `RefCell` |
| BI-12 | `size_of` | 编译期常量 | ✅ 已实现（详见 03 §5） |
| BI-13 | `align_of` | 编译期常量 | ✅ 已实现（详见 03 §5） |
| BI-14 | `offset_of` | 编译期常量 | ✅ 已实现（详见 03 §5） |
| BI-15 | asm!(...)（形式名见 03 §5；未计入 85 个可解析名称） | 内建宏形式 | ✅ 已实现（详见 03 §5） |
| BI-16 | `log` `print` | 平台门面 | 🟡 部分可用/有缺口（详见 03 §5）；**planned/未实现（source-missing）**：`log` |
| BI-17 | `format` `format_into` | std/core | 🟡 部分可用/有缺口（详见 03 §5） |
| BI-18 | `fmt::write` | 编译器已知原语 | ⬜ 规划/未实现（详见 03 §5）；**planned/未实现（source-missing）**：`fmt::write` |
| BI-19 | `c-str` | 字面量 | ⬜ 规划/未实现（详见 03 §5）；**planned/未实现（source-missing）**：`c-str` |
| BI-20 | `?` | 后缀运算 | ✅ 已实现（详见 03 §5） |
| BI-21 | `@` | 字符串插值 | ✅ 已实现（详见 03 §5） |
| BI-22 | `critical_section_enter` | 内建函数 | ✅ 已实现（详见 03 §5） |
| BI-23 | `shared_new` `shared_read` `shared_write` | 内建函数 | ✅ 已实现（详见 03 §5） |
| BI-24 | `CriticalSection` | 内建类型名 | ✅ 已实现（详见 03 §5） |
| BI-25 | `cap_from_mmio` `cap_mmio_read` `cap_mmio_write` | 内建函数 | ✅ 已实现（详见 03 §5） |
| BI-26 | `assert` | 内建函数 | ✅ 已实现（详见 03 §5） |
| BI-27 | `assert_eq` | 内建函数 | ✅ 已实现（详见 03 §5） |
| BI-28 | `assert_ne` | 内建函数 | ✅ 已实现（详见 03 §5） |
| BI-29 | `Box` `Box::new` `box_new` `box_take` | 内建类型 + 内建函数 | ✅ 已实现（详见 03 §5） |
| BI-30 | `HashMap` `hashmap_capacity` `hashmap_clear` `hashmap_contains` `hashmap_entries` `hashmap_get` `hashmap_get_or_insert` `hashmap_insert` `hashmap_keys` `hashmap_len` `hashmap_new` `hashmap_remove` `hashmap_reserve` `hashmap_shrink_to_fit` `hashmap_try_reserve` `hashmap_values` `hashmap_with_capacity` | 内建类型 + 内建函数 | ✅ 已实现（详见 03 §5） |
| BI-31 | `mem_replace` | 内建函数 | ✅ 已实现（详见 03 §5） |
| BI-32 | `mem_swap` | 内建函数 | ✅ 已实现（详见 03 §5） |

> **planned/未实现（source-missing；保持 9 名、不补 BI、不写成已支持）**：`Arc` `Cell` `CStr` `c-str` `fmt::write` `log` `MaybeUninit` `Rc` `RefCell`。BI 是 32 项概念索引；源码有 83 个内建函数名不在 BI 表（概念索引 vs 全量函数清单口径差；不因此扩 BI）。

<!-- BI-INDEX:END -->

## 8. CLI 总表（已实现 vs 计划）

### 8.1 已实现子命令（15 个）与全局命令（`crates/lanc/src/main.rs`）

| 命令 | 作用 | 状态 | 测试 |
|---|---|---|---|
| `lanc <file>`（默认） | 编译单文件 → object/image | ✅ | `lanc/tests/cli.rs` |
| `lanc --check <file>` | 只检查到 MIR/借用（不产 object） | ✅ | `checks.rs` |
| `lanc --version` | 版本 / LLVM / host 三行；`commit unknown`（本地构建未注入 `MAN_COMMIT`） | ✅ | `checks.rs` |
| `lanc --help` | 用法（stdout，退出 0） | ✅ | `checks.rs::help_lists_every_shipped_command` |
| `lanc new <名字>` | 生成 `mans.toml` + `src/main.man` | ✅ | `checks.rs::new_generates_a_project_that_checks` |
| `lanc build` | 编当前包 → `target/<name>` | ✅ | `checks.rs::build_*` |
| `lanc run` | 编当前包并执行产物 | ✅ | `checks.rs::run_*` |
| `lanc test [--list] [--filter <子串>] [--exact] [--jobs <N>] [--timeout <秒>] [--retry <N>] [--shuffle[=<种子>]] [--fail-fast] <文件或目录>...` | 跑 `#[test]` 函数（返回 `i64` 0/`()` = 通过；断言 `assert`/`assert_eq`/`assert_ne`；失败 exit 9；目录递归发现；`test --help` 有详细选项） | ✅ | `lanc/tests/test_cmd.rs`；示例 `docs/manual/examples/16-tests.man` |
| `lanc doctor [--json] [--target T]` | 自检 D1–D16 | ✅ | `checks.rs::doctor_*` |
| `lanc env --json` | 10 字段环境 JSON | ✅ | `checks.rs` |
| `lanc target list\|add\|remove`（`add --file <目录\|.tar>` 离线装包） | 交叉目标登记/离线装包（仅本地登记，无 std/sysroot/交叉工具链） | ✅ | `checks.rs::target_*` |
| `lanc pkg lock\|verify [dir]` | 包锁/校验 | ✅ | `pkg.rs` 单元 5 条；⚠️ 无集成 |
| `lanc lsp` | stdio JSON-RPC LSP | ✅ | `lsp.rs` 4 条 + `checks.rs::lsp_publishes_diagnostics_on_did_open` |
| `lanc dap` | stdio DAP（Windows x64；第 162 轮起标量局部变量/参数） | ✅（局部） | `dap.rs` 单元 5 条；`checks.rs::dap_shows_scalar_locals_and_params_at_breakpoint` |
| `lanc doc [--out 目录] [--format html\|md]` | 从 `///` 生成文档 | ✅ | `checks.rs::doc_*` |
| `lanc fmt [--check] <file>` | 只动空白的格式化 | ✅ | `fmt.rs` 6 条 |
| `lanc edit <file> [--script\|--keys]` | TUI 编辑骨架 | ✅ | `checks.rs::edit_*` |
| `lanc audit unsafe <file>` | unsafe 理由审计 | ✅ | `checks.rs::audit_*` |
| `lanc termcheck` | 终端能力探针（内部；**未写进 `--help`/usage**） | ✅（未写 usage） | ⚠️ 无测试 |

> 子命令共 **15 个**：`test`、`lsp`、`termcheck`、`audit unsafe`、`edit`、`pkg`、`fmt`、`env`、`doctor`、`new`、`target`、`build`、`run`、`doc`、`dap`；表内其余行是全局命令/默认编译入口。
> `termcheck` 出厂但不在 `--help`（`scripts/contract-cli.ps1` 记 warn；是否补 help 见 `docs/l9.5/parallel-docs-requests-2026-12-22.md` R-03；**2026-12-27 更新：B10-R13 `d145d184` 已补 `--help`/`termcheck --help`，R-03 已修；上句及上表“未写 usage”为当时记录**）；`test` 的详细选项由 `lanc test --help` 打印（不在 `cli::subcommand_help` 表）。

### 8.2 已实现编译选项（从 `main.rs`/`--help` 抽取；2026-12-22 复核）

`--boot-image`、`--check`、`--diag-format human|json`、`--emit-asm`、`--emit-ir`、`--emit-mir`、
`--freestanding`、`--image-base`、`--kernel-only`、`--keys`、`--loop-vec-width N|auto`、`--param-attrs=on|off`、`--run`、
`--script`、`--target`、`-g`/`--debug-info`、`--hover`+`--at`、`--hints`、`--overflow-checks=on|off`、
`-o`、`-O0/-O1/-O2/-O3/-Os`、`--version`、`--help`

`lanc test` 选项：`--list`、`--filter <子串>`、`--exact`、`--jobs <N>`、`--timeout <秒>`、`--retry <N>`、`--shuffle[=<种子>]`、`--fail-fast`；
子命令选项：`target add --file <目录|.tar>`、`doc --out/--format`、`edit --script/--keys`、`doctor --json/--target`、`env --json`、`audit unsafe`。
（`lanc --help` + `lanc test --help` 共 **34** 个长选项；`scripts/contract-cli.ps1` 双向对照本节，2026-12-22 对齐后 0 fail。）

> **CLI 事实（2026-12-22 用现有 `lanc` 只读探测复核；与 14 章一致）**：
> - **没有 `--emit` 聚合参数**：只有 `--emit-ir`/`--emit-mir`/`--emit-asm`；**未知 flag 现在报错 exit 2**（实测 `--bogus`、`--emit=ir` 均 exit 2；旧“静默忽略 exit 0”描述已过时）。未知 `--target` 仍原样接受（`--target bogus-target --check` 实测 exit 0）。
> - `--overflow-checks=on|off`（空格写法 `--overflow-checks on|off` 实测也可）：D70 语义，默认**所有 `-O` 级别都检查**；`off` 才是显式回绕；`lanc --help` 已改为 D70/“F-4 已撤销”措辞（旧“help 仍写 F-4”已修）。
> - `--loop-vec-width <N|auto>`：**默认 4**，`0` 关闭，`auto` 按 target 原生位宽推。
> - `--param-attrs=on|off`：借用参数属性 `noalias`/`nonnull`/`dereferenceable`；**默认 off**（第 134 轮起；GAP-02 已关闭，等独立复核/基准；`on` 为实验性）。
> - `--diag-format human|json`：默认 human；json 为 0 基行/UTF-16 列 + startByte/endByte。
> - `-g`/`--debug-info`：产 DWARF 行表；`--hover --at <字节偏移>`/`--hints`：LSP hover / inlay hint 后端。
> - `--version`：三行（`lanc 0.1.0 (commit unknown)` / `LLVM 23.1.7` / `host x86_64-pc-windows-msvc`）；commit 来自构建期 `MAN_COMMIT`，本地构建为 `unknown`。
> - `--target <triple>`：任意字符串原样接受，**无 Tier 表 / triple 白名单**；`DATALAYOUT` 硬编码 x86_64 —— 见 22 章 GAP-16。
> - `lanc test` 选项见上/`lanc test --help`；`termcheck` 出厂但**未写进 `--help`**（内部探针；`contract-cli.ps1` 记 warn；R-03 待主线/Lead 决定是否补 help；**2026-12-27 更新：B10-R13 `d145d184` 已修 R-03，`termcheck` 已进 `--help`/`termcheck --help`；此句为当时记录**）。

### 8.3 计划命令（未实现，按 14/17 章）

`lanc component install`、`lanc migrate`、`lanc toolchain`/`lancup`

### 8.4 退出码与诊断格式

| 项 | 规则 | 状态 |
|---|---|---|
| 退出码 | 0 成功；1 编译错误；2 用法错误（实测 `--kernel-only` 单独用 = 2） | ✅（具体分码见 14 章） |
| 文本诊断 | 有 `error[E-XXX]`/`warning[W-XXX]`；⚠️ **无 `文件:行:列` 与 caret**（与 LSP 交互需 JSON） | 🟡 |
| JSON 诊断 | `--diag-format json`：0 基行列、UTF-16 列（对齐 LSP） | ✅ |
| 警告输出 | `W-*` 单独通道，不影响退出码 | ✅ |
| 机器可读 | 一次编译只产出一个 JSON 对象 | ✅ |

> **已知缺口（22 章 GAP-16，2026-12-22 复核）**：无 `--emit` 聚合参数（未知 flag 已改为 exit 2，不再静默）；未知 `--target` 仍静默接受（`--target bogus-target` exit 0）；`DATALAYOUT` 硬编码 x86_64；本地 `--version` `commit unknown`（release 构建注入 `MAN_COMMIT`）；`--help` 的旧 F-4 语义已修。关闭条件见 22 章。

## 9. 契约测试清单

| 测试 | 位置 | 校验内容 | 状态 |
|---|---|---|---|
| 诊断码契约 | `crates/l-frontend/tests/contract.rs` | 遍历 `codes::ALL`：格式/重复/文档一致/级别 | ✅ |
| 旧原型契约 | `crates/man-frontend/tests/contract.rs` | `ALL` + `PLANNED` 对照 | 🟡 原型 |
| 属性契约 | `crates/l-hir/tests/visibility.rs`、`lanc/tests/checks.rs`；`scripts/contract-attrs.ps1` | 未知属性/未实现属性/`align` 值；`KNOWN_ATTRS`/`UNSUPPORTED_ATTRS` ↔ §5 只读对照（集合/计数/`#[test]` 状态/有效未实现） | ✅（脚本 `-CheckOnly` 0 fail，2026-12-22；未接 CI） |
| 关键字契约 | `crates/l-frontend/tests/contract.rs`；`scripts/contract-keywords.ps1` | 27 个 `KEYWORDS` 逐条 + 顺序固定；`self`/`Self` 不在 lexer；18 §6 顺序三方对照 | ✅（脚本 0 fail） |
| CLI 契约 | `crates/lanc/tests/cli.rs` + `checks.rs::help_lists_every_shipped_command`；`scripts/contract-cli.ps1` | 主要 flags + `--help` 子命令清单；`--help`/`main.rs`/`cli.rs` ↔ §8（15 子命令/34 长选项）只读对照 | ✅（脚本 0 fail；`termcheck` 为 warn） |
| 手册示例实测 | `scripts/manual-verify.ps1` | `docs/manual/examples/` 正例 `--run`/`lanc test`、负例 `--check`/audit；逐行 stdout/错误码 | ✅ 本地 26/26（2026-12-22）；未接 CI |
| 文档-代码双向 diff | `scripts/contract-all.ps1` + `.github/workflows` | `scripts/check.cmd` 仍只跑 fmt/clippy/test/evidence；`contract-all -CheckOnly` 已可本地跑；CI/`check.ps1` 接入待 R-06 | 🟡 脚本已备，CI 未接 |

## 10. 现状与差距

| 项 | 状态 | 说明 |
|---|---|---|
| 诊断码单一源（编译器） | ✅ | `diag.rs` + `codes::ALL` + contract.rs |
| 诊断码总数 | ✅ **102** | `codes::ALL`（`E-*` 99 + `W-*` 3；2026-12-19 主线 R7 新增 `E-ASSERT-FAILED`；2026-12-22 仍 102，以 `diag.rs`/`status/manifest.json` 为准）；§3.0 为全量清单，旧表 58 条仅历史 |
| 未发出的码 | ⚠️ 1 | `E-ITEM-INTERNAL`；`E-CAP-COPY` P0-21 已修 |
| 未注册的工具级码 | ⚠️ 11（§4.5 分诊） | `E-UNSAFE-REASON`、`E-PKG-*`（5）、`E-DOCTOR-STD/TARGET-PKG/DISK/NET`（4）、`E-ASM-OPERAND-UNSUPPORTED`（1）；不进 `codes::ALL`；D37 工具码表待评审 |
| 文档提到但不存在的码 | ⚠️ | `E-REPR-UNKNOWN`、`E-NO-ALLOC` 不存在；`E-MOVE-*` 除已落地 `E-MOVE-OUT-OF-REF` 外的计划码；`E-CAP-REVOKED` 为运行期码（不入 `codes::ALL`）；见 §4.4/§4.5（对应 22 章 GAP-06 等） |
| 文本诊断无行列/caret | ⚠️ P1 | 影响人读与 CI 断言 |
| CLI/target 契约 | ⚠️ GAP-16 | 无 `--emit` 聚合；未知 flag 已报错 exit 2（2026-12-22 复核）；未知 target 仍静默接受；`DATALAYOUT` 硬编码；本地 `commit unknown`；`--help` 旧 F-4 语义已修 |
| 关键字/属性/CLI 生成化 | 🟡 | 属性/关键字/CLI 已有只读对照脚本（`scripts/contract-*.ps1`）+ 统一 `contract-all`；2026-12-22 将 §5/§8 与源码/`--help` 对齐（`-CheckOnly` 0 fail）；**CI 未接（R-06）**；BI 未契约化（R-04）；诊断码以 `codes::ALL` 为源生成 |
| 手册示例实测 | 🟡 | `scripts/manual-verify.ps1` 26/26（本地；`docs/manual/examples/`）；QEMU/干净 VM/Linux/CI 未做（`docs/l9.5/gl-05-06-07-common-01-plan-2026-12-22.md`） |
| 每码正/负例强制 | ⬜ | 原设计要求，现未逐码强制（22 章 GAP-08） |


> **2026-12-27 §10 历史注（task-128/131；R-03/BI/A57/B10；不关闭）**：上表为当时快照，当前补充如下——① **R-03 已修**：B10-R13 `d145d184` 把 `termcheck` 加进 `--help`/`termcheck --help`（非 B9）；B10-R13 记录 `contract-all -CheckOnly` **0 fail/0 warn/5 info PASS**；**独立 verify task-127 待**（B5 19:25 复核曾见 `warn=binary_stale`：lanc 19:12:55 旧于源码 19:25:24；需最新构建复跑，非 R-03）。② **R-06/CI 已接**：`contract-all`/`manual-*`/QEMU 已进 `check.ps1`+`ci.yml`；**contract-bi** 由 task-124（`b8fed8d6`）进 `check.ps1`+`ci.yml`，**CI run `52097317089` success 4/4**，BI 日志 **0 fail/0 warn/2 info PASS**（`docs/l9.5/verify-task-124-contract-bi-ci-2026-12-27.*`；$0 无付费）。③ **BI 单一源（R-04）仍缺口**：BI 表/18 §7 仍人工维护；9 source-missing（Arc/Rc/RefCell/Cell/MaybeUninit/CStr/c-str/fmt::write/log）= **planned/未实现**（不写成已支持、不补 BI；见 `gl-07-b4-r11-bi30-classification-2026-12-27.md`）；生成式写入/`git diff --exit-code` 回写未做（18 Lead-owned）。④ **A57 = B10 FN**（IR-83 同族；非 B9）：B10-R12 发现 FnMut 闭包存活期外部写根（Man 允/Rust E0506）；Lead D372 判 FN（非 FN-DIFF）；**B10-R14 `38de4f6b` 已收紧为拒**；**待 verify task-129/133；不写成安全/已验证**；IR-83 OPEN；**B10 21/40（非 B9；R20 半程审计 `1ab87a9b`、R21 批 7 `0b1b329e`；R15–R19 CI 待回填；R20 全量门未跑（锁 busy）；R22+ GAP-03；不写 R22+ 结果）**。⑤ **GL-07 未关闭**（R-03 已修、contract-bi 进 CI；**fresh contract-all 0 fail/0 warn/5 info 已由 task-127 formal verify 归档**（`83baca1a`；`verify-task-127-r03-fresh-contract-all-2026-12-27.{json,md}`；`34b7fc60`；归档 `Man大文件\task-127-r03-fresh-contract-all-2026-12-27\`）；**Lead D375：R-04 不 waiver，task-132 实现 BI 单一源/生成化 + `git diff --exit-code`**；仍缺 R-04、生成化；**task-127 完成；task-129/133 A57 verify 待**）；**GL-05/GL-06/GL-07 仍 0/3 可签核**；Gate-L NOT_PASSED；1.0 未完成；不发布/不 tag；不代签/不预判 v57；P0 不 waiver；L2。

> **2026-12-27 task-131 补充（O1–O7；不关闭）**：**A57 状态词＝“B10-R14 已收紧；待 verify task-129/133；不写成安全/已验证”**；**B10 21/40**（R20 `1ab87a9b`、R21 `0b1b329e`；R15–R19 CI 待回填；R20 全量门未跑；R22+ GAP-03；非 B9）；**fresh contract-all 0/0/5** 已由 task-127 formal verify 归档（`83baca1a`；`verify-task-127-r03-fresh-contract-all-2026-12-27.*`；`34b7fc60`）；**R-04 不 waiver**（Lead D375；task-132 实现单一源/生成化 + `git diff --exit-code`；9 source-missing 保持 planned/未实现）；**GL-06 D0 时点**=2026-12-27 18:42–18:43（B10-R9 树 `7d14524a`）；**5,355 行含测试 2,667**；D0 纯内存、不覆盖 B9/B10；D1–D4 等 GL-08；**GL-07/GL-05/GL-06 仍未关闭、0/3 可签核、Gate-L NOT_PASSED、1.0 未完成**；不发布/不 tag；不代签/不预判 v57；P0 不 waiver；L2。

> **2026-12-27 task-137 补充（D380；F1；GL-07 仍未关闭）**：**F1 关闭口径=BI 生成化（03 §5→18 §7 BI-INDEX+JSON；R-04）+ attrs/CLI/诊断码/关键字只读对照 + CI**（不要求全生成化/回写）；**R-04 verified**（task-135 `95606387`/task-136 `8114de25`：`-CheckOnly` 0/0/2；`-VerifyDrift` 0；负向 drift 1 fail；生成化仅 BI）；**R-03 verified**（task-127）；**fresh contract-all 0/0/5**；**A57 verified（行为/限定；task-133 `980ec4d0`；20/20；非通用内存安全；IR-83 OPEN）**；**GL-07 可进入 Lead/verify 关闭签核（有条件/范围限定），当前未关闭**：待 task-134（主线 p36 A57 行）+ post-R-04 CI/task-138 + Lead/verify 终核；外部人工审计待（Gate-L 级）；9 planned/83 source-only/`-VerifyDrift` 非 CI（CI=`-CheckOnly`）已列明；关闭记录筹备稿 docs/l9.5/gl-07-closure-record-2026-12-27.md；**B10 22/40（派发时点；R22 `a011e36f`）→ 23/40（R23 `55863092` 已收口；R24+ GAP-03；非 B9；不写 R24+ 结果）**；**GL-05/06/07 仍 0/3；GL-07 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/不 tag；不代签/不预判 v57；P0 不 waiver；L2。**

> **2026-12-27 task-141 补充（D383；GL-07 仍未关闭）**：**task-134 完成**（p36 A57 行已由 Lead 同步 D381 `6e3bb493`：verify task-133 PASS 行为 FIXED/限定/非通用安全；IR-83 OPEN）；**post-R-04 CI 实跑 PASS**：run `52104731344`（head `a011e36f`；att1 success 4/4；Windows job `161113702107` step 13 contract-bi single-source PASS 0/0/2；contract-all 0/0/4）；**fresh 本地 contract-all 0/0/5、contract-bi 0/0/2、`-VerifyDrift` 0**、contract-cli 0/0/1；verify task-138 `4f9ba596`（D383 验收）；**待 task-139 independent 终核 → Lead 签核**（不代签）；外部人工审计待（Gate-L 级）；F1 边界/9 planned/83 source-only/生成化仅 BI/`-VerifyDrift` 非 CI 不变；**GL-07 仍未关闭；GL-05/06/07 仍 0/3 可签核；Gate-L NOT_PASSED；1.0 未完成**；**B10 24/40（R24 `02610896` 已收口；R25+ GAP-03；非 B9；不写 R25+ 结果）**；不发布/不 tag；不代签/不预判 v57；P0 不 waiver；L2。

> **2026-12-27 task-142 补充（D385；GL-07 CLOSED（F1 限定）；整体 1/3）**：**Lead D385 正式签核 GL-07 CLOSED（F1 限定；2026-12-27）**（`设计文档/19` §5.209；task-139 `241cd7dd` independent PASS；task-138 `4f9ba596` verify；task-142 落库正式关闭记录 docs/l9.5/gl-07-closure-record-2026-12-27.md）；**范围 F1**=BI 生成化（03 §5→18 §7 BI-INDEX+JSON；R-04）+ attrs/CLI/诊断码/关键字只读对照 + CI（不要求全生成化/回写）；**证据**：R-03/R-04/A57 verified；fresh 本地 contract-all 0/0/5、BI 0/0/2、VerifyDrift 0；post-R-04 CI run `52104731344`（head `a011e36f`；4/4；step 13 contract-bi single-source PASS 0/0/2；contract-all 0/0/4）；task-134 完成（p36 A57 行 D381）；task-139 PASS；**残余（列明、不阻塞）**：外部人工审计待（Gate-L 级）；9 planned/83 source-only；生成化仅 BI；`-VerifyDrift` 非 CI（CI=`-CheckOnly`）；A57 仅行为 FIXED/限定/非通用安全/IR-83 OPEN；O-a：B10 24/40、R25 优先修 never-call `store void`（GAP-25/GL-11j P1；task-140）→ 之后 GAP-03→GAP-07/GL-04d→GL-04c→GL-11j；不写 R25+ 结果；O-b：CI contract-all info 4 vs 本地 5（均 0/0；info-only 环境差异）；**整体 1/3（GL-07 已关；GL-05/06 仍 0/2、未关闭）；Gate-L NOT_PASSED；1.0 未完成；外部审计仍待；IR-83 OPEN**；**GL-07 关闭 ≠ Gate-L 通过**；不发布/P0 不 waiver/L2；不代签/不预判 v57。

> **2026-12-27 task-158 补充（D398；GL-01 Linux glibc 支持边界；临时、待用户确认；不关闭）**：**task-154 `93519bdf`**：**Ubuntu 24.04 clean VM deb 32 PASS/0 FAIL/2 NOTE**；**Fedora 43 strict air-gap 62 PASS/0 FAIL/3 NOTE**；**Rocky 9.9 strict air-gap 52 PASS/10 FAIL/3 NOTE 未通过**——捆绑 LLVM 23.1.7 需 `GLIBC_2.38`/2.36，Rocky 9.9 glibc 2.34（`version 'GLIBC_2.38' not found`→`E-DOCTOR-LLVM`）；安装/rpm/回滚通过；**非 lanc 代码缺陷**；**不给 Rocky 9 通过**。**Lead D398 临时边界（待用户确认；task-160 复审；task-162 按 D402 readelf 更正）**：**lanc 本体 = musl static-pie（readelf 无 NEEDED/PT_INTERP/GLIBC → 无 glibc 动态依赖；不得写 lanc≥2.38/2.39）**；**完整工具链最低 glibc ≥2.38**（clang/ld.lld/llvm-as 直接≤2.34；捆绑 libstdc++.so.6 需 2.38+2.36；libgcc_s.so.1 需 2.35；Rocky 9.9 日志 GLIBC_2.38 not found 由 libstdc++.so.6 要求）；**Rocky 9.9/RHEL 9：lanc/安装/rpm/回滚可运行；完整工具链（doctor/--run）不支持；整体不通过**；**Ubuntu 24.04（deb 32/0/2；strict air-gap 待 verify task-170）、Fedora 43（strict air-gap 62/0/3）通过**；**Rocky 10.3 当前终稿 bundle 通过**（clean VM strict air-gap 62/0/3；完整工具链 LLVM 23.1.7/doctor 0/0/--check PASS；tar/rpm/D180 回滚/残留通过；--run ENV host crt/gcc；deb 未测；task-168 `092760f3`；旧 F-04 33/0/1 旧证据保留、不当当前已验）；Debian 12 镜像占位；**不给 Rocky 9 通过**；旧 glibc LLVM 独立工具链=后续可选任务/不现在做。**已按 D402 更正**：旧 IR-30/README “lanc 需 glibc ≥2.39” 对当前产物不成立→历史化/更正；详见 docs/l9.5/gl-01-glibc-support-matrix-2026-12-27.md 与 README 平台支持边界。**GL-01 未关闭；GL-10 未过；Gate-L NOT_PASSED；1.0 未完成；不发布**；不代签/不预判 v57；P0 不 waiver；L2。

> **2026-12-27 task-162 补充（D402 readelf 定论；更正 task-158 两处过宽表述）**：**task-160 `193cbc77` readelf/ELF（WSL 当前 full-tree；lanc sha `635beb7c…`）**：**`lanc` 本体 = musl static-pie；`readelf -d` 无 NEEDED、`readelf -l` 无 PT_INTERP、`readelf -V` 无 GLIBC → 无 glibc 动态依赖；不得写“lanc 本体 ≥2.38/≥2.39”**；clang/ld.lld/llvm-as 动态 ELF 直接 GLIBC 引用 ≤2.34，但捆绑 **libstdc++.so.6 需 GLIBC_2.38+2.36、libgcc_s.so.1 需 2.35 → 完整工具链最低 glibc ≥2.38**（Rocky 9.9 失败日志 `GLIBC_2.38 not found (required by .../lib/libstdc++.so.6)`）；**Rocky 9.9：lanc/安装/rpm/回滚可运行；完整工具链（doctor/--run）不支持；整体不通过（52/10/3）**；**Rocky 10.3 当前终稿 bundle 通过**（clean VM strict air-gap 62/0/3；完整工具链 LLVM 23.1.7/doctor 0/0/--check PASS；tar/rpm/D180 回滚/残留通过；--run ENV host crt/gcc；deb 未测；task-168 `092760f3`；旧 F-04 33/0/1 旧证据保留、不当当前已验）；旧 IR-30/README “lanc≥2.39” 对当前产物不成立→历史化/更正；**D398 临时边界待用户确认（非 waiver）；GL-01 未关闭；GL-10 未过；Gate-L NOT_PASSED；1.0 未完成；不发布**；详见 docs/l9.5/gl-01-glibc-support-matrix-2026-12-27.md 与 README 平台支持边界。

> **2026-12-28 task-171 补充（D412/task-168；Rocky 10.3 当前 bundle 通过）**：**task-168 `092760f3`**：**Rocky 10.3（Red Quartz；当前终稿 bundle `a000dd5f`/代码 `5697b1ba`）clean VM strict air-gap 62 PASS/0 FAIL/3 NOTE**；**完整工具链通过**（LLVM 23.1.7 找到；doctor 0/0；`--check` PASS；无 GLIBC_2.38 缺符号）；tar/rpm/D180 回滚/sbom/卸载/残留通过；**`--run` ENV**（cloud image 缺 host crt/gcc；非产品失败）；**deb 未测**（无 dpkg）；glibc 具体版本未打印（行为证据=LLVM/doctor；预期 ≥2.39）。**当前矩阵**：**Ubuntu 24.04 ✓**（deb 32/0/2；**strict air-gap 待 verify task-170**）；**Fedora 43 ✓**（strict air-gap 62/0/3）；**Rocky 10.3 ✓**（当前 bundle；62/0/3）；**Rocky 9.9 ✗ 52/10/3**（仅 lanc/安装/rpm/回滚可运行；完整工具链不支持；整体不通过）；**lanc=musl static-pie 无 glibc**；**完整工具链最低 glibc ≥2.38**；**旧 F-04 Rocky 10.3 33/0/1 旧证据保留、不当当前已验**；旧 IR-30/README lanc≥2.39 历史化；**D398 最低 glibc 边界仍待用户确认（非 waiver）**；Ubuntu strict air-gap/Debian 12 未定；Debian 12 镜像占位；**GL-01 未关闭；GL-10 未过；Gate-L NOT_PASSED；1.0 未完成；不发布；不称 clean**；详见 docs/l9.5/gl-01-glibc-support-matrix-2026-12-27.md 与 README 平台支持边界。

## 11. 待办（历史：第 3 轮起；2026-12-14 核对）

> 2026-12-22（并行 AI-1 `docs-delivery`，Lead 授权 R-01）：§5 属性计数/`#[test]` 状态、§8 CLI（`test`/长选项/`termcheck` 现状/未知 flag 行为）、§4.5 extras 分诊、§9/§10 已对齐当前源码与只读探测；`contract-all.ps1 -CheckOnly` 0 fail。TODO-18-05 仍余：CI 接入（R-06）、BI 单一源（R-04）、生成写入模式；TODO-18-02/03/04/06/07 未动。

| 编号 | 事项 | 依赖 |
|---|---|---|
| TODO-18-01 | ✅ 补 `E-CAP-COPY` 发射点 + 负例（P0-21） | 已完成 |
| TODO-18-02 | 补 `E-ITEM-INTERNAL` 跨包发射点（P1） | 07 章/包实现 |
| TODO-18-03 | 工具级码表方案（`E-UNSAFE-REASON`/`E-PKG-*` 进 `ALL` 或单列） | D37 待评审 |
| TODO-18-04 | 建议码评审（§4.3）；`E-CAST-INVALID` 已注册，剩余目标形态见 §4.3 | D29 等 |
| TODO-18-05 | 关键字/属性/CLI 生成式单一源 | 14/15 章 |
| TODO-18-06 | 文本诊断补 `文件:行:列` + caret | 14 章 |
| TODO-18-07 | 每码至少 1 正/负例的 CI 强制 | 15 章（22 章 GAP-08） |
| TODO-18-08 | ✅ 补 `--version`（三行）/`--help` 并纳入契约 | 已完成（`commit unknown` 见 GAP-16） |

## 12. 决策回写（历史：第 7 轮；2026-12-14 按实现核对）

- **D23 属性参数**：`ident` / `ident(N)` / `ident = "字符串"` 三种 + 位置字符串 + 逗号多参数**均已支持**（`parser.rs:499-570`；`link_section`/`unsafe(reason=...)` 实测通过）；`repr` 多参数组合除外。
- **D37 工具级码表**：`E-UNSAFE-REASON`、`E-PKG-TOML/MANIFEST/CYCLE/NAME/LOCK` 需登记（进 `codes::ALL` 或独立工具表）并纳入契约测试（未决）。
- **D38 已落地**：`;` 报 `E-PARSE-SEMI` 并继续恢复解析（`parser.rs:1251-1273`）；`E-CAST-INVALID` 已进 `codes::ALL`（§3.0 #10），不再是建议码。
- **诊断格式实测**：文本无位置、JSON 有 0 基行列 + 字节偏移（21 章 §2.5）——§8.4 引用的即为该真实样例。

## 13. 交叉引用

- 原文档（历史沿革）：§9 测试与质量（诊断质量/契约生成）、§17.4 简洁、§17.10 契约；AGENTS 硬规则 10（文档从代码生成）。
- 本目录：03（属性/关键字/内建名语义）、04（词法码）、05（语法码）、07/08（名字/类型码）、09（MIR 码）、10/11（安全/失败码）、12（asm/panic 码）、13（Format 码）、14（CLI/诊断格式）、15（契约测试门禁）、19（D37 等待评审决策）。
