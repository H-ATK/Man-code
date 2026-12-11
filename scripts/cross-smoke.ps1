# Cross-target smoke test (L7d).
#
# Stages per target:
#   1. `lanc --target T --emit-ir` then `clang -target T -c` -> object;
#      verify the ELF machine with `llvm-readobj`.
#   2. `lanc --target T --freestanding --kernel-only` -> freestanding ELF;
#      verify the ELF machine.
#   3. `#[entry]` stub compile/link.
#   4. QEMU boot (aarch64/riscv32/riscv64) and check one UART byte.
#
# Exit code: 0 if every executed stage passed (blocks/skips allowed),
# 1 if a stage that should work failed.
#
# This file is intentionally ASCII-only: Windows PowerShell 5.1 reads
# BOM-less scripts as ANSI, and non-ASCII text breaks parsing.

param(
    [string[]]$Targets = @("aarch64-unknown-none", "riscv32-unknown-none-elf", "riscv64-unknown-none-elf")
)

$ErrorActionPreference = "Continue"
$root = Split-Path -Parent $PSScriptRoot
$lanc = Join-Path $root "target\debug\lanc.exe"
$src = Join-Path $root "tests\fixtures\cross_min.man"

if (-not (Test-Path $lanc)) {
    Write-Host "[FAIL] $lanc not found; run: cargo build -p lanc"
    exit 1
}

function Find-Tool([string]$name) {
    $cmd = Get-Command $name -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    $llvm = Join-Path $env:USERPROFILE "llvm\bin\$name.exe"
    if (Test-Path $llvm) { return $llvm }
    return $null
}

$clang = Find-Tool "clang"
$readobj = Find-Tool "llvm-readobj"
if (-not $clang) { Write-Host "[SKIP] clang not found"; exit 0 }
if (-not $readobj) { Write-Host "[SKIP] llvm-readobj not found"; exit 0 }

$work = Join-Path $env:TEMP "man-cross-smoke-$PID"
New-Item -ItemType Directory -Force -Path $work | Out-Null
$failed = 0

