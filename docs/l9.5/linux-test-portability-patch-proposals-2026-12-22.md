# Linux full v1 适配点：精确补丁建议（A-02..A-06；交主线实施；2026-12-22 晚）

> 角色：并行 AI-2 `verify-release`（task-7 恢复后）。**仅建议，未改测试/核心/CI**；由主线（测试属主线范围）实施，Lead 评审。
> 行号快照：HEAD `d965d547`（2026-12-22 17:2x；`crates/lanc/tests` 自 `e45db80a` 未变，`git log e45db80a..HEAD -- crates/lanc/tests crates/lanc/src` 为空；若主线改动后行号漂移，按函数名/上下文定位）。
> 依据：`linux-test-portability-spike-2026-12-22.md` §3（A-01..A-14）、`linux-test-portability-handoff-2026-12-22.md`、`ci-linux-full-job-draft-2026-12-22.yml`。
> 原则：**不改变 Windows 行为/覆盖**；Linux 分支仅取 host 产物名/路径/门控；不弱化断言（PE/UEFI 测试 Windows gate 继续覆盖；Linux 以 ELF/freestanding 覆盖 + 可接受 expected skip）。

## 0. 总览

| ID | 文件:行（快照） | 类型 | 建议 | Windows 行为变化 | 风险/备注 |
|---|---|---|---|---|---|
| A-02 | `crates/lanc/tests/cli.rs:1896-1908` | 适配（host 产物名） | **必做**（v1） | 无（`cfg!(windows)` 仍 `demo.exe`） | 低 |
| A-03 | `crates/lanc/tests/checks.rs:1676-1679` | 适配（host 产物名） | **必做**（v1） | 无 | 低 |
| A-04 | `crates/lanc/tests/checks.rs:3768-3801` | 门控/适配（PE） | **建议 v1**：`#[cfg(windows)]`；可选 Linux 宿主 ELF 变体（Phase 2） | 无 | 低；会少 1 个 Linux 测试（PE 语义由 Windows 覆盖） |
| A-05 | `crates/lanc/tests/checks.rs:6792-6858` | 工具（lld-link） | 无代码改动必需；preflight 检查/记录 `lld-link`；缺则 expected skip | 无 | 低（LLVM 23.1.7 tar 是否含 `lld-link` 待首跑确认） |
| A-06 | `crates/lanc/tests/checks.rs:6876-6881, 6931-6941` + helper | 路径/门控（OVMF） | **建议 v1**：`find_ovmf()` 探测 env + Linux/Windows 常见路径；`-drive` 用探测到的 `ovmf` path | 无（Windows 候选路径相同） | 中（OVMF 文件名因发行版而异；找不到→expected skip） |

> 其余 A 项：A-01（dap 已 `#![cfg(windows)]`；保持）、A-07（`-g` 非 Windows 已跳过；保持）、A-08/A-10/A-11/A-12（首跑验证，见 §3；先不改）、A-09/A-13（已门控/ignored；保持）、A-14（preflight+skip audit，已交脚本草案）。

## 1. A-02：`crates/lanc/tests/cli.rs:1896-1908`（`lanc new`→`build` 产物名）

现状（截取）：
```rust
    // ② 项目内 lanc build：产出 demo/target/demo.exe。
    let (c2, o2, e2) = run(&proj, &["build"]);
    assert_eq!(
        c2,
        Some(0),
        "`lanc build`（项目内）应 exit 0：out={o2} err={e2}"
    );
    let exe = proj.join("target").join("demo.exe");
    assert!(exe.is_file(), "应产出 demo/target/demo.exe：out={o2}");
    assert!(
        o2.contains("已构建") && o2.contains("demo.exe"),
        "build 输出应说明已构建到 demo.exe：{o2}"
    );
```

