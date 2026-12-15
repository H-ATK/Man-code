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
from pygments.lexers import TextLexer, get_lexer_by_name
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


def _hl(m):
    lang = m.group(1) or "text"
    code = html_lib.unescape(m.group(2))
    try:
        lexer = TextLexer() if lang in ("text", "txt", "man", "man-conf") else get_lexer_by_name(lang)
    except ClassNotFound:
        lexer = TextLexer()
    return highlight(code, lexer, PYG_FORMATTER)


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
html{scroll-behavior:smooth; color-scheme:dark; background:#0f1419}
body{
  margin:0; background-color:#0f1419; color:#d6dee9;
  font-family:"Segoe UI","Microsoft YaHei","PingFang SC",sans-serif;
  line-height:1.75; font-size:15.5px;
}
#layout{display:grid; grid-template-columns:300px 1fr; min-height:100vh}
nav#sidebar{
  background-color:#161b22; border-right:1px solid #2b3548;
  position:sticky; top:0; height:100vh; overflow-y:auto; padding:18px 14px 40px;
}
main{max-width:960px; padding:36px 48px 120px; margin:0 auto; width:100%}
nav#sidebar .title{font-weight:700; color:#4da3ff; font-size:16px; margin-bottom:4px}
nav#sidebar .subtitle{color:#8b98a9; font-size:12px; margin-bottom:14px}
nav#sidebar ul{list-style:none; margin:0; padding-left:0}
nav#sidebar ul ul{padding-left:14px; font-size:13px}
nav#sidebar li{margin:1px 0}
nav#sidebar a{color:#8b98a9; text-decoration:none; display:block; padding:2px 6px; border-radius:6px;
  white-space:nowrap; overflow:hidden; text-overflow:ellipsis}
nav#sidebar a:hover{color:#d6dee9; background:#22304490}
nav#sidebar a.lv1{color:#d6dee9; font-weight:600; margin-top:6px}
#topbar{display:none}
h1,h2,h3,h4{line-height:1.4; scroll-margin-top:16px}
h1{font-size:28px; border-bottom:2px solid #4da3ff; padding-bottom:10px}
h2{font-size:22px; margin-top:2.2em; padding:6px 12px; border-left:4px solid #4da3ff;
   background:linear-gradient(90deg,#22304a80,transparent)}
h3{font-size:18px; margin-top:1.8em; color:#7ee0c0}
h4{font-size:16px}
a{color:#4da3ff}
p a[href^="#"]{color:#4da3ff}
pre{background:#121822; border:1px solid #2b3548; border-radius:10px;
   padding:14px 16px; overflow-x:auto; font-size:13.5px; line-height:1.6}
pre code{background:none; padding:0}
.highlight{margin:0}
.highlight pre{margin:0; background:transparent}
code{font-family:"Cascadia Code",Consolas,"Sarasa Mono SC",monospace}
:not(pre)>code{background:#243044; padding:2px 6px; border-radius:5px; font-size:88%; color:#a8d0ff}
table{border-collapse:collapse; width:100%; margin:14px 0; font-size:14px; display:block; overflow-x:auto}
th{background:#22304a; color:#cfe3ff; text-align:left}
th,td{border:1px solid #2b3548; padding:7px 11px; vertical-align:top}
tr:nth-child(even) td{background:#1a2230}
blockquote{margin:14px 0; padding:8px 16px; border-left:4px solid #e0b34d;
  background:#e0b34d12; color:#e6d9b8; border-radius:0 8px 8px 0}
blockquote p{margin:4px 0}
hr{border:none; border-top:1px dashed #2b3548; margin:36px 0}
#menu-btn{position:fixed; right:16px; top:14px; z-index:9; background:#1c2330;
  color:#d6dee9; border:1px solid #2b3548; border-radius:8px; padding:6px 12px; cursor:pointer; display:none}
@media (max-width:900px){
  #layout{grid-template-columns:1fr}
  nav#sidebar{position:fixed; z-index:8; width:82%; max-width:340px; transform:translateX(-105%);
    transition:transform .25s; box-shadow:4px 0 24px #0008}
  nav#sidebar.open{transform:translateX(0)}
  #menu-btn{display:block}
  main{padding:24px 18px 100px}
}
::-webkit-scrollbar{width:10px;height:10px}
::-webkit-scrollbar-thumb{background:#33405a; border-radius:5px}
::-webkit-scrollbar-track{background:transparent}
"""

HTML = f"""<!DOCTYPE html>
<html lang="zh-CN" style="background:#0f1419;color-scheme:dark">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>Man 语言零基础教程（从 0 开始 · 详细例子版）</title>
<style>
{CSS}
{PYG_CSS}
/* 必须放在 Pygments 之后：覆盖它默认的浅色 .highlight 背景 */
.highlight{{background:#121822 !important}}
.highlight pre{{background:transparent !important}}
</style>
</head>
<body style="background:#0f1419;color:#d6dee9">
<button id="menu-btn">☰ 目录</button>
<div id="layout">
<nav id="sidebar">
  <div class="title">Man 语言零基础教程</div>
  <div class="subtitle">v0.2.1 · 2026-12-15 · GL-05 草稿</div>
  {toc_html}
</nav>
<main>
{body}
</main>
</div>
<script>
const btn=document.getElementById('menu-btn');
const nav=document.getElementById('sidebar');
btn.onclick=()=>nav.classList.toggle('open');
nav.addEventListener('click',e=>{{if(e.target.tagName==='A'&&innerWidth<900)nav.classList.remove('open')}});
const links=[...document.querySelectorAll('nav#sidebar a[href^="#"]')];
const map=new Map();
for(const a of links){{const id=decodeURIComponent(a.getAttribute('href').slice(1));const h=document.getElementById(id); if(h)map.set(h,a);}}
const obs=new IntersectionObserver(es=>{{
  for(const e of es){{ if(e.isIntersecting){{ links.forEach(l=>l.style.background=''); const a=map.get(e.target); if(a)a.style.background='#223044'; }} }}
}},{{rootMargin:'0px 0px -85% 0px'}});
map.forEach((a,h)=>obs.observe(h));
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
