# -*- coding: utf-8 -*-
"""把 docs/manual/00-零基础教程.md 转成桌面单页 HTML。

输出：C:\\Users\\20823\\Desktop\\Man语言-零基础教程.html
- 不依赖桌面 md（用户已删除；唯一源是仓库 docs/manual/00-零基础教程.md）
- 修复：目录锚点错位、列表不渲染、代码引号双重转义、旧浏览器的白色背景/浅色代码块
"""
import html as html_lib
import re
import unicodedata
from pathlib import Path

import markdown
from markdown.extensions.fenced_code import FencedCodeExtension
from markdown.extensions.toc import TocExtension
from pygments import highlight
from pygments.formatters import HtmlFormatter
from pygments.lexer import RegexLexer, bygroups
from pygments.lexers import TextLexer, get_lexer_by_name
from pygments.token import Comment, Keyword, Name, Number, Operator, Punctuation, String, Text, Whitespace
from pygments.util import ClassNotFound

BASE = Path(__file__).resolve().parent
SRC = BASE / "00-零基础教程.md"
OUT = Path(r"C:\Users\20823\Desktop\Man语言-零基础教程.html")

md_text = SRC.read_text(encoding="utf-8")


def normalize_lists(text: str) -> str:
    """紧贴段落的 - / 1. 列表补空行，否则 Python-Markdown 会把它当段落文本。"""
    lines = text.splitlines()
    out = []
    in_fence = False

    def is_list(line: str) -> bool:
        return re.match(r"^\s*(?:[-*+]|\d+\.)\s+", line) is not None

    def is_block(line: str) -> bool:
        return (not line.strip()) or line.lstrip().startswith(("#", "|", ">", "```"))

    for line in lines:
        if line.lstrip().startswith("```"):
            in_fence = not in_fence
            out.append(line)
            continue
        if in_fence:
            out.append(line)
            continue
        if is_list(line):
            prev = out[-1] if out else ""
            if prev.strip() and not is_list(prev) and not is_block(prev):
                out.append("")
            out.append(line)
            continue
        if out and is_list(out[-1]) and line.strip() and not is_list(line):
            if not is_block(line) and not line.startswith((" ", "\t")):
                out.append("")
        out.append(line)
    return "\n".join(out)


md_text = normalize_lists(md_text)


def slugify_text(value: str) -> str:
    text = re.sub(r"[<>=]+", "", value)
    text = "".join(c for c in text if unicodedata.category(c)[0] in "LN" or c in " -_")
    return re.sub(r"[-\s]+", "-", text.strip().lower())


class CnToc(TocExtension):
    def extendMarkdown(self, md):
        super().extendMarkdown(md)
        for ext in list(md.treeprocessors):
            if getattr(ext, "name", None) == "toc":
                ext.slugify = lambda sep, v: slugify_text(v)


md = markdown.Markdown(
    extensions=[
        "tables",
        "sane_lists",
        "attr_list",
        "md_in_html",
        FencedCodeExtension(),
        CnToc(),
    ],
)
body = md.convert(md_text)
toc_html = md.toc

# 深色代码高亮（原来用默认浅色 Pygments，代码块会变成浅灰/白底）
PYG_FORMATTER = HtmlFormatter(style="monokai")