替换为（与原 `build_compiles_the_package_into_target` `checks.rs:1311-1316` 的 host 产物名写法一致）：
```rust
    // ② 项目内 lanc build：产出 demo/target/demo（Windows 为 demo.exe；与 build.rs artifact_extension 一致）。
    let artifact = if cfg!(windows) { "demo.exe" } else { "demo" };
    let (c2, o2, e2) = run(&proj, &["build"]);
    assert_eq!(
        c2,
        Some(0),
        "`lanc build`（项目内）应 exit 0：out={o2} err={e2}"
    );
    let exe = proj.join("target").join(artifact);
    assert!(exe.is_file(), "应产出 demo/target/{artifact}：out={o2}");
    assert!(
        o2.contains("已构建") && o2.contains(artifact),
        "build 输出应说明已构建到 {artifact}：{o2}"
    );
```
依据：`crates/lanc/src/build.rs:194-245` 打印 `已构建 \`{name}\` → {out.display()}`；`artifact_extension()`（L45-52）host 后缀：Windows `.exe`，Linux 无扩展名。

## 2. A-03：`crates/lanc/tests/checks.rs:1676-1679`（BOM 测试 `target/demo.exe`）

现状：
```rust
    assert!(
        proj.join("target/demo.exe").is_file(),
        "应产出 target/demo.exe"
    );
```

替换为：
```rust
    let artifact = if cfg!(windows) { "target/demo.exe" } else { "target/demo" };
    assert!(
        proj.join(artifact).is_file(),
        "应产出 {artifact}"
    );
```
（该测试只断言文件存在；无输出文本断言，无需其它改动。）

## 3. A-04：`crates/lanc/tests/checks.rs:3768-3801`（`link_section_survives_host_pe`）

背景：该测试在**宿主产物**上断言 `.mydata` section；Windows 宿主是 PE，Linux 宿主是 ELF；同文件 L3805 `link_section_survives_freestanding_elf` 已覆盖 freestanding ELF 的 section（Windows/Linux 都跑）。

**方案 A（v1 最小、推荐）**：给测试加 `#[cfg(windows)]`（保留 PE 语义覆盖，Linux 不跑该测试；无断言弱化）：
```rust
/// 宿主 PE 也要保留自定义 section（否则 `#[link_section]` 只停在 IR）。
#[cfg(windows)]
#[test]
fn link_section_survives_host_pe() {
    ...
}
```
（`checks.rs:14286, 14534` 已有 `#[cfg(windows)]` 测试先例；Linux 上该测试不编译，`skip audit` 中它不算 skip。）

**方案 B（Phase 2，可选）**：改名为 host 产物通用测试，Linux 也断言 ELF section（需首跑确认 `llvm-readobj --sections` 在 ELF 上输出 `.mydata`）：
```rust
#[test]
fn link_section_survives_host_artifact() {
    let Some(readobj) = find_tool("llvm-readobj") else { eprintln!("跳过：没有 llvm-readobj"); return; };
    let src = source("link_section_host.man",
        "#[link_section(\".mydata\")]\nstatic mut X: i64 = 7i64\n\nfn main() i64 {\n    unsafe { return *X }\n}\n");
    let (name, kind) = if cfg!(windows) { ("link_section_host_pe.exe", "PE") } else { ("link_section_host_elf", "ELF") };
    let exe = dir().join(name);
    let out = Command::new(lanc()).args(["-O2", "-o"]).arg(&exe).arg(&src).output().expect("跑 lanc -o");
    assert!(out.status.success(), "宿主 {kind} 链接失败：{}", String::from_utf8_lossy(&out.stderr));
    let sec = Command::new(readobj).arg("--sections").arg(&exe).output().expect("跑 llvm-readobj");
    let text = String::from_utf8_lossy(&sec.stdout);
    assert!(text.contains(".mydata"), "宿主 {kind} 里没有 .mydata section：\n{text}");
}
```
> v1 建议 A；若主线选 B，需在 Linux 首跑验证；Windows 上 `kind=PE`/产物名与旧逻辑一致（`link_section_pe.exe` 名称变化无外部依赖）。

## 4. A-05：`crates/lanc/tests/checks.rs:6792-6858`（`tier2_uefi_pe_link`）

