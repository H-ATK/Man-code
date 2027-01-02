//! `lanc doc`：从 AST + 文档注释生成文档（L6 余项，14 章 §3.8.1）。
//!
//! 规格要求：只列公开项（`#[internal]` 不列）、输出 `target/doc/<包>/index.html`
//! + `search-index.json`。v1 的取舍：
//!
//! - **输入**：单文件（包级输入要 `lanc build` 的包图，还没做）；
//! - **数据来源**：AST（签名就够了），**不跑类型检查**——文档生成不该被
//!   "这个文件还没写完"卡住；
//! - **输出**：`index.html` + `search-index.json`，另给 `--format md` 便于 CI/审查；
//! - **公开项**：顶层 `fn`/`struct`/`enum`/`const`/`static`，且不带 `#[internal]`。
//!
//! 文档注释语法见 `lanc` 词法器：`///` 行，连续行合成一段，去掉一个前导空格。

use l_frontend::ast::{self, Item, Type};
use std::path::Path;

/// 文档条目（HTML 与 JSON 都从这里渲染）。
pub(crate) struct Entry {
    pub kind: &'static str,
    pub name: String,
    /// 签名（`fn f(a: i32) -> bool` / `struct S` / `const N: i64`）
    pub signature: String,
    /// 文档注释正文（没有就是空串）
    pub doc: String,
    /// 结构体字段 / 枚举变体（每行一条）
    pub members: Vec<String>,
}

/// 从源码生成条目。诊断交给调用方处理（文档生成容忍不完整的文件）。
pub(crate) fn collect(src: &str) -> (Vec<Entry>, Vec<l_frontend::Diagnostic>) {
    let parsed = l_frontend::parse(src);
    let mut entries = Vec::new();
    for (index, item) in parsed.program.items.iter().enumerate() {
        let doc = parsed
            .docs
            .get(index)
            .and_then(|d| d.clone())
            .unwrap_or_default();
        // `#[internal]` 不列（14 章 §3.8.1）
        let attrs = item_attrs(item);
        if attrs.iter().any(|a| a.name == "internal") {
            continue;
        }
        match item {
            Item::Fn(f) => {
                let params: Vec<String> = f
                    .params
                    .iter()
                    .map(|p| format!("{}: {}", p.name, type_str(&p.ty)))
                    .collect();
                let ret = match &f.ret {
                    Some(t) => format!(" -> {}", type_str(t)),
                    None => String::new(),
                };
                let unsafety = if f.is_unsafe { "unsafe " } else { "" };
                entries.push(Entry {
                    kind: "fn",
                    name: f.name.clone(),
                    signature: format!("{unsafety}fn {}({}){ret}", f.name, params.join(", ")),
                    doc,
                    members: Vec::new(),
                });
            }
            Item::Struct(s) => {
                let members = s
                    .fields
                    .iter()
                    .map(|f| format!("{}: {}", f.name, type_str(&f.ty)))
                    .collect();
                entries.push(Entry {
                    kind: "struct",
                    name: s.name.clone(),
                    signature: format!("struct {}", s.name),
                    doc,
                    members,
                });
            }
            Item::Enum(e) => {
                let members = e
                    .variants
                    .iter()
                    .map(|v| {
                        if v.fields.is_empty() {
                            v.name.clone()
                        } else {
                            let fs: Vec<String> = v.fields.iter().map(type_str).collect();
                            format!("{}({})", v.name, fs.join(", "))
                        }
                    })
                    .collect();
                entries.push(Entry {
                    kind: "enum",
                    name: e.name.clone(),
                    signature: format!("enum {}", e.name),
                    doc,
                    members,
                });
            }
            Item::Const(c) => entries.push(Entry {
                kind: "const",
                name: c.name.clone(),
                signature: format!("const {}: {}", c.name, type_str(&c.ty)),
                doc,
                members: Vec::new(),
            }),
            Item::Static {
                name, ty, mutable, ..
            } => entries.push(Entry {
                kind: "static",
                name: name.clone(),
                signature: format!(
                    "static {}: {}",
                    if *mutable {
                        format!("mut {name}")
                    } else {
                        name.clone()
                    },
                    type_str(ty)
                ),
                doc,
                members: Vec::new(),
            }),
            // D65：trait/impl 语法已落地；文档先按签名录入（语义后续阶段）
            Item::Trait(t) => {
                let members: Vec<String> = t
                    .methods
                    .iter()
                    .map(|m| {
                        let mut ps: Vec<String> = Vec::new();
                        if let Some(r) = m.receiver {
                            ps.push(
                                match r {
                                    ast::Receiver::Value => "self",
                                    ast::Receiver::Ref => "&self",
                                    ast::Receiver::RefMut => "&mut self",
                                }
                                .to_string(),
                            );
                        }
                        ps.extend(
                            m.params
                                .iter()
                                .map(|p| format!("{}: {}", p.name, type_str(&p.ty))),
                        );
                        let ret = match &m.ret {
                            Some(t) => format!(" {}", type_str(t)),
                            None => String::new(),
                        };
                        format!("fn {}({}){}", m.name, ps.join(", "), ret)
                    })
                    .collect();
                entries.push(Entry {
                    kind: "trait",
                    name: t.name.clone(),
                    signature: format!("trait {}", t.name),
                    doc,
                    members,
                });
            }
            Item::Impl(i) => {
                let self_name = type_str(&i.self_ty);
                let (name, signature) = match &i.trait_name {
                    Some(tr) => (
                        format!("{tr} for {self_name}"),
                        format!("impl {tr} for {self_name}"),
                    ),
                    None => (self_name.clone(), format!("impl {self_name}")),
                };
                let members: Vec<String> = i.methods.iter().map(|f| f.name.clone()).collect();
                entries.push(Entry {
                    kind: "impl",
                    name,
                    signature,
                    doc,
                    members,
                });
            }
            // `use` / 解析错误的占位：不进文档
            Item::Use(_) | Item::Error => {}
        }
    }
    (entries, parsed.diags)
}