class ManLexer(RegexLexer):
    """Man 教程用的轻量高亮器：关键字/类型/函数/字符串/注释/数字/属性等。"""

    name = "Man"
    aliases = ["man"]
    filenames = ["*.man"]

    tokens = {
        "root": [
            (r"#\[[^\]]*\]", Name.Decorator),
            (r"#.*$", Comment.Single),
            (r"//.*$", Comment.Single),
            (r"\s+", Whitespace),
            (r'"', String.Double, "string"),
            (r"'(?:\\.|[^'\\])'", String.Char),
            (r"\b(fn)(\s+)([A-Za-z_]\w*)", bygroups(Keyword, Whitespace, Name.Function)),
            (r"\b(struct|enum|trait)(\s+)([A-Za-z_]\w*)", bygroups(Keyword, Whitespace, Name.Class)),
            (r"\b(let|mut|return|if|else|while|for|in|loop|break|continue|match|impl|use|mod|const|static|unsafe|extern|asm|as)\b", Keyword),
            (r"\b(true|false)\b", Keyword.Constant),
            (r"\b(self|Self)\b", Name.Builtin.Pseudo),
            (r"\b(i8|i16|i32|i64|isize|u8|u16|u32|u64|usize|f32|f64|bool|char|String|str|Format|Vec|Option|Result|Cap|Mmio|Volatile|Shared|AtomicU32|AtomicU64|CriticalSection|Box|HashMap|Rc|Arc|UserPtr|UserSlice|CStr)\b", Keyword.Type),
            (r"\b(print|kprint|format|format_into|string_[a-z_]+|vec_[a-z_]+|alloc|free|atomic_[a-z0-9_]+|fence|volatile_[a-z_]+|mmio_[a-z_]+|shared_[a-z_]+|critical_section_enter|cap_[a-z_]+|size_of|align_of|offset_of|drop)\b", Name.Function),
            (r"\b[A-Z][A-Za-z0-9_]*\b", Name.Class),
            (r"\b0[xX][0-9a-fA-F_]+(?:[iu](?:8|16|32|64|size))?\b", Number.Hex),
            (r"\b0[bB][01_]+(?:[iu](?:8|16|32|64|size))?\b", Number.Bin),
            (r"\b\d[\d_]*(?:\.\d[\d_]*)?(?:[eE][+-]?\d+)?(?:f32|f64|i8|i16|i32|i64|isize|u8|u16|u32|u64|usize)?\b", Number),
            (r"@\{[^}]*\}|@@|@[A-Za-z_]\w*", String.Interpol),
            (r"(->|=>|\.\.|==|!=|<=|>=|&&|\|\||\+=|-=|\*=|/=|%=|<<|>>|[+\-*/%=<>!&|^~?])", Operator),
            (r"[{}()\[\],;:.]", Punctuation),
            (r"[A-Za-z_]\w*", Name),
            (r".", Text),
        ],
        "string": [
            (r"@@", String.Escape),
            (r"@\{[^}]*\}", String.Interpol),
            (r"@[A-Za-z_]\w*", String.Interpol),
            (r"\\.", String.Escape),
            (r"[^\"\\@]+", String.Double),
            (r"@", String.Double),
            (r'"', String.Double, "#pop"),
        ],
    }


def looks_like_man(code: str) -> bool:
    """很多代码块 fence 写成 text；按首行特征判断是否 Man 代码。"""
    pat = (
        r"(?m)^\s*(?:#\[|fn\s+\w+\s*\(|struct\s+\w+|enum\s+\w+|trait\s+\w+|impl\b|"
        r"let\s+(?:mut\s+)?\w+|for\s+\w+\s+in\b|while\s+.+\{|if\s+.+\{|match\s+|"
        r"return\b|print\s*[\(\"]|kprint\s*[\(\"]|unsafe\s*\{|asm!\s*\()"
    )
    return re.search(pat, code) is not None


def _hl(m):
    lang = m.group(1) or "text"
    code = html_lib.unescape(m.group(2))
    is_man = lang in ("man", "man-conf") or (lang in ("text", "txt", "") and looks_like_man(code))
    label = "Man"
    try:
        if is_man:
            lexer = ManLexer()
        elif lang in ("text", "txt", "man-conf"):
            lexer = TextLexer()
            label = "终端/文本"
        else:
            lexer = get_lexer_by_name(lang)
            label = lang
    except ClassNotFound:
        lexer = TextLexer()
        label = "文本"
    if not is_man and code.lstrip().startswith(("lanc ", "qemu", "cd ", "python ", "notepad ", "nano ", "cargo ", "rustc ", "clang ", "ld.lld ")):
        label = "终端"
    inner = highlight(code, lexer, PYG_FORMATTER)
    dots = '<span class="dots"><i></i><i></i><i></i></span>'
    return f'<div class="code-editor"><div class="code-bar">{dots}<span class="code-lang">{label}</span></div>{inner}</div>'


