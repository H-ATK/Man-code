//! G8-1 环境变量进程内往返测试（单测试二进制，避免并行 env 变更干扰其它测试）。

use man_std::env;

#[test]
fn env_var_vars_set_var_roundtrip() {
    let name = format!("MAN_STD_ENV_SELF_{}", std::process::id());
    let value = "自测-值-ok";
    assert_eq!(env::var(&name).unwrap_err(), env::Error::NotPresent);

    env::set_var(&name, value).unwrap();
    assert_eq!(env::var(&name).unwrap().as_str(), value);
    assert!(env::vars()
        .filter_map(Result::ok)
        .any(|(k, v)| k.as_str() == name && v.as_str() == value));

    // 覆盖写。
    env::set_var(&name, "v2").unwrap();
    assert_eq!(env::var(&name).unwrap().as_str(), "v2");

    // 非法名称/值有定义失败（不 panic、不传给 OS）；已有值不受影响。
    assert_eq!(env::set_var("", "x").unwrap_err(), env::Error::InvalidName);
    assert_eq!(
        env::set_var("A=B", "x").unwrap_err(),
        env::Error::InvalidName
    );
    assert_eq!(
        env::set_var(&name, "bad\0value").unwrap_err(),
        env::Error::InvalidName
    );
    assert_eq!(env::var(&name).unwrap().as_str(), "v2");

    std::env::remove_var(&name);
    assert_eq!(env::var(&name).unwrap_err(), env::Error::NotPresent);
}
