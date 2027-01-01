# GL-04e 包可见性（`#[internal]` 跨包强制）设计 / 切片计划（2027-01-01）

> 状态：**S1–S4 已落**（S1 最小包模型 `f11d5df8c`；S2 跨包 `E-ITEM-INTERNAL` 强制 + trait/impl/方法 `#[internal]` 显式拒绝；S3 测试固化 + 泛型 internal 诊断点名源码名 `3cedef04f`；S4 07/22 文档回填（见 §6））。
> **不关 GAP-07 / GAP-05 / GL-04e / Gate-L，不称 clean；不把未做项写成已实现。**

## 1. 背景与有界盘点（2027-01-01，源码/实测）

- Gate 目标（GL-04e）：**跨包 `#[internal]` 发射点 + 负例**；`E-ITEM-INTERNAL` 真实发出；同包正例 / 跨包负例；**不能只记录不强制**。
- 现状：
  - `E-ITEM-INTERNAL` 已在 `crates/l-frontend/src/diag.rs` 注册（`codes::ITEM_INTERNAL`），**全仓无发出点**（07 §3.2.2 如实记录）。
  - `#[internal]` 只记录在 `HirFn.internal` / `HirConst.internal`（`resolve.rs::check_attrs` 返回值）：fn/const 记录但从不检查；`struct`/`enum`/`static` 的 internal 返回值被丢弃；trait / impl 块 / impl 方法未校验 `#[internal]`（静默忽略）。
  - `.mans` 库 = 入口 `.man` 同目录 `*.mans` 文本拼接进同一 `Program`（`lanc/src/main.rs::load_libraries`），全部项扁平可见；`mans.toml` 只被 `lanc pkg` 读；`lanc build` 只编 `src/main.man`，**不加载依赖包**（07 §3.4.4 如实记录：跨包编译 ⬜）。
  - `crates/lanc/src/pkg.rs` 已有 `[package]` / `[dependencies] path` 解析、递归依赖 / 环检测（`E-PKG-CYCLE`）/ 名字一致（`E-PKG-NAME`）/ 缺 manifest（`E-PKG-MANIFEST`）/ TOML（`E-PKG-TOML`）；`[workspace]` 仍被拒（GAP-05）。
  - 模块系统：无 `mod`；库可见性靠扁平名字。`.mans` 项同时被 `MansLibraries`（`use lib::name` 索引）与 `fns/consts/type_names/statics` 全局表解析（`.mans` 名字走本地表，优先于 `imported`）。
- **结论**：GL-04e 可独立完成，但必须先有**最小包边界**：把入口包声明的 path 依赖包 `.mans` 加载进编译单元，并按 `Span.file` 标记每项/每引用的属包；否则“跨包”无从判定。不需要 workspace、惰性编译、签名元数据、全限定路径，也不改语义/codegen/链接模型。

## 2. 最小可行模型（v1 边界）

**包发现**
- 入口 `.man` 所在目录**向上**找 `mans.toml`（与 `lanc build` 的 `find_package_root` 同规则）。
- 找不到 manifest → **不启用包检查**（单文件 / 旧 `.mans` 拼接行为不变：`#[internal]` 仅记录，同文件/同目录 `.mans` 可用）。
- 找到 manifest（入口包 pkg 0）：依赖包 = `[dependencies]` 递归 path 依赖（`pkg::resolve_package_dirs`，按依赖名排序、规范化路径去重、环/名不符/坏 manifest 报既有 `E-PKG-*` 并中止编译；**不新增诊断码**）。`[workspace]` 仍不支持（不引入）。
- 库文件：**入口包** = 入口 `.man` 同目录 `*.mans`（既有规则；`lanc build` 即 `src/*.mans`）；**依赖包** = `<dep>/src/*.mans`（若 `src` 目录存在）否则 `<dep>/*.mans`（即 07 §3.4.1 包根布局）。均非递归、文件名排序；库名 = 文件 stem（沿用 `MansLibraries`）。
- 加载顺序：入口包 `.mans` → 依赖包（按包名/文件名排序）→ 入口 `.man`（既有“库在前、主文件在后”）。全部库项在 `program.items[..lib_item_count]`，`lib_spans` 覆盖。