body = re.sub(
    r'<pre><code(?: class="language-([\w+-]+)")?>(.*?)</code></pre>',
    _hl,
    body,
    flags=re.S,
)
PYG_CSS = PYG_FORMATTER.get_style_defs(".highlight")

CSS = r"""
:root{
  --bg:#0f1419; --bg2:#161b22; --panel:#1c2330; --border:#2b3548;
  --fg:#d6dee9; --fg-dim:#8b98a9; --accent:#4da3ff; --accent2:#7ee0c0;
  --code-bg:#121822; --code-inline-bg:#243044;
  --th-bg:#22304a; --td-border:#2b3548;
}
*{box-sizing:border-box}
/* 注意：不要给 html/body 加 overflow-x:hidden——那会让 body 变成滚动容器，
   桌面的 position:sticky 侧栏会失效（跟着页面滚走）；横向溢出靠
   #layout/main 的 min-width:0 + pre/table 内部滚动控制。 */
html{scroll-behavior:smooth; color-scheme:dark; background:#0f1419; -webkit-text-size-adjust:100%}
body{
  margin:0; background-color:#0f1419; color:#d6dee9;
  font-family:system-ui,-apple-system,"Segoe UI","PingFang SC","Microsoft YaHei","Noto Sans SC","Noto Sans CJK SC",sans-serif;
  line-height:1.75; font-size:15.5px;
  -webkit-font-smoothing:antialiased; -moz-osx-font-smoothing:grayscale;
  text-rendering:optimizeLegibility; font-synthesis:none;
}
#layout{display:grid; grid-template-columns:300px minmax(0,1fr); min-height:100vh; min-height:100dvh; min-width:0}
nav#sidebar{
  background-color:#161b22; border-right:1px solid #2b3548;
  position:sticky; top:0; height:100vh; height:100dvh; overflow-y:auto; padding:18px 14px 40px;
  -webkit-overflow-scrolling:touch;
}
main{max-width:960px; padding:36px 48px 120px; margin:0 auto; width:100%; min-width:0; overflow-wrap:anywhere}
.nav-top{display:flex; align-items:flex-start; justify-content:space-between; gap:8px}
#mobilebar{display:none}
#backdrop{display:none}
#nav-close{display:none}
#to-top{display:none}
nav#sidebar .title{font-weight:700; color:#4da3ff; font-size:16px; margin-bottom:4px}
nav#sidebar .subtitle{color:#8b98a9; font-size:12px; margin-bottom:14px}
nav#sidebar ul{list-style:none; margin:0; padding-left:0}
nav#sidebar ul ul{padding-left:14px; font-size:13px}
nav#sidebar li{margin:1px 0}
nav#sidebar a{color:#8b98a9; text-decoration:none; display:block; padding:3px 6px; border-radius:6px;
  white-space:nowrap; overflow:hidden; text-overflow:ellipsis; -webkit-tap-highlight-color:transparent}
nav#sidebar a:hover{color:#d6dee9; background:#22304490}
nav#sidebar a.lv1{color:#d6dee9; font-weight:600; margin-top:6px}
h1,h2,h3,h4{line-height:1.4; scroll-margin-top:16px; overflow-wrap:anywhere}
main p, main li, main td, main th, main blockquote, main dd, main dt{overflow-wrap:anywhere}
h1{font-size:28px; border-bottom:2px solid #4da3ff; padding-bottom:10px}
h2{font-size:22px; margin-top:2.2em; padding:6px 12px; border-left:4px solid #4da3ff;
   background:linear-gradient(90deg,#22304a80,transparent)}
h3{font-size:18px; margin-top:1.8em; color:#7ee0c0}
h4{font-size:16px}
a{color:#4da3ff}
p a[href^="#"]{color:#4da3ff}
pre{background:#121822; border:1px solid #2b3548; border-radius:10px;
   padding:15px 18px; overflow-x:auto; max-width:100%; -webkit-overflow-scrolling:touch; overscroll-behavior-x:contain;
   font-size:15.5px; line-height:1.7;
   font-family:Consolas,"Cascadia Mono","Cascadia Code","JetBrains Mono","SF Mono","Roboto Mono","Noto Sans Mono",Menlo,"DejaVu Sans Mono","Liberation Mono",monospace;
   -webkit-font-smoothing:antialiased; -moz-osx-font-smoothing:grayscale;
   text-rendering:optimizeLegibility; font-synthesis:none;
   font-variant-ligatures:none; font-feature-settings:"liga" 0,"calt" 0;
   letter-spacing:0; tab-size:4}
pre code{background:none; padding:0; font-family:inherit; font-size:inherit; overflow-wrap:normal; word-break:normal}
.highlight{margin:0; max-width:100%; overflow-x:auto; -webkit-overflow-scrolling:touch}
.highlight pre{margin:0; background:transparent}
code{font-family:Consolas,"Cascadia Mono","Cascadia Code","JetBrains Mono","SF Mono","Roboto Mono","Noto Sans Mono",Menlo,"DejaVu Sans Mono","Liberation Mono",monospace}
:not(pre)>code{background:#243044; padding:2px 6px; border-radius:5px; font-size:88%; color:#a8d0ff;
  overflow-wrap:anywhere; word-break:break-word}
table{border-collapse:collapse; width:100%; max-width:100%; margin:14px 0; font-size:14px;
  display:block; overflow-x:auto; -webkit-overflow-scrolling:touch; overscroll-behavior-x:contain}
th{background:#22304a; color:#cfe3ff; text-align:left}
th,td{border:1px solid #2b3548; padding:7px 11px; vertical-align:top; min-width:0}
tr:nth-child(even) td{background:#1a2230}
blockquote{margin:14px 0; padding:8px 16px; border-left:4px solid #e0b34d;
  background:#e0b34d12; color:#e6d9b8; border-radius:0 8px 8px 0}
blockquote p{margin:4px 0}
hr{border:none; border-top:1px dashed #2b3548; margin:36px 0}
#menu-btn{display:none}
#mobilebar .mtitle{display:none}
#to-top{display:none}
.qqhint{display:none}
@media (max-width:900px){
  #layout{display:block; min-height:0}
  #mobilebar{display:flex; position:sticky; top:0; z-index:40; align-items:center; gap:10px;
    padding:calc(8px + env(safe-area-inset-top)) 12px 8px; background:rgba(15,20,25,.94);
    border-bottom:1px solid #2b3548; -webkit-backdrop-filter:blur(10px); backdrop-filter:blur(10px)}
  #mobilebar .mtitle{display:block; flex:1; min-width:0; font-size:14px; font-weight:700; color:#d6dee9;
    white-space:nowrap; overflow:hidden; text-overflow:ellipsis}
  #menu-btn{display:inline-flex; position:static; flex:0 0 auto; align-items:center; justify-content:center; gap:4px;
    min-height:40px; padding:8px 12px; background:#1c2330; color:#d6dee9; border:1px solid #2b3548; border-radius:9px;
    font-size:14px; cursor:pointer; -webkit-tap-highlight-color:transparent}
  #nav-close{display:inline-flex; align-items:center; justify-content:center; flex:0 0 auto; width:36px; height:36px;
    background:#1c2330; color:#d6dee9; border:1px solid #2b3548; border-radius:9px; font-size:18px; cursor:pointer}
  nav#sidebar{position:fixed; left:0; top:0; z-index:50; width:min(88vw,380px); max-width:380px;
    height:100vh; height:100dvh; padding:calc(14px + env(safe-area-inset-top)) 14px calc(36px + env(safe-area-inset-bottom));
    transform:translateX(-105%); transition:transform .25s ease; box-shadow:8px 0 32px #000a;
    border-right:1px solid #2b3548; background:#161b22; overflow-y:auto; -webkit-overflow-scrolling:touch}
  nav#sidebar.open{transform:translateX(0)}
  nav#sidebar a{padding:7px 8px; font-size:14px; line-height:1.45; white-space:normal; overflow:visible;
    text-overflow:clip; overflow-wrap:anywhere}
  nav#sidebar ul ul{padding-left:12px; font-size:13px}
  #backdrop{display:block; position:fixed; inset:0; z-index:45; background:#000b; opacity:0; pointer-events:none;
    transition:opacity .25s; -webkit-tap-highlight-color:transparent}
  #backdrop.show{opacity:1; pointer-events:auto}
  body.nav-open{overflow:hidden}
  main{max-width:none; padding:16px 14px calc(86px + env(safe-area-inset-bottom)); min-width:0}
  body{font-size:16px; line-height:1.8}
  h1{font-size:24px; line-height:1.35; margin-top:6px; padding-bottom:8px}
  h2{font-size:20px; margin-top:1.8em; padding:7px 10px}
  h3{font-size:17px; margin-top:1.55em}
  h4{font-size:16px}
  h1,h2,h3,h4{scroll-margin-top:66px}
  pre{font-size:14px; line-height:1.65; padding:12px 13px; border-radius:8px}
  .code-editor{margin:12px -2px; border-radius:10px}
  .code-bar{padding:6px 10px}
  .code-editor pre{padding:12px 13px}
  .code-lang{font-size:10px}
  table{font-size:13px; margin:12px 0; border-radius:8px}
  th,td{padding:6px 8px; min-width:96px}
  blockquote{padding:8px 12px; margin:12px 0}
  blockquote p{margin:5px 0}
  hr{margin:26px 0}
  ul,ol{padding-left:1.35em}
  #to-top{display:flex; position:fixed; right:14px; bottom:calc(14px + env(safe-area-inset-bottom)); z-index:35;
    width:44px; height:44px; align-items:center; justify-content:center; border-radius:50%; background:#1c2330;
    color:#d6dee9; border:1px solid #2b3548; box-shadow:0 4px 16px #0008; font-size:18px; cursor:pointer;
    opacity:0; pointer-events:none; transition:opacity .2s; -webkit-tap-highlight-color:transparent}
  #to-top.show{opacity:1; pointer-events:auto}
}
@media (max-width:480px){
  main{padding-left:12px; padding-right:12px}
  h1{font-size:22px}
  h2{font-size:18.5px}
  h3{font-size:16.5px}
  pre{font-size:13.5px}
  .code-editor{margin-left:-4px; margin-right:-4px}
  th,td{min-width:88px; padding:6px 7px}
}
@media (prefers-reduced-motion:reduce){
  html{scroll-behavior:auto}
  nav#sidebar,#backdrop,#to-top{transition:none}
}
::-webkit-scrollbar{width:10px;height:10px}
::-webkit-scrollbar-thumb{background:#33405a; border-radius:5px}
::-webkit-scrollbar-track{background:transparent}
/* 代码编辑器风格 */
.code-editor{margin:16px 0; border:1px solid #2b3548; border-radius:10px; overflow:hidden; background:#0d1117; max-width:100%; min-width:0}
.code-bar{display:flex; align-items:center; gap:8px; padding:7px 12px; background:#161b22; border-bottom:1px solid #2b3548; min-width:0}
.dots{display:inline-flex; gap:6px; margin-right:4px}
.dots i{width:10px; height:10px; border-radius:50%; display:inline-block}
.dots i:nth-child(1){background:#ff5f56}
.dots i:nth-child(2){background:#ffbd2e}
.dots i:nth-child(3){background:#27c93f}
.code-lang{font-family:"Cascadia Code",Consolas,monospace; font-size:11px; letter-spacing:.06em; text-transform:uppercase; color:#8b98a9}
.code-editor .highlight{margin:0; border-radius:0}
.code-editor pre{margin:0; border:0; border-radius:0; padding:14px 16px; background:transparent}
"""

