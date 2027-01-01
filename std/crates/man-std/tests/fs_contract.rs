//! G8-1 文件/目录最小 API 定向测试（24 章 T-24-HS-01 一部分）。

mod support;

use std::ffi::OsString;

use man_std::fs::{self, OpenMode};
use man_std::io::ErrorKind;
use man_std::path::Path;
use support::TempDir;

fn write_all_in_chunks(file: &mut fs::File, mut bytes: &[u8]) {
    while !bytes.is_empty() {
        let n = file.write(bytes).unwrap();
        assert!(n > 0 && n <= bytes.len());
        bytes = &bytes[n..];
    }
}

#[test]
fn fs_read_write_roundtrip() {
    let tmp = TempDir::new("fs-roundtrip");
    let file = tmp.file("roundtrip.bin");
    let mut data: Vec<u8> = (0..=255u8).collect();
    data.extend_from_slice("Man std 世界".as_bytes());

    fs::write(&file, &data).unwrap();
    assert_eq!(fs::read(&file).unwrap(), data);
    let md = fs::metadata(&file).unwrap();
    assert_eq!(md.len(), data.len() as u64);
    assert!(!md.is_dir());
    assert!(!md.is_symlink());
    let dir_md = fs::metadata(&tmp.man_path()).unwrap();
    assert!(dir_md.is_dir());
    assert!(!dir_md.is_symlink());

    // File::read：短读合法，循环到 Ok(0)=EOF 后拼回完整内容。
    let mut f = fs::open(&file, OpenMode::Read).unwrap();
    let mut got = Vec::new();
    let mut buf = [0u8; 17];
    loop {
        let n = f.read(&mut buf).unwrap();
        if n == 0 {
            break;
        }
        assert!(n <= buf.len());
        got.extend_from_slice(&buf[..n]);
    }
    assert_eq!(got, data);
    drop(f);

    // Write 创建/截断；write_all；File::write 短写循环；Append 追加。
    let text = tmp.file("text.txt");
    let mut w = fs::open(&text, OpenMode::Write).unwrap();
    w.write_all(b"abc").unwrap();
    write_all_in_chunks(&mut w, b"def");
    drop(w);
    assert_eq!(fs::read(&text).unwrap(), b"abcdef");

    let mut a = fs::open(&text, OpenMode::Append).unwrap();
    a.write_all(b"!").unwrap();
    drop(a);
    assert_eq!(fs::read(&text).unwrap(), b"abcdef!");

    let mut w2 = fs::open(&text, OpenMode::Write).unwrap();
    w2.write_all(b"new").unwrap();
    drop(w2);
    assert_eq!(fs::read(&text).unwrap(), b"new");

    // ReadWrite：不截断，从头读写；写 "XY" 覆盖前两字节。
    let mut rw = fs::open(&text, OpenMode::ReadWrite).unwrap();
    rw.write_all(b"XY").unwrap();
    drop(rw);
    assert_eq!(fs::read(&text).unwrap(), b"XYw");

    // read_dir：列出条目；DirEntry::path 与构造路径一致。
    let mut names: Vec<String> = fs::read_dir(&tmp.man_path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert!(
        names.contains(&"roundtrip.bin".to_string()),
        "names={names:?}"
    );
    assert!(names.contains(&"text.txt".to_string()), "names={names:?}");
    let entry = fs::read_dir(&tmp.man_path())
        .unwrap()
        .map(|entry| entry.unwrap())
        .find(|entry| entry.file_name().to_string_lossy() == "text.txt")
        .expect("text.txt entry");
    assert_eq!(
        entry.path().to_str().unwrap(),
        text.to_str().unwrap(),
        "DirEntry::path must match the constructed path"
    );

    fs::remove(&file).unwrap();
    assert!(fs::read(&file).is_err());
}

#[test]
fn fs_invalid_path_is_err_not_ub() {
    // 空路径：所有入口统一 InvalidInput（有定义错误，不是 panic/UB）。
    let empty = Path::from_os_string(OsString::from(""));
    assert_eq!(
        fs::read(&empty).unwrap_err().kind(),
        ErrorKind::InvalidInput
    );
    assert_eq!(
        fs::write(&empty, b"x").unwrap_err().kind(),
        ErrorKind::InvalidInput
    );
    assert_eq!(
        fs::open(&empty, OpenMode::Read)
            .expect_err("must fail")
            .kind(),
        ErrorKind::InvalidInput
    );
    assert_eq!(
        fs::metadata(&empty).unwrap_err().kind(),
        ErrorKind::InvalidInput
    );
    assert_eq!(
        fs::remove(&empty).unwrap_err().kind(),
        ErrorKind::InvalidInput
    );
    assert_eq!(
        fs::read_dir(&empty).expect_err("must fail").kind(),
        ErrorKind::InvalidInput
    );

    // 构造器与 OS 边界都拒绝 NUL；跳过校验的 Path 也不会把 NUL 传给 OS。
    assert_eq!(Path::new("").unwrap_err().kind(), ErrorKind::InvalidInput);
    assert_eq!(
        Path::new("bad\0name").unwrap_err().kind(),
        ErrorKind::InvalidInput
    );
    let nul = Path::from_os_string(OsString::from("bad\0name"));
    assert_eq!(fs::read(&nul).unwrap_err().kind(), ErrorKind::InvalidInput);
    assert_eq!(
        fs::write(&nul, b"x").unwrap_err().kind(),
        ErrorKind::InvalidInput
    );
    assert_eq!(
        fs::open(&nul, OpenMode::Write)
            .expect_err("must fail")
            .kind(),
        ErrorKind::InvalidInput
    );

    // 不存在路径 → 有定义 NotFound（保留 OS 原始错误码）；目录当文件读 → Err 而不是成功/UB。
    let tmp = TempDir::new("fs-invalid");
    let missing = tmp.file("missing-file");
    let err = fs::read(&missing).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::NotFound);
    assert_ne!(err.code(), 0, "OS-backed errors keep the raw OS code");
    assert_eq!(
        fs::open(&missing, OpenMode::Read)
            .expect_err("must fail")
            .kind(),
        ErrorKind::NotFound
    );
    assert!(
        fs::read(&tmp.man_path()).is_err(),
        "reading a directory must be an error, not success"
    );
}

#[test]
fn file_short_write_not_silent_success() {
    let tmp = TempDir::new("fs-short");
    let path = tmp.file("big.bin");
    let payload: Vec<u8> = (0..(128 * 1024u32)).map(|i| (i % 251) as u8).collect();

    // File::write 返回实写字节数；短写由调用方循环补齐，不能被当成全部成功。
    let mut f = fs::open(&path, OpenMode::Write).unwrap();
    let mut written = 0usize;
    while written < payload.len() {
        let n = f.write(&payload[written..]).unwrap();
        assert!(
            n > 0,
            "write must report progress or Err; zero progress is never silent success"
        );
        assert!(n <= payload.len() - written);
        written += n;
    }
    drop(f);
    assert_eq!(fs::read(&path).unwrap(), payload);

    // 只读句柄上的写入必须 Err（不是 Ok(0) 被当成成功），原文件不被破坏。
    let mut ro = fs::open(&path, OpenMode::Read).unwrap();
    assert!(ro.write(b"x").is_err());
    assert!(ro.write_all(b"x").is_err());
    drop(ro);
    assert_eq!(fs::read(&path).unwrap(), payload);

    // 短写循环 + 零进展负例在 `man_std::io` 单元测试
    // （write_all_loops_on_short_writes_and_retries_interrupted / write_all_rejects_zero_progress）。
}