- 现状：`find_tool("clang")`/`find_tool("lld-link")`/`find_tool("llvm-readobj")` 缺则 `eprintln!("跳过：没有 …"); return;`；用 `clang -target x86_64-unknown-uefi -c` + `lld-link /entry:main /subsystem:efi_application /nodefaultlib /out:...` + `llvm-readobj --file-headers` 断言 `Magic: 0x20B`。
- **无需代码改动**（Linux 工具齐全即跑）：要求 `clang`、`lld-link`、`llvm-readobj` 在 PATH/`MAN_LLVM/bin`。
- 首跑待确认：**LLVM 23.1.7 Linux tar.xz 是否含 `bin/lld-link`**（release.yml 只断言 clang/ld.lld/llvm-as/llvm-objcopy/llvm-dwarfdump；未断言 lld-link）。若不含：把 `lld-link` 视为 expected skip（preflight 已 warn）；或从同版 LLVM 另取 `lld-link`（不阻塞 v1）。
- 不弱化：Windows 上现有覆盖不变。

## 5. A-06：`crates/lanc/tests/checks.rs:6876-6881, 6931-6941`（OVMF 真启动）

现状（L6876-6881）：
```rust
    let ovmf = PathBuf::from(r"C:\Program Files\qemu\share\edk2-x86_64-code.fd");
    let vars_src = PathBuf::from(r"C:\Program Files\qemu\share\edk2-i386-vars.fd");
    if !ovmf.is_file() || !vars_src.is_file() {
        eprintln!("跳过：没有 OVMF 固件");
        return;
    }
```
且 L6931-6941 的 `-drive` **硬编码**了 Windows code 路径：
```rust
    cmd.args([
        "-machine",
        "q35",
        "-m",
        "256",
        "-drive",
        "if=pflash,format=raw,readonly=on,file=C:\\Program Files\\qemu\\share\\edk2-x86_64-code.fd",
        "-drive",
    ])
    .arg(format!("if=pflash,format=raw,file={}", vars.display()))
```

建议改动（三处）：

1）在 `fn qemu()` 附近（`checks.rs:85-87` 之后）新增 helper（env 名与 `scripts/linux-verify-preflight.sh` 一致）：
```rust
/// 找 OVMF（code/vars）：env `MAN_OVMF_CODE`/`MAN_OVMF_VARS` → Windows QEMU share → Linux 常见路径。
fn find_ovmf() -> Option<(PathBuf, PathBuf)> {
    if let (Ok(c), Ok(v)) = (std::env::var("MAN_OVMF_CODE"), std::env::var("MAN_OVMF_VARS")) {
        let (c, v) = (PathBuf::from(c), PathBuf::from(v));
        if c.is_file() && v.is_file() {
            return Some((c, v));
        }
    }
    let pairs = [
        (
            r"C:\Program Files\qemu\share\edk2-x86_64-code.fd",
            r"C:\Program Files\qemu\share\edk2-i386-vars.fd",
        ),
        ("/usr/share/OVMF/OVMF_CODE_4M.fd", "/usr/share/OVMF/OVMF_VARS_4M.fd"),
        ("/usr/share/OVMF/OVMF_CODE.fd", "/usr/share/OVMF/OVMF_VARS.fd"),
        ("/usr/share/qemu/edk2-x86_64-code.fd", "/usr/share/qemu/edk2-i386-vars.fd"),
        ("/usr/share/edk2/x64/OVMF_CODE.4m.fd", "/usr/share/edk2/x64/OVMF_VARS.4m.fd"),
    ];
    for (c, v) in pairs {
        let (c, v) = (PathBuf::from(c), PathBuf::from(v));
        if c.is_file() && v.is_file() {
            return Some((c, v));
        }
    }
    None
}
```
2）L6876-6881 替换为：
```rust
    let Some((ovmf, vars_src)) = find_ovmf() else {
        eprintln!("跳过：没有 OVMF 固件（可安装 ovmf / 设 MAN_OVMF_CODE+MAN_OVMF_VARS）");
        return;
    };
```
3）L6931-6941 替换为（`ovmf` 用探测路径；`vars` 不变）：
```rust
    cmd.args(["-machine", "q35", "-m", "256", "-drive"])
        .arg(format!(
            "if=pflash,format=raw,readonly=on,file={}",
            ovmf.display()
        ))
        .arg("-drive")
        .arg(format!("if=pflash,format=raw,file={}", vars.display()))
```
- Windows 行为：`find_ovmf()` 首选同一 `C:\Program Files\qemu\share\...` 路径；`ovmf.display()` 与原硬编码字符串一致（含空格；原测试在 Windows gate 已通过）→ 无行为变化。
- Linux：GHA 安装 `ovmf` 后，`preflight --github-env` 探测并导出 `MAN_OVMF_CODE/MAN_OVMF_VARS`；或 helper 直接命中 `/usr/share/OVMF/...`；找不到则 expected skip（不失败）。
- 若首跑发现 Ubuntu 的 OVMF 文件名不同：优先用 `MAN_OVMF_CODE/VARS`（preflight 的候选列表再加一行即可；不改测试逻辑）。