# 必须在 Pygments 之后：覆盖 monokai 的 token 颜色，使用 VS Code Dark+ 风格
TOKEN_CSS = r"""
.highlight .c, .highlight .c1, .highlight .cm, .highlight .cp { color:#6a9955; font-style:normal }
.highlight .k, .highlight .kn, .highlight .kd, .highlight .kr, .highlight .kp { color:#569cd6; font-weight:600 }
.highlight .kt { color:#4ec9b0 }
.highlight .kc { color:#569cd6 }
.highlight .nf { color:#dcdcaa }
.highlight .nc, .highlight .nn { color:#4ec9b0 }
.highlight .nd { color:#c586c0 }
.highlight .nb, .highlight .bp { color:#9cdcfe }
.highlight .s, .highlight .s1, .highlight .s2, .highlight .sd, .highlight .sb { color:#ce9178 }
.highlight .si { color:#9cdcfe }
.highlight .se { color:#d7ba7d }
.highlight .m, .highlight .mi, .highlight .mf, .highlight .mh, .highlight .mo, .highlight .il { color:#b5cea8 }
.highlight .o { color:#d4d4d4 }
.highlight .p { color:#d4d4d4 }
.highlight .n { color:#d4d4d4 }
.highlight .err { color:#f44747; border:none }
"""