fn item_attrs(item: &Item) -> &[ast::Attr] {
    match item {
        Item::Fn(f) => &f.attrs,
        Item::Struct(s) => &s.attrs,
        Item::Enum(e) => &e.attrs,
        Item::Const(c) => &c.attrs,
        Item::Static { attrs, .. } => attrs,
        Item::Trait(t) => &t.attrs,
        Item::Impl(i) => &i.attrs,
        _ => &[],
    }
}

/// AST 类型 → 源码形状（`*mut i32`、`[u8; 4]`、`Cap<u8>`…）。
pub(crate) fn type_str(ty: &Type) -> String {
    match ty {
        Type::Never => "!".to_string(),
        Type::Scalar(s) => scalar_str(*s).to_string(),
        Type::Ref { mutable, inner } => {
            format!("&{}{}", if *mutable { "mut " } else { "" }, type_str(inner))
        }
        Type::Ptr { mutable, inner } => format!(
            "*{}{}",
            if *mutable { "mut " } else { "const " },
            type_str(inner)
        ),
        Type::Named(n) => n.clone(),
        Type::Cap(inner) => format!("Cap<{}>", type_str(inner)),
        Type::Array { elem, len } => {
            format!("[{}; {}]", type_str(elem), l_frontend::dump::expr(len))
        }
        Type::Slice { elem } => format!("[{}]", type_str(elem)),
        Type::Atomic { bits } => format!("AtomicU{bits}"),
        Type::Str => "str".to_string(),
        Type::String => "String".to_string(),
        Type::Fn {
            params,
            ret,
            is_unsafe,
        } => format!(
            "{}fn({}) -> {}",
            if *is_unsafe { "unsafe " } else { "" },
            params.iter().map(type_str).collect::<Vec<_>>().join(", "),
            type_str(ret)
        ),
        Type::Generic { name, args } => format!(
            "{}<{}>",
            name,
            args.iter().map(type_str).collect::<Vec<_>>().join(", ")
        ),
        Type::Tuple(items) => {
            if items.is_empty() {
                "()".to_string()
            } else {
                let parts: Vec<String> = items.iter().map(type_str).collect();
                format!("({})", parts.join(", "))
            }
        }
        Type::Dyn {
            trait_name,
            trait_args,
        } => {
            if trait_args.is_empty() {
                format!("dyn {trait_name}")
            } else {
                format!(
                    "dyn {}<{}>",
                    trait_name,
                    trait_args
                        .iter()
                        .map(type_str)
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            }
        }
        Type::DynFn { params, ret } => format!(
            "dyn Fn({}) -> {}",
            params.iter().map(type_str).collect::<Vec<_>>().join(", "),
            type_str(ret)
        ),
        Type::Const(_) => "<const>".to_string(),
        Type::Error => "<错误>".to_string(),
    }
}

fn scalar_str(s: ast::ScalarTy) -> &'static str {
    match s {
        ast::ScalarTy::I8 => "i8",
        ast::ScalarTy::I16 => "i16",
        ast::ScalarTy::I32 => "i32",
        ast::ScalarTy::I64 => "i64",
        ast::ScalarTy::U8 => "u8",
        ast::ScalarTy::U16 => "u16",
        ast::ScalarTy::U32 => "u32",
        ast::ScalarTy::U64 => "u64",
        ast::ScalarTy::Usize => "usize",
        ast::ScalarTy::Isize => "isize",
        ast::ScalarTy::Bool => "bool",
        ast::ScalarTy::Char => "char",
        ast::ScalarTy::F32 => "f32",
        ast::ScalarTy::F64 => "f64",
    }
}