## 6. 首跑验证项（先不改，见 §3 的 A-08/A-10/A-11/A-12）

| 项 | 首跑要看的 | 若失败的建议（先看日志再定） |
|---|---|---|
| A-08 `conformance.rs:1482-1530, 1591-1660` | Linux 宿主/freestanding 两次构建是否同哈希 | 记录差异；必要时按平台分支（如 ELF 链接参数）；不要未跑先改 |
| A-10 `checks.rs:2036-2093, 13724-13728`；`cli.rs:1559,1671` | 以 `bin/lanc.exe` 名运行 ELF（预计可执行；D16 self-exe 排除） | 若失败：改为 host 名（`if cfg!(windows) { "bin/lanc.exe" } else { "bin/lanc" }`，同函数内替换 5–8 处） |
| A-11 `src/main.rs:1665-1668, 1683` | `-g`/freestanding/target32/UEFI/`--emit-asm` 在 Linux 的宿主链接路径 | 按失败项定位（`ld.lld` 参数/ELF 路径）；Windows gate 不退化 |
| A-12 `checks.rs:2275-2370` | `install_sh` 在 Linux 原生 `sh` 下 | 预期通过；失败看断言（路径/权限） |
| A-01/A-07/A-09/A-13 | 保持现状（已 cfg/跳过/ignored） | 不改 |

## 7. 建议实施顺序（主线）

1. 应用 A-02、A-03、A-04（3 处小改；Windows gate 行为不变；可在本机 Windows `cargo test -p lanc --test cli --test checks` 回归）。
2. 应用 A-06（helper + 2 处；Windows 无行为变化；Linux 需 GHA 首跑验证）。
3. 与 Lead/主线落 GHA job 草案（`ci-linux-full-job-draft-2026-12-22.yml`）→ 首跑 → 按实测修 A-05/A-08/A-10/A-11/A-12 与工具安装。
4. 首跑后把实际 skip/失败/工具版本/耗时回填到 `linux-test-portability-handoff-2026-12-22.md` 或主线台账；本线更新审计/覆盖差额。
5. 通过前不写 Linux full 通过；GAP-25 仍 PARTIAL；P0 不得 waiver。

## 8. 诚实边界

- 本文件为**静态建议**；**未应用、未在 Linux 运行**；行号/工具名/包名需主线在 GHA 首跑核对（尤其 `lld-link`、`ovmf` 包与文件名、`--nocapture` 日志大小、QEMU TCG 超时）。
- 未修改测试/核心/CI；不弱化 Windows 覆盖；不宣称 Linux full 已通过。
- 配套：`linux-test-portability-handoff-2026-12-22.md`（GHA 草案/preflight/skip audit/验收）、`linux-test-portability-spike-2026-12-22.md`、`ci-linux-full-job-draft-2026-12-22.yml`、`scripts/linux-verify-preflight.sh`、`scripts/linux-verify-skip-audit.sh`。