**强制范围（v1）**
- 顶层 `fn` / `const` / `static` / `struct` / `enum` 的 `#[internal]`：
  - 同包（入口包：入口 `.man` + 入口包全部 `.mans`；依赖包：该包自身全部 `.mans`）→ 可用；
  - 跨包引用 → **`E-ITEM-INTERNAL`**，在**引用点 span** 报，点名项名、属包、引用包；help：去掉 `#[internal]` 公开，或把使用者放进同一个包。
- 检查点（`resolve.rs::check_internal`）：
  - 函数名：`resolve_callee`（`Path`）、`resolve_path_ctx`（FnRef 值位置）；
  - 常量名：`resolve_path_ctx`（Const）、数组长度/重复次数/位域宽度常量表达式（`check_len_names`）；
  - 静态量名：`resolve_path_ctx`（statics）；
  - 类型名：`lower_type`（`Named`，覆盖字段/参数/返回/`size_of`/`align_of`/`offset_of` 等）、`resolve_variant`（`Enum::Variant`）、`resolve_callee`（`Struct(...)` 构造与 `Type::assoc(...)` 关联函数）；
  - `use lib::item`：`resolve_use` 对 fn/const 名称检查（导入点也报 `E-ITEM-INTERNAL`）。
- `#[internal]` 写在 **trait / impl 块 / impl 方法** 上 → **`E-ATTR-UNSUPPORTED`**（v1 不支持类/方法级可见性边界；显式拒绝，绝不静默当成生效）。
- 默认公开不变（Man 无 `pub`）；`#[opaque]`/字段可见性/域隔离不在本项。

**v1 不做 / 已知边界（如实记录，不宣称）**
- 跨包同名项/同名库仍按旧规则 `E-RESOLVE-DUPLICATE`/扁平索引（GAP-05）；无全限定路径 `dep::item` 命名空间隔离；无 `[workspace]`。
- **签名/返回类型间接泄漏不检查**：依赖包公开函数返回 internal 类型时，调用方经类型推断拿到值不在引用点报错（只检查显式写出的类型名/项名）。
- 方法 / 关联函数 / trait 级 `#[internal]` 不支持（显式拒绝写属性）；字段一律公开。
- 惰性编译/签名元数据、跨包单态化去重、`#[internal]` 对生成代码/链接符号的可见性影响不做（内部项仍编进产物，只是源语言层不可跨包命名；不是安全边界——见 07 §3.2.2 口径）。
- GAP-07（域/可见性隔离）、GAP-05（包/名字规则完备性）**仍不关闭**。

## 3. 落点

- `crates/lanc/src/pkg.rs`：`resolve_package_dirs(root) -> Result<Vec<(String, PathBuf)>, PkgError>`（复用 `load_manifest`/环检测，返回各依赖包名 + 目录）。
- `crates/lanc/src/main.rs`：`load_libraries` 按包加载 `.mans`、产出 `PackageCtx`（`file_pkg` / `pkg_names`）并透传 `resolve_with_packages`；包错误打印 `error[E-PKG-*]` 并 exit 1。
- `crates/l-hir/src/resolve.rs`：`PackageCtx` + `resolve_with_packages` + `internal_fns/consts/statics/types` 记录 + `check_internal` + trait/impl/method 显式拒绝；`resolve` / `resolve_with_libs` 保持（空上下文 = 旧行为）。
- `crates/l-hir/src/lib.rs`：导出 `PackageCtx` / `resolve_with_packages`。
- 测试：新增 `crates/lanc/tests/package_visibility.rs`（包/跨包端到端）、`crates/l-hir/tests/visibility.rs`（PackageCtx 单测追加）；回归 `lanc_pkg_*`、`lanc new/build`、`mans_lib`、`visibility`。

