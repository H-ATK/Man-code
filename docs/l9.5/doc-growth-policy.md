# 文档防膨胀政策（D509，2027-01-01）

> 目标：**不再靠隔一段时间人工大清理**。把"入口有界 + 详细进报告/归档 + 自动滚动 + 提交前硬检查"做成常态机制，让 token 成本长期稳定。
> 关联：D508 瘦身报告 `docs/l9.5/token-slim-2027-01-01.md`；决策 19 D508/D509；脚本 `scripts/doc_budget.py`、`scripts/trim_docs.py`。

## 1. 分工原则（一句话）
**入口文件只放"当前状态 + 指针"；完整证据/逐轮细节只放轮报告、台账、19、docs/l9.5 报告与 archive。**

- 轮报告：`docs/l9.5/bXX-rYY-...md`；台账：`docs/l9.5/mainline-40-rounds-*.md`；决策：`设计文档/19`；历史归档：`docs/l9.5/archive/`。
- 17/Gate/21/KNOWN_PITFALLS/HANDOFF/manifest **不是日记本**：每轮只留短摘要/短 bullet；不再粘贴长段。
- 设计章节：修改就地改正文，不追加"第 N 次更新"长块；被替代历史移 archive/备份，节首状态保持 ≤5 行。
- README / AGENTS / AI-INDEX 只做导航；不复制规范正文/长清单。
- 归档文件默认不读；需要时按编号 `grep`。归档可以变大，入口不能变大。

## 2. 活动文件窗口与硬上限

| 文件 | 滚动窗口（自动 trim） | 硬上限（超限阻止提交） | 目标值 |
|---|---|---:|---:|
| `AGENTS.md` | 只留当前规则/指针 | 14,336 B | ≤10KB |
| `HANDOFF.md` | 当前状态；历史在 19/台账 | 8,192 B | ≤4KB |
| `status/manifest.json` | 只留当前 cycle + 上一 cycle；旧字段进 archive | 30,720 B | ≤10KB |
| `KNOWN_PITFALLS.md` | P-01..P-24 标题摘要 + 最近 **10 条** P 条目 | 40,000 B | ≤30KB |
| `设计文档/21-实测记录（第5轮）.md` | 最近 **10 个** `## N.` section（保留编号） | 20,000 B | ≤12KB |
| `设计文档/17-路线图、里程碑与验收.md` | 最近 **20 条** `- Bxx-Ryy（` bullet | 250,000 B | — |
| `规划清单/Man三环Gate清单.md` | 最近 **20 条** `- Bxx-Ryy（` bullet | 250,000 B | — |
| `设计文档/README.md` | 导航/写作规则 | 15,000 B | ≤12KB |
| `设计文档/AI-INDEX.md` | 最小读集/任务映射 | 6,144 B | ≤4KB |
| `设计文档/19-当前有效决策速查.md` | 当前有效决策 | 8,192 B | ≤6KB |
| 其他 9 仓 `AGENTS.md`/`README.md`/`AI-INDEX.md` | 入口导航 | 14KB / 12KB / 4KB | AI-INDEX ≤3KB |
| 其他 9 仓活动 md 总量 | 不含 archive/证据 | 见 `scripts/doc_budget.py` `OTHER_ACTIVE_MD_CAPS` | 逐步下降 |

> 归档不设上限；`docs/l9.5` 证据、轮报告、台账、19 全本属于按需/证据面，不计入入口预算。

## 3. 自动机制（不再依赖人工清理）
1. **每轮写文档**（主线 b29 工具）：
   - 轮报告/台账写完整证据；
   - 17/Gate 只插 1 条短 bullet（≤约 250 字符，含 cycle/round/批/tests/miscompile/报告指针）；
   - 21 只追加 1 个短 section（标题 + 1–2 行 + 报告/台账指针）；
   - KNOWN_PITFALLS 只插 1 条短 P（标题 + 报告/探针 + 1–2 行关键点）；
   - HANDOFF ≤4KB；manifest 只保留当前/上一 cycle；AGENTS 不堆历史。
2. **每轮追加后运行滚动归档**（幂等，无超窗即 no-op）：
   ```powershell
   python scripts/trim_docs.py
   ```
   - 17/Gate 超出最近 20 条 bullet → 旧的按原顺序移入 `docs/l9.5/archive/round-logs/17-rounds.md` / `Gate-rounds.md`；
   - 21 超出最近 10 section → 旧的移入 `docs/l9.5/archive/round-logs/21-sections.md`；
   - KNOWN_PITFALLS 超出最近 10 条 P → 旧的移入 `docs/l9.5/archive/round-logs/known-pitfalls.md`；P-01..P-24 摘要与当前最新锚点保留。
   - 归档是原文追加，证据不删；归档不进入默认读集。
3. **提交前硬检查**（每轮/每次收口/文档批改后）：
   ```powershell
   python scripts/doc_budget.py            # 主仓
   python scripts/doc_budget.py --all      # 加查其余 9 仓入口与活动 md
   ```
   - 超硬上限 → **退出码 1，禁止提交**；先归档/trim/压缩，再提交；
   - 同时检查锚点结构（AGENTS 接管行、HANDOFF marker、KP P 锚点、17/Gate 最新 round bullet）。
   - b29 的 `commit_round.py` / `round_docs.py` / close 脚本须调用以上两条命令；Lead 在每次收口与文档批改后运行 `--all`。
4. **周期收口**（每 40 轮/大版本节点）：主线收口脚本保持精简增量（不再往 AGENTS/HANDOFF 堆历史检查点）；旧 cycle 的 manifest 字段/17/Gate 旧 bullet 自动进 archive；不新增定时任务/不额外跑 CI（当前 $0、schedule 0 不变）。

## 4. 人工介入只剩什么
- 仅在 `doc_budget.py` FAIL 或需改变预算/窗口/归档策略时介入；正常轮次无需清理。
- 新增规范/决策：写 19 + 必要时更新速查/AGENTS 摘要；不要复制进多份入口。
- 新仓库：补 `AI-INDEX.md`，并把它加入 `scripts/doc_budget.py` 的 `OTHER_REPOS` 预算表。
- 需要临时破例（如某文档必须暂时较长）：Lead 记录原因与回收时点（写入 19 D 记录），完成后再降回预算。

## 5. 例外与红线
- 不删证据、不降质量、不 P0 waiver、不改 Gate/1.0 清单；归档保留全文。
- 不以"省 token"为由跳过全量门/CI/复核/verify/L2。
- 不在入口文件堆历史；详细内容放 19/轮报告/台账/archive。
- 用户不需要再手动喊"清理"；若发现预算告警或入口超限，先跑 trim/归档并报告，而不是等下一次大扫除。