JS = r"""
(() => {
  const body = document.body;
  const menuBtn = document.getElementById('menu-btn');
  const nav = document.getElementById('sidebar');
  const backdrop = document.getElementById('backdrop');
  const navClose = document.getElementById('nav-close');
  const toTop = document.getElementById('to-top');
  const isMobile = () => window.matchMedia('(max-width:900px)').matches;
  const setNav = (open) => {
    nav.classList.toggle('open', open);
    backdrop.classList.toggle('show', open);
    body.classList.toggle('nav-open', open);
    menuBtn.setAttribute('aria-expanded', open ? 'true' : 'false');
  };
  menuBtn.addEventListener('click', () => setNav(!nav.classList.contains('open')));
  navClose.addEventListener('click', () => setNav(false));
  backdrop.addEventListener('click', () => setNav(false));
  nav.addEventListener('click', (e) => {
    const a = e.target.closest ? e.target.closest('a') : null;
    if (a && isMobile()) setNav(false);
  });
  document.addEventListener('keydown', (e) => { if (e.key === 'Escape') setNav(false); });
  window.addEventListener('resize', () => { if (!isMobile()) setNav(false); });

  const links = [...document.querySelectorAll('nav#sidebar a[href^="#"]')];
  const map = new Map();
  for (const a of links) {
    const id = decodeURIComponent(a.getAttribute('href').slice(1));
    const h = document.getElementById(id);
    if (h) map.set(h, a);
  }
  const obs = new IntersectionObserver((entries) => {
    for (const e of entries) {
      if (e.isIntersecting) {
        links.forEach((l) => l.style.background = '');
        const a = map.get(e.target);
        if (a) a.style.background = '#223044';
      }
    }
  }, { rootMargin: '0px 0px -85% 0px' });
  map.forEach((a, h) => obs.observe(h));

  window.addEventListener('scroll', () => {
    toTop.classList.toggle('show', window.scrollY > 700);
  }, { passive: true });
  toTop.addEventListener('click', () => {
    const reduce = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    window.scrollTo({ top: 0, behavior: reduce ? 'auto' : 'smooth' });
  });
})();
"""

