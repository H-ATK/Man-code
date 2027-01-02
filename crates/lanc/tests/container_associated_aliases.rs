//! 2027-01-02 GL-11c/GL-08：`Vec` / `HashMap` 构造器路径别名。
//!
//! `Vec::new`/`Vec::with_capacity`/`Vec::try_with_capacity` 与
//! `HashMap::new`/`HashMap::with_capacity`/`HashMap::try_with_capacity`
//! 分别等价于对应 `vec_*` / `hashmap_*` 内建。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-container-aliases-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

fn run(tag: &str, body: &str, mode: &str) -> (Option<i32>, String, String) {
    let dir = prepare(tag);
    let p = dir.join("t.man");
    std::fs::write(&p, format!("{HDR}{body}")).expect("写源码");
    let home = std::env::temp_dir().join(format!("lanc-container-aliases-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    let out = Command::new(lanc())
        .args([mode, p.to_str().expect("utf8")])
        .env("MAN_HOME", &home)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

const BODY: &str = r#"
fn main() i64 {
    let v: Vec<i64> = Vec::new()
    if vec_len(v) != 0usize { return 1i64 }
    let mut w: Vec<i64> = Vec::with_capacity(8usize)
    if vec_capacity(w) < 8usize { return 2i64 }
    vec_push(w, 3i64)
    if vec_len(w) != 1usize { return 3i64 }
    let o: Option<Vec<i64>> = Vec::try_with_capacity(4usize)
    let ok: bool = match o {
        Option::Some(ts) => vec_capacity(ts) >= 4usize && vec_len(ts) == 0usize,
        Option::None => false,
    }
    if !ok { return 4i64 }
    let m: HashMap<i64, i64> = HashMap::new()
    if hashmap_len(m) != 0usize { return 5i64 }
    let mut h: HashMap<i64, i64> = HashMap::with_capacity(4usize)
    if hashmap_capacity(h) < 4usize { return 6i64 }
    hashmap_insert(h, 1i64, 2i64)
    if hashmap_get(h, 1i64) != 2i64 { return 7i64 }
    let ho: Option<HashMap<i64, i64>> = HashMap::try_with_capacity(4usize)
    let hok: bool = match ho {
        Option::Some(hm) => hashmap_capacity(hm) >= 4usize && hashmap_len(hm) == 0usize,
        Option::None => false,
    }
    if !hok { return 8i64 }
    return 0i64
}
"#;

#[test]
fn container_associated_aliases_run() {
    let (c, out, err) = run("run", BODY, "--run");
    assert_eq!(
        c,
        Some(0),
        "Vec/HashMap 构造器别名正例应 exit 0：{out}{err}"
    );
}
