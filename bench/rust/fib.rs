/* 基准：递归调用开销（与 fib.c 同算法） */

fn fib(n: i64) -> i64 {
    if n < 2 {
        return n;
    }
    fib(n - 1) + fib(n - 2)
}

fn main() {
    let v = fib(38);
    std::process::exit((v as i64 & 0xff) as i32);
}