HTML = f"""<!DOCTYPE html>
<html lang="zh-CN" style="background:#0f1419;color-scheme:dark">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0, viewport-fit=cover">
<meta name="theme-color" content="#0f1419">
<title>Man 语言零基础教程（从 0 开始 · 详细例子版）</title>
<style>
{CSS}
{PYG_CSS}
{TOKEN_CSS}
/* 必须放在 Pygments 之后：覆盖它默认的浅色 .highlight 背景 */
.highlight{{background:#121822 !important}}
.highlight pre{{background:transparent !important}}
</style>
</head>
<body style="background:#0f1419;color:#d6dee9">
<header id="mobilebar">
  <button id="menu-btn" type="button" aria-label="打开目录" aria-controls="sidebar" aria-expanded="false">☰ 目录</button>
  <span class="mtitle">Man 语言零基础教程</span>
</header>
<div id="backdrop" aria-hidden="true"></div>
<div id="layout">
<nav id="sidebar" aria-label="教程目录">
  <div class="nav-top">
    <div>
      <div class="title">Man 语言零基础教程</div>
      <div class="subtitle">v0.2.1 · 2026-12-15 · GL-05 草稿</div>
    </div>
    <button id="nav-close" type="button" aria-label="关闭目录">✕</button>
  </div>
  {toc_html}
</nav>
<main>
<div class="qqhint">⚠ 如果你看到的是白底、没有「☰ 目录」按钮、没有代码高亮的页面：这是 QQ/微信等 App 的<b>内置文件预览</b>，它会去掉网页的 CSS 样式和脚本，不是教程文件坏了。请点右上角「…」→「用其他应用打开」→ 选择手机浏览器（系统浏览器 / Chrome / Safari），就能看到正常的深色手机版；正文文字仍然完整可读。</div>
{body}
</main>
</div>
<button id="to-top" type="button" aria-label="回到顶部">↑</button>
<script>
{JS}
</script>
</body>
</html>
"""

