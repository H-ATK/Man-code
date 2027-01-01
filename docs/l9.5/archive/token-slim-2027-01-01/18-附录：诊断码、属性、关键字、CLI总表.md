# Archive — 18-附录：诊断码、属性、关键字、CLI总表.md

> 来源：`设计文档/18-附录：诊断码、属性、关键字、CLI总表.md`（D508 token 瘦身；原文未改，仅移出正文）
> 备份：`Man大文件/token-slim-2027-01-01/Man语言开发/18-附录：诊断码、属性、关键字、CLI总表.md`
> 说明：以下为移出的非规范/历史/证据/实现状态内容；正文保留指针。当前口径见 19 D505/D507/D508。

---

## 归档段：§3.1–§3.8 旧诊断表（历史）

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


---

## 归档段：§4.5 自动对照 extras 分诊（历史）

### 4.5 自动对照 extras 分诊（2026-12-22）

`scripts/gen-diag-list.ps1 -CheckOnly` 报告 18 正文出现、但 `codes::ALL` 没有的 28 个 token；**不是缺码**（102/102 全覆盖），是正文里的前缀/工具级/运行期/占位写法。分诊如下（脚本按 `(E|W)-[A-Z0-9-]+` 提取，故会把家族前缀与占位符也算进来）：

| 类别 | 数量 | 项 | 处理 |
|---|---:|---|---|
| 家族/正则前缀（非独立码） | 10 | `E-ABI-`、`E-ATTR-`、`E-CFG-`、`E-DOCTOR-`、`E-FORMAT`、`E-LINK-`、`E-MOD-`、`E-MOVE-`、`E-PKG-`、`E-TARGET-` | 文档写法/测试断言前缀；不是独立诊断码（§4.2/§4.3 已说明） |
| 工具级/审计级/包管理（不在 `codes::ALL`） | 11 | `E-ASM-OPERAND-UNSUPPORTED`、`E-DOCTOR-DISK`、`E-DOCTOR-NET`、`E-DOCTOR-STD`、`E-DOCTOR-TARGET-PKG`、`E-PKG-CYCLE`、`E-PKG-LOCK`、`E-PKG-MANIFEST`、`E-PKG-NAME`、`E-PKG-TOML`、`E-UNSAFE-REASON` | §4.2/§4.3 登记；工具码表（D37）待评审；不进 `codes::ALL` |
| 运行期码（不入 `codes::ALL`） | 1 | `E-CAP-REVOKED` | R34 登记（§4.4 / 10 §3.6.4） |
| 规划/历史/占位 | 6 | `E-MIR-PATH-SENSITIVE`（未加专用码，§4.3）、`E-NO-ALLOC`（不存在）、`E-REPR-UNKNOWN`（不存在）、`E-XXX`、`W-05`、`W-XXX`（示例占位） | 仅文档；不加入 `codes::ALL`；旧占位符后续可清理 |

> 结论：当前“18 有而 `codes::ALL` 无”的 28 项**均为已说明/非独立码**，不需要为消 extras 改 `codes::ALL`；`gen-diag-list.ps1 -CheckOnly` 只对“缺”失败（102/102 通过），extras 由本表 + `scripts/contract-all.ps1`（info）记录。


---

## 归档段：原 §10–§13（现状与差距/待办/决策回写/交叉引用） 归档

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

---

