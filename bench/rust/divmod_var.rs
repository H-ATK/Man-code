/* 基准：除法/取模密集（除数变量，与 divmod_var.c 同算法） */

fn main() {
    let mut x: i64 = 123456789;
    let mut acc: i64 = 0;
    for i in 0..20000000i64 {
        let d = (i & 15) + 1;
        x = (x / d) % 1000003;
        acc += x;
    }
    std::process::exit((acc as i64 & 0xff) as i32);
}
