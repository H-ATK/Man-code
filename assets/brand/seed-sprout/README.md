# 种子 / 彼岸花（Lycoris）— Man 品牌设计资产

> 2026-12-24 用户请求：“帮我生成个种子发芽的图片” → 简化/去土去叶/芽改短 → “算了不要发芽了。就只保留种子。种子换个类型。这个种子不好看” → 四选一 → **“彼岸花种子”**。
> 当前方向：**只保留种子、不要芽/土/叶；彼岸花（石蒜）种子**。
> **2026-12-24 用户选定：彼岸花种子作为 Man 语言图标（D153）**；正式图标集在 `../man-icon/`（man-icon.ico / 各尺寸 PNG），本目录保留设计源与迭代稿。仅设计资产，未接入构建/安装器/快捷方式/编辑器；不发布。

## 当前主推：彼岸花种子

| 文件 | 说明 |
|---|---|
| `seed-lycoris-1024.png` | **主图**（1024×1024，纯白底）：黑玉色近球形种子 + 彼岸花红晕 + 浅色种脐；无芽/土/叶/根 |
| `seed-lycoris-icon-1024.png` | **透明底图标**（同构图） |
| `seed-lycoris-icon-512/256/128/64.png` | 透明底预缩 |
| `seed-lycoris-512.png` / `seed-lycoris-256.png` | 主图预缩 |
| `seed-lycoris.svg` / `seed-lycoris-icon.svg` | 矢量源 |

### 设计依据

- 石蒜（Lycoris radiata，彼岸花）种子：**近球形/扁球形，直径约 5–7mm，成熟后黑色/深褐、有光泽**（参见 [石蒜 Lycoris radiata](http://www.iplant.cn/fsz/info/Lycoris%20radiata#1)、[彼岸花种子特征](https://www.lvcaod.com/cjwt/85074.html#1)）。
- 造型：黑玉/黑紫近球形；一条柔和的**彼岸花红晕**作下缘反光；浅色**种脐**；少量高光与细微起伏；无其他元素。
- 配色：黑紫 `#110C10 → #4A2B38`；红晕 `#D6586E → #8F2C43`；种脐 `#F3E2C2 → #C9AC80`。

## 其他种子候选（保留）

- 向日葵：`seed-sunflower-1024.png` / `.svg`
- 咖啡豆：`seed-coffee-1024.png` / `.svg`
- 西瓜子：`seed-watermelon-1024.png` / `.svg`
- 南瓜子：`seed-pumpkin-1024.png` / `.svg`
- 四选一预览：`seed-options-preview.png`

## 早期发芽版本（保留对照）

- 芽尖版 `seed-sprout-tip-*`；极简版 `seed-sprout-minimal-*`；简化版 `seed-sprout-simple-*`；细节版 `seed-sprout-*`。

## 生成/复现

- 矢量源：`seed-lycoris.svg`、`seed-lycoris-icon.svg`；PNG 由 Edge headless 渲染（1024）；预缩由 Pillow LANCZOS 生成。
- 仅 `assets/brand/seed-sprout/` 本地设计资产；未提交/未发布。