/// 渲染 HTML（自带内联样式，不依赖外部资源——离线也能看）。
pub(crate) fn render_html(title: &str, entries: &[Entry]) -> String {
    let mut out = String::new();
    out.push_str("<!doctype html>\n<html lang=\"zh\">\n<head>\n<meta charset=\"utf-8\">\n");
    out.push_str(&format!("<title>{title}</title>\n"));
    out.push_str(
        "<style>body{font-family:system-ui,sans-serif;max-width:52rem;margin:2rem auto;\
         padding:0 1rem;line-height:1.6;color:#1b1b1b}\
         h1{border-bottom:2px solid #ddd;padding-bottom:.3rem}\
         .sig{font-family:ui-monospace,Consolas,monospace;background:#f4f4f4;\
         padding:.5rem .7rem;border-radius:4px;display:block;white-space:pre-wrap}\
         .kind{color:#666;font-size:.8rem;text-transform:uppercase;margin-right:.5rem}\
         .item{margin:1.6rem 0}.doc{white-space:pre-wrap}.members{margin:.4rem 0 0 1.2rem}\
         </style>\n</head>\n<body>\n",
    );
    out.push_str(&format!("<h1>{title}</h1>\n"));
    if entries.is_empty() {
        out.push_str("<p>没有公开项。</p>\n");
    }
    for e in entries {
        out.push_str("<div class=\"item\">\n");
        out.push_str(&format!(
            "<span class=\"kind\">{}</span><span class=\"sig\">{}</span>\n",
            e.kind,
            escape(&e.signature)
        ));
        if !e.doc.is_empty() {
            // `.doc` 有 `white-space:pre-wrap`，换行原样保留（不要替换成 `<br>`，
            // 那会和 CSS 叠加出双份空行）。
            out.push_str(&format!("<p class=\"doc\">{}</p>\n", escape(&e.doc)));
        }
        if !e.members.is_empty() {
            out.push_str("<ul class=\"members\">\n");
            for m in &e.members {
                out.push_str(&format!("<li>{}</li>\n", escape(m)));
            }
            out.push_str("</ul>\n");
        }
        out.push_str("</div>\n");
    }
    out.push_str("</body>\n</html>\n");
    out
}

/// 渲染 `search-index.json`（编辑器/IDE 的全文检索入口）。
pub(crate) fn render_json(entries: &[Entry]) -> String {
    let mut items = Vec::new();
    for e in entries {
        items.push(format!(
            "    {{\"kind\":\"{}\",\"name\":\"{}\",\"signature\":\"{}\",\"doc\":\"{}\"}}",
            e.kind,
            json_escape(&e.name),
            json_escape(&e.signature),
            json_escape(&e.doc)
        ));
    }
    format!("[\n{}\n]\n", items.join(",\n"))
}

/// 渲染 Markdown（CI/审查友好）。
pub(crate) fn render_markdown(title: &str, entries: &[Entry]) -> String {
    let mut out = format!("# {title}\n");
    for e in entries {
        out.push_str(&format!("\n## `{}`\n\n", e.signature));
        if !e.doc.is_empty() {
            for line in e.doc.lines() {
                out.push_str(&format!("{line}\n"));
            }
        }
        if !e.members.is_empty() {
            out.push_str("\n成员：\n\n");
            for m in &e.members {
                out.push_str(&format!("- `{m}`\n"));
            }
        }
    }
    out
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn json_escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// 包名 = 源文件主名（`uart.man` → `uart`）。
pub(crate) fn package_name(path: &str) -> String {
    Path::new(path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("doc")
        .to_string()
}
