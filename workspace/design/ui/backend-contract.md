# Man-ui-application backend 契约（U0 草案）

> 状态：U0 草案，2026-12-13；2026-12-19 编辑器 UI 合并入本仓（ED-52）：本契约对**应用 + 编辑器 UI 库**生效；编辑器 UI 需求/专用控件见 `editor-ui-requirements.md`；`man-ui`/`Man应用ui库` 指本仓 `Man-ui-application`。  
> 对应清单：`C:\Users\20823\Desktop\Man应用ui库-开发规划清单.md` §4.1、§5.4.1、§6.1。  
> 本文只定义**契约与不变量**；接口名可以在实现时调整，语义不能丢。

---

## 1. 角色边界

| 角色 | 负责 | 不负责 |
|---|---|---|
| 编辑器 | 文本模型、编辑命令、光标/选区、LSP 模型、向 UI 提交失效意图 | 不直接调平台 API 绘制、不实现控件 |
| man-ui core | 布局、控件树、display list、伤害区合并、焦点/IME 状态 | 不拥有编辑器文本、不读 AST |
| man-ui backend | 窗口/事件泵/DPI/字体/绘制提交/剪贴板/IME/光标 | 不实现编辑器逻辑、不解析文本语义 |

**铁律：**

1. 编辑器不调平台绘制 API；一切绘制走 `man-ui`。
2. UI core 不出现 `windows`/`x11` 类型；平台句柄只在 backend。
3. 编辑器不改 UI 控件源码；缺控件走 `MU-REQ`。
4. 伤害区可以多画，**不能少画**；少画 = 视觉错值。

---

## 2. 帧生命周期

```text
editor/input ──► invalidate(intents)
                    │
              begin_frame()
                    │
              apply_input()
                    │
              layout()       // 只算需要重排的节点
                    │
              paint()        // 生成 display list / damage
                    │
              present()      // backend 提交
```

- `invalidate` 只标脏，不立即画。
- 同一帧内的多次失效合并；跨帧的失效保留。
- 编辑器不控制 `present` 的时序；backend 决定 VSync/刷新。

---

## 3. 编辑器 → UI 的失效意图

建议接口（语义固定）：

| 意图 | 语义 | 典型场景 |
|---|---|---|
| `invalidate_rect(rect, reason)` | 已知逻辑矩形失效 | 光标、选区、装饰 |
| `invalidate_node(node_id)` | 节点状态失效，由 UI 展开矩形 | 按钮/面板状态 |
| `invalidate_text_range(surface_id, start_line, end_line, reason)` | 文本行范围失效，由 UI 展开行/光标/选区/gutter/minimap | 输入、删除、粘贴、诊断变化 |
| `request_layout()` | 布局输入变化，下一帧重排 | 面板尺寸、字体、DPI |
| `request_paint()` | 只重绘不重排 | 光标闪烁、hover |
| `request_full_repaint(reason)` | 强制全量 | resize、主题、字体、backend 恢复 |

**规则：**

- `invalidate_text_range` 由编辑器给**逻辑行范围**；UI 负责映射到视觉矩形（含软换行/折叠）。
- 光标/选区变化：编辑器给 caret/selection 意图；UI 合成伤害区。
- 装饰（诊断下划线、未使用灰、搜索高亮）变化走 `invalidate_text_range`，不重排全文。
- 滚动：视口变化走 `invalidate_rect` 或 `request_paint`；UI 不得默认全量。
- 不确定性/布局未完成：允许升级为更大伤害区或全量，但必须在日志/测试中可见。

---

## 4. 伤害区不变量

1. **保守**：实际变化的区域 ⊆ 提交的伤害区；可多画，不可少画。
2. **合并**：同一帧内重叠/相邻伤害区合并；不重复提交同一矩形。
3. **裁剪**：伤害区必须裁到视口/裁剪栈内。
4. **顺序**：先布局后绘制；布局变化导致旧矩形失效时，旧+新都进伤害区。
5. **全量条件**：resize、DPI、字体、主题、后端恢复、未知布局状态 → 全量。
6. **可测**：headless backend 输出每帧伤害区矩形列表/哈希，测试可断言“单字符输入只影响当前行”。

### 编辑面映射

```text
text change (line range)
  → UI TextSurface: 旧行矩形 ∪ 新行矩形
  → caret/selection/gutter/minimap 各自矩形
  → 合并为 damage
```

- 单字符提交：当前行 + 光标 + 必要 gutter。
- 多行粘贴/删除：受影响行范围 + 滚动条。
- 折叠/软换行：按视觉行展开，不按逻辑行偷懒。

---

## 5. 中文 IME 与字体契约（U2 P0）

### 5.1 IME

| 事件 | 编辑器/UI 行为 |
|---|---|
| 组合开始 | UI 进入 composition；编辑器保留原选区；显示预览 |
| 组合更新 | 更新预览文本/光标；只失效组合区域 |
| 提交 | 以**一个 undo 组**插入最终文本；清除 composition；失效提交行/光标 |
| 取消 | 恢复原文本/选区；清除预览；失效组合区域 |
| 候选窗 | backend 提供候选窗锚点（caret/组合矩形）；UI 不猜屏幕坐标 |

**规则：**

- 组合文本不进入正式文本模型，直到提交。
- 提交/取消必须与编辑器 undo 语义对齐。
- IME 候选窗定位失败不能静默把候选窗画到 (0,0)；必须有降级/诊断。
- 中文输入测试必须覆盖：微软拼音（Windows）、fcitx/ibus（Linux）。

### 5.2 字体回退

- 默认字体 + CJK 回退链；缺字不能静默画 tofu。
- 字体缺失/回退失败要有可见诊断或日志。
- 等宽字体路径独立；中文注释使用可读的 CJK 回退，不强制等宽（除非用户配置等宽 CJK）。
- 字体/DPI 变化 → `request_full_repaint` + 重新测量。

---

## 6. Backend trait 最小面

```text
create_window / destroy_window
poll_events
dpi_scale / monitor_info
load_font / fallback_font
submit_display_list / present
set_cursor / set_ime_candidate_rect
clipboard_get/set
```

- 事件只给归一化后的 key/pointer/IME/text；不把 OS 扫描码泄漏到 core。
- 所有 backend 必须能提供 headless 实现（测试/CI）。
- 平台差异集中在 backend；core/widgets 不出现 `cfg(windows)` 分支。

---

## 7. 验收测试（与清单 §6.6 对齐）

- [ ] 单字符（IME 提交）只伤害当前行/光标区域；headless 伤害区断言通过。
- [ ] 多行粘贴只伤害受影响行 + 滚动条。
- [ ] 滚动/选择/hover 的伤害区符合契约，不全量。
- [ ] 中文组合预览/提交/取消、候选窗锚点、undo 组正确。
- [ ] 缺字/缺字体有可见降级，不静默 tofu。
- [ ] resize/DPI/主题/字体变化触发全量且正确。
- [ ] Windows/Linux backend 对同一场景产生等价 display list/伤害区语义。

---

## 8. 与编辑器文档的关系

- 编辑器侧 UI 需求：`Man编辑器设计文档\06-UI框架与man-ui集成.md` §3.5。
- `MU-REQ` 流程：见 UI 规划清单 §13。
- 本文是 U0 交付；U1 实现伤害区，U2 实现 IME/字体/backend 验收。
