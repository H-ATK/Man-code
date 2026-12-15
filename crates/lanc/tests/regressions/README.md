# 失败最小化回归归档（GAP-25）

本目录保存历史 P0 / 安全 / 错编译缺陷的**最小化、可独立运行**的 `.man` 复现文件，作为
“失败最小化归档”的仓库内落点。它们不是规范示例；完整 IR 级探针仍保留在
`crates/lanc/tests/miscompile_probes.rs`。

所有文件由 `miscompile_probes.rs::minimized_regression_archive_stays_fixed` 常驻执行
（`check.cmd` 每次运行）：运行级用例在 `-O0`/`-O2` 两档都检查退出码或 stdout，
拒绝级用例检查 `--check` 失败且含预期诊断码。缺文件会直接失败。

| 文件 | 历史缺陷 | 期望（`-O0`/`-O2`） |
|---|---|---|
| `p0_23_sub_overflow.man` | P0-23 减法溢出误 panic；P0-26 乘法值 | 运行退出 0（5-6=-1、6-5=1、7*6=42） |
| `p0_26_overflow_traps.man` | P0-26 运行期有符号溢出 | panic → exit(9)，不得回绕 |
| `p0_11_short_circuit.man` | P0-11 `&&`/`||` 短路 | 运行退出 0（右侧只求值 2 次） |
| `p0_14_array_bounds_place.man` | P0-14 + 第 161 轮 place 路径越界漏检 | panic → exit(9) |
| `p0_20_struct_as_i64.man` | P0-20 `as` 白名单 | `--check` 失败，`E-CAST-INVALID` |
| `p0_21_cap_copy.man` | P0-21 `Cap` 可复制 | `--check` 失败，`E-CAP-COPY` |
| `p0_163_method_args.man` | 第 163 轮 `&self` + 额外参数类型错位 | 运行退出 0（`3 + 4 = 7`） |
| `p0_163_bool_interpolation.man` | 第 163 轮 bool 变量插值（i8/i1） | 运行 stdout `true false` |
| `p0_164_float_width_cast.man` | 第 164 轮 f32↔f64 非法 `bitcast` | 运行退出 0 |
| `p0_164_duplicate_struct_field.man` | 第 164 轮重复结构体字段 | `--check` 失败，`E-RESOLVE-DUPLICATE` |

约定：

- 文件最小化；每例只覆盖一个历史缺陷或一组直接相关断言。
- Man 行注释是 `//`（`#` 是属性开头）；本目录注释保持 ASCII，避免编码问题。
- 新增回归文件时同步更新本表与 `miscompile_probes.rs` 的归档表；不要只把用例留在历史记录里。
- 归档仍不是 GAP-25 关闭的全部：机器可读文法/唯一判定规则、CI 实跑、Linux 宿主产物、真机运行等仍缺。