## 4. 切片

| 切片 | 内容 | 正/负例 | 状态 |
|---|---|---|---|
| S1 | 最小包模型：`pkg::resolve_package_dirs` + 包感知 `load_libraries`（依赖包 `.mans` 加载、file→pkg 标记、坏 manifest/环报错）+ `PackageCtx` + `resolve_with_packages` 入口透传（尚无 `E-ITEM-INTERNAL`） | 无 manifest 旧行为回归；有 manifest 无依赖；带依赖加载公开项 | ✅ 已落（2027-01-01；`package_visibility` 2 tests + 定向回归 pkg/manifest/build/mans/bom/mans_lib/cli new/visibility 全过） |
| S2 | resolver：记录 internal（fn/const/static/struct/enum）；各引用点 + `use` + 长度/位宽常量跨包 `E-ITEM-INTERNAL`；trait/impl/method 上 `#[internal]` 显式 `E-ATTR-UNSUPPORTED` | 同包正例（入口包 `.mans`、依赖包自身）；跨包 fn/const/static/struct/enum/use 负例 | ✅ 已落（2027-01-01；`package_visibility` 6 tests + `l-hir visibility` 13 tests；定向回归 checks 406/method_receiver 23/generics 8/const_static 4/mans_lib 9 全过） |
| S3 | 测试固化 + 回归：transitive 依赖、泛型 internal 负例、公开 API 运行期正例、`lanc build` 正负、无 manifest 回归 | 见下；证据在测试文件头注释 | ✅ 已落（2027-01-01；`3cedef04f`；`package_visibility` 6→**14 tests**；泛型 internal 诊断点源码名；定向回归 l-hir visibility 13/generics 8/const_generics 3/mans_lib 4 全过；fmt 0） |
| S4 | 文档回填：07 §3.1.2/§3.2.1/§3.2.2/§3.4.4、22 GAP-07/GAP-05 现状、计划更新（**不关 GAP/Gate**） | 文档一致性 | ✅ 已落（2027-01-01；见 §6） |

### 4.1 计划测试清单（`crates/lanc/tests/package_visibility.rs`）

1. **同包正例**：入口包 `src/helpers.mans` 的 `#[internal] fn/const/static/struct/enum` 在 `src/main.man` 使用 → 通过并运行期正确；
2. **跨包负例（逐类）**：app → liba，调用 liba internal fn、读 internal const、取 internal static、用 internal struct（类型位置/构造）、用 internal enum（构造/模式/match）→ `E-ITEM-INTERNAL`，点名项/`liba`/`app`，退出码 1；
3. **`use` 负例**：`use liba::liba_secret` → `E-ITEM-INTERNAL`；
4. **跨包公开正例（运行期）**：liba 公开 fn/const/struct 可用；liba 公开 fn 内部调用 liba internal helper/const/type（同包允许）；`use liba::liba_pub` 可用；`--run` 退出 0；
5. **transitive**：app → liba → libb：app 用 libb 公开 OK；app 用 libb internal → 报错；liba 用 libb internal → 报错（span 在 liba.mans）；
6. **泛型 internal 负例**：app 调 liba `#[internal] fn liba_gen<T>(x: T) -> T` / 用 `#[internal] struct LibAGen<T>` → `E-ITEM-INTERNAL`；
7. **`lanc build` 端到端**：app 依赖 liba（公开 API）构建成功并运行；改成用 liba internal → `lanc build` 退出 1 + `E-ITEM-INTERNAL`；
8. **无 manifest 回归**：同目录 `.mans` 的 `#[internal]` 仍可用（旧行为不误报）；
9. **显式拒绝**：`#[internal] trait` / `#[internal] impl` / impl 方法 `#[internal]` → `E-ATTR-UNSUPPORTED`；
10. **l-hir 单测**：`PackageCtx` 下同包/跨包 `E-ITEM-INTERNAL`（fn/const/static/type/use），空上下文不报错；既有 `internal_*` 测试保持。

