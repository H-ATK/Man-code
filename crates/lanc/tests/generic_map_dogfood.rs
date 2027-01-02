//! GL-04b：用户泛型 `Map<K,V>` 容器 dogfood（`Vec<Pair<K,V>>` 存储、多组 K/V 实例化）。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-generic-map-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-generic-map-{}", std::process::id()))
        .join(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-generic-map-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    home
}

fn run_env(home: &std::path::Path, args: &[&str]) -> (Option<i32>, String, String) {
    let out = Command::new(lanc())
        .args(args)
        .env("MAN_HOME", home)
        .output()
        .expect("跑 lanc");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

fn prog(parts: &[&str], main_body: &str) -> String {
    format!(
        "{HDR}{}\nfn main() i64 {{\n{main_body}\n}}\n",
        parts.join("\n")
    )
}

#[test]
fn generic_map_container_dogfood_runs() {
    prepare("map_dogfood");
    let home = target_home("map_dogfood");
    let text = prog(
        &[r#"struct Pair<K, V> {
    k: K,
    v: V,
}
struct Map<K, V> {
    entries: Vec<Pair<K, V>>,
}
impl<K, V> Map<K, V> {
    fn empty() Map<K, V> {
        let entries: Vec<Pair<K, V>> = vec_new()
        return Map(entries)
    }
    fn put(&mut self, k: K, v: V) {
        vec_push(self.entries, Pair(k, v))
    }
    fn count(&self) usize {
        return vec_len(self.entries)
    }
    fn key_at(&self, i: usize) K {
        let p: &Pair<K, V> = &self.entries[i]
        return p.k
    }
    fn value_at(&self, i: usize) V {
        let p: &Pair<K, V> = &self.entries[i]
        return p.v
    }
}
fn count_of<K, V>(m: &Map<K, V>) usize {
    return m.count()
}
fn first_value<K, V>(m: &Map<K, V>) V {
    return m.value_at(0usize)
}"#],
        r#"    let mut m: Map<i64, i64> = Map::<i64, i64>::empty()
    m.put(1i64, 10i64)
    m.put(2i64, 20i64)
    if count_of(&m) != 2usize { return 1i64 }
    let k: i64 = m.key_at(0usize)
    if k != 1i64 { return 2i64 }
    let v: i64 = first_value(&m)
    if v != 10i64 { return 3i64 }
    let mut m2: Map<u8, bool> = Map::<u8, bool>::empty()
    m2.put(7u8, true)
    m2.put(8u8, false)
    if m2.count() != 2usize { return 4i64 }
    let k2: u8 = m2.key_at(1usize)
    if k2 != 8u8 { return 5i64 }
    let v2: bool = m2.value_at(1usize)
    if v2 != false { return 6i64 }
    return 0i64"#,
    );
    let src = source("map_dogfood", "generic_map_dogfood.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &["--run", sp]);
    assert_eq!(
        c,
        Some(0),
        "泛型 Map<K,V> 容器 dogfood 应 exit 0：{out}{err}"
    );
    let (c, mir, err) = run_env(&home, &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    for inst in ["Map$i64$i64", "Map$u8$bool", "Pair$i64$i64", "Pair$u8$bool"] {
        assert!(
            mir.contains(inst),
            "MIR 应含泛型 Map 容器实例 {inst}：\n{mir}"
        );
    }
}