# 把文首手写目录的锚点按“标题文字 → 真实 id”重写，不再按位置 zip（旧版错位）
def flatten_tokens(tokens):
    for t in tokens:
        yield t["name"], t["id"]
        yield from flatten_tokens(t.get("children", []))


def norm_label(s: str) -> str:
    s = html_lib.unescape(s)
    s = re.sub(r"<[^>]+>", "", s)
    s = s.replace("`", "").strip()
    return re.sub(r"\s+", " ", s)


name_to_id = {}
for name, hid in flatten_tokens(md.toc_tokens):
    name_to_id.setdefault(norm_label(name), hid)


def fix_anchor(m):
    label = m.group(1)
    target = name_to_id.get(norm_label(label))
    return f'<a href="#{target}">{label}</a>' if target else m.group(0)


html_out = re.sub(r'<a href="#[^"]*">([^<]+)</a>', fix_anchor, HTML)

# 额外保险：移除所有 CSS 变量依赖（旧 WebView/预览器不支持 var() 时会白底黑字）
# 生成结果里直接写死颜色，字号/颜色/背景都不依赖 CSS 自定义属性。
VARS = {
    "--bg": "#0f1419",
    "--bg2": "#161b22",
    "--panel": "#1c2330",
    "--border": "#2b3548",
    "--fg": "#d6dee9",
    "--fg-dim": "#8b98a9",
    "--accent": "#4da3ff",
    "--accent2": "#7ee0c0",
    "--code-bg": "#121822",
    "--code-inline-bg": "#243044",
    "--th-bg": "#22304a",
    "--td-border": "#2b3548",
}
html_out = re.sub(r"var\((--[\w-]+)\)", lambda m: VARS.get(m.group(1), m.group(0)), html_out)

OUT.write_text(html_out, encoding="utf-8")
print("OK", OUT, len(html_out), "chars")