## 5. 风险 / 回归注意

- `lanc build` / `lanc --check` 现在会读入口包 `mans.toml` 与依赖 manifest：坏 manifest 从“忽略”变“编译失败”（显式错误，不静默）；需回归 `lanc_pkg_lock_verify_*`、BOM manifest、`lanc new`/`lanc build`、`mans_lib` 测试。
- 仓库根有 `mans.toml`（`package.name = "man-lang"`，无 deps）：编译仓库内示例/测试文件会进入包模式，但所有文件同属包 0 → 行为不变。
- 依赖包 `.mans` 加载按 `dep/src`（若存在）否则 `dep` 根；若依赖包两处都有库，只取 `src`（v1 规则，文档写明）。
- 包错误与既有 `E-PKG-*` 码复用（不新增诊断码）；`E-ITEM-INTERNAL` 已在 `codes` 注册（码表/诊断数不变）。
- 不改 `emit.rs`/codegen/MIR/borrow；不改 `dap.rs`、`std/**`、`docs/manual/**`、`ty.rs`（fixer ISS-07 复核中）。
- **不称 clean、不关 GL/Gate/IR、不关 GAP-07/GAP-05**；不跑全量门/探针/性能/CI 等待。

## 6. S3/S4 落点（2027-01-01）

- **S3（`3cedef04f`）**：`crates/lanc/tests/package_visibility.rs` 6→14 tests：
  - `transitive_dependencies_load_and_run`（`app → liba → libb`；app 直接调 libb 公开 API + liba 公开函数调 libb 公开函数，运行期正确）；
  - `transitive_internal_used_from_app_is_rejected`（app 用孙依赖 libb 的 `#[internal]` → `E-ITEM-INTERNAL`，属包 libb/引用包 app）；
  - `transitive_internal_used_from_intermediate_package_is_rejected`（liba 用 libb internal → `E-ITEM-INTERNAL`，引用包 liba，span 在 `liba.mans`）；
  - `generic_internal_items_are_usable_within_package` / `generic_internal_items_are_rejected_cross_package`（`#[internal] fn liba_gen<T>` / `#[internal] struct LibAGen<T>`：同包可用；跨包 `liba_gen::<i64>` / `LibAGen::<i64>` → `E-ITEM-INTERNAL`）；
  - `lanc_build_enforces_package_visibility`（公开 API → `lanc build` 成功、`target/app*` 运行 exit 0；改用 internal → `lanc build` exit 1 + `E-ITEM-INTERNAL`）；
  - `no_manifest_legacy_mans_internal_is_still_usable`（无 manifest 旧 `.mans` 拼接：`#[internal]` 同包可用、不误报）；
  - `public_api_with_internal_helpers_is_usable_via_use`（`use liba::liba_pub` 正例 + 公开函数内部用本包 internal helper/const，运行期正确）。
  - **代码修正**：`crates/l-hir/src/resolve.rs::check_internal` 对单态化实例名（`liba_gen$i64` / `LibAGen$i64`）按 `$` 前源码项名回查 `#[internal]` 记录，诊断点源码名（不再把 mangling 暴露给用户）。此前泛型跨包负例能报 `E-ITEM-INTERNAL`，但文案显示 `liba_gen$i64`——S3 发现并修。
- **S4**：`设计文档/07` §3.1.2（包感知 `load_libraries` 表项）、§3.2.1（`#[internal]` 现状）、§3.2.2（v1 规则/强制范围/边界）、§3.4.4（跨包编译/跨包可见性现状）；`设计文档/22` GAP-05/GAP-07 现状补 GL-04e v1（**仍 OPEN，不关闭**）。
- 不称 clean、不关 GL/Gate/IR/GAP；无新 IR/P0；未跑全量门/探针/性能。