foreach ($target in $Targets) {
    Write-Host ""
    Write-Host "=== $target ==="
    $safe = $target -replace '[^A-Za-z0-9_.-]', '_'
    $ll = Join-Path $work "$safe.ll"
    $obj = Join-Path $work "$safe.o"
    $elf = Join-Path $work "$safe.elf"

    # Stage 1: cross IR -> object
    & $lanc --target $target --emit-ir $src 2>$null | Set-Content -Path $ll -Encoding ASCII
    if ($LASTEXITCODE -ne 0) {
        Write-Host "[FAIL] lanc --emit-ir ($target)"
        $failed++
        continue
    }
    & $clang -target $target -c $ll -o $obj 2>$null
    if ($LASTEXITCODE -ne 0 -or -not (Test-Path $obj)) {
        Write-Host "[FAIL] clang -target $target -c"
        $failed++
        continue
    }
    $hdr = & $readobj --file-headers $obj 2>$null | Out-String
    $want = if ($target.StartsWith("aarch64")) { "EM_AARCH64" } elseif ($target.StartsWith("riscv")) { "EM_RISCV" } else { "" }
    if ($want -ne "" -and -not $hdr.Contains($want)) {
        Write-Host "[FAIL] object machine (want $want)"
        $failed++
    } else {
        Write-Host "[PASS] codegen: object machine $want"
    }

    # Stage 2: freestanding link
    & $lanc --target $target --freestanding --kernel-only -o $elf $src 2>$null
    if ($LASTEXITCODE -ne 0 -or -not (Test-Path $elf)) {
        Write-Host "[FAIL] freestanding link ($target)"
        $failed++
    } else {
        $ehdr = & $readobj --file-headers $elf 2>$null | Out-String
        if ($want -ne "" -and -not $ehdr.Contains($want)) {
            Write-Host "[FAIL] ELF machine (want $want)"
            $failed++
        } else {
            Write-Host "[PASS] freestanding ELF: $want"
        }
    }

    # Stage 3: entry stub compile/link (boot itself still needs QEMU/target)
    $entrySrc = Join-Path $root "tests\fixtures\cross_entry.man"
    $entryElf = Join-Path $work "$safe-entry.elf"
    & $lanc --target $target --freestanding --kernel-only -o $entryElf $entrySrc 2>$null
    if ($LASTEXITCODE -ne 0 -or -not (Test-Path $entryElf)) {
        Write-Host "[FAIL] entry stub compile/link ($target)"
        $failed++
    } else {
        $nhdr = & $readobj --file-headers $entryElf 2>$null | Out-String
        if ($want -ne "" -and -not $nhdr.Contains($want)) {
            Write-Host "[FAIL] entry ELF machine (want $want)"
            $failed++
        } else {
            Write-Host "[PASS] entry stub compiles/links: $want (boot checked in stage 4)"
        }
    }

    # Stage 4: QEMU boot (write one byte to PL011 / NS16550 UART)
    $qemuName = $null
    $base = ""
    $uart = ""
    $bootChar = 0
    $machineArgs = @()
    if ($target.StartsWith("aarch64")) {
        $qemuName = "qemu-system-aarch64"
        $base = "0x40000000"
        $uart = "0x09000000"
        $bootChar = 0x41
        $machineArgs = @("-machine", "virt", "-cpu", "cortex-a57")
    } elseif ($target.StartsWith("riscv32")) {
        $qemuName = "qemu-system-riscv32"
        $base = "0x80000000"
        $uart = "0x10000000"
        $bootChar = 0x53
        $machineArgs = @("-machine", "virt", "-bios", "none")
    } elseif ($target.StartsWith("riscv64")) {
        $qemuName = "qemu-system-riscv64"
        $base = "0x80000000"
        $uart = "0x10000000"
        $bootChar = 0x52
        $machineArgs = @("-machine", "virt", "-bios", "none")
    }

    $qemu = $null
    if ($qemuName) {
        $qemu = Find-Tool $qemuName
        if (-not $qemu) {
            $candidate = Join-Path "C:\Program Files\qemu" "$qemuName.exe"
            if (Test-Path $candidate) { $qemu = $candidate }
        }
    }
    if (-not $qemu) {
        Write-Host "[SKIP] QEMU boot: $qemuName not found"
    } else {
        $bootSrc = Join-Path $work "$safe-boot.man"
        $bootElf = Join-Path $work "$safe-boot.elf"
        @"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

#[entry]
fn _start() ! {
    let addr: usize = $uart
    let p: *mut u32 = addr as *mut u32
    unsafe { *p = $bootChar }
    loop { }
}
"@ | Set-Content -Path $bootSrc -Encoding ASCII
        & $lanc --target $target --freestanding --kernel-only --image-base $base -o $bootElf $bootSrc 2>$null
        if ($LASTEXITCODE -ne 0 -or -not (Test-Path $bootElf)) {
            Write-Host "[FAIL] boot kernel compile ($target)"
            $failed++
        } else {
            $outFile = Join-Path $work "$safe-boot.out"
            $errFile = Join-Path $work "$safe-boot.err"
            $qemuArgs = $machineArgs + @("-nographic", "-monitor", "none", "-serial", "stdio", "-kernel", $bootElf)
            $proc = Start-Process -FilePath $qemu -ArgumentList $qemuArgs `
                -RedirectStandardOutput $outFile -RedirectStandardError $errFile `
                -PassThru -WindowStyle Hidden
            Start-Sleep -Seconds 2
            if (-not $proc.HasExited) { Stop-Process -Id $proc.Id -Force }
            $text = ""
            if (Test-Path $outFile) { $text = Get-Content $outFile -Raw }
            if ($text -and $text.Contains([char]$bootChar)) {
                Write-Host "[PASS] QEMU boot: UART output $([char]$bootChar)"
            } else {
                $err = ""
                if (Test-Path $errFile) { $err = Get-Content $errFile -Raw }
                Write-Host "[FAIL] QEMU boot: no $([char]$bootChar) (stdout='$text' stderr='$err')"
                $failed++
            }
        }
    }
}

Write-Host ""
if ($failed -eq 0) {
    Write-Host "[OK] cross smoke finished (blocks/skips are reported above)"
    exit 0
}
Write-Host "[FAIL] $failed stage(s) failed"
exit 1
