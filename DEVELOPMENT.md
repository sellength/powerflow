# Powerflow Liquid 开发文档

本文档用于说明当前 Powerflow Liquid / Powerflow 2.0 分支的项目来源、技术栈、架构、核心模块、数据口径、运行方式和后续维护注意事项。适合在发布到 GitHub 前作为项目说明、开发交接和后续重构参考。

## 1. 项目来源与署名

本项目是在开源项目 Powerflow 的基础上进行分析、重构和 UI 改造的本地 macOS 电源分析工具。

- 原始项目：Powerflow
- 原作者/仓库：`lzt1008/powerflow`
- 原始仓库地址：`https://github.com/lzt1008/powerflow`
- 原始许可：MIT License
- 当前维护者：`sellength`
- 当前正式版本：`1.0.2`
- 当前改造方向：Powerflow 2.0 / Powerflow Liquid，聚焦本地 Mac 电池、电源、功耗分析

发布到 GitHub 时建议保留以下信息：

1. 在 README 中说明本项目基于 `lzt1008/powerflow` 改造。
2. 保留原始 MIT License，并在新增说明中标注本分支的改造内容。
3. 如果未来改名为 Powerflow Liquid，应明确它是一个 fork / derivative project，而不是原项目官方版本。
4. About/README 中建议使用 `Maintained and redesigned by sellength. Based on Powerflow by lzt1008.` 的署名结构，避免误写成原作者共同维护当前分支。

## 2. 产品定位

Powerflow Liquid 是一个本地 macOS 电源分析工具，不再把 v2.0 的重点放在 iPhone、iPad、远程设备或生态外设监控上。

当前目标：

- 显示本机 Mac 的实时电源状态
- 展示放电 / 充电 / 插电满电三种状态
- 解释当前功耗来自哪些部分
- 显示电池健康度，并尽量与 macOS 系统显示保持一致
- 记录当前和上一次充放电电量曲线
- 展示实时功耗历史曲线和可选叠加图层
- 展示估算的 Top Energy Consumers

当前明确不做：

- 不做 iPhone / iPad / Apple Watch / AirPods 监控 UI
- 不做远程设备仪表盘
- 不做 AlDente 式充电限制控制
- 不使用 SMC hack 或私有框架控制最大充电百分比
- 不把残差功耗伪装成真实硬件传感器

## 3. 技术栈

### 3.1 桌面框架

- Tauri 2.11.x
- Rust 后端
- Vue 3 前端
- Vite 构建
- pnpm 包管理

当前前后端 Tauri 版本需要保持同一主/次版本系列：

- 前端 `@tauri-apps/api` / `@tauri-apps/cli`：2.11.x
- Rust `tauri`：2.11.2
- Rust `tauri-build`：2.6.2

如果未来升级 Tauri，必须同时检查 `package.json`、`pnpm-lock.yaml`、`src-tauri/Cargo.toml` 和 `Cargo.lock`，避免前端 NPM 包与 Rust crate 出现 `Found version mismatched Tauri packages`。

### 3.2 前端

- Vue 3 Composition API
- TypeScript
- Tailwind CSS
- Radix Vue / Radix Icons
- lucide-vue-next 图标
- Unovis 图表
- Vue Router
- VueUse
- Number Flow
- vue-i18n

### 3.3 后端

- Rust 2021
- Tauri commands / events
- Specta / tauri-specta 生成 TypeScript 类型
- tokio 异步运行时
- sqlx + SQLite
- macOS IOKit / SMC 相关读取逻辑
- `system_profiler SPPowerDataType -json` 用于读取 macOS 电池健康相关系统信息
- `ps` 命令用于估算 Top Energy Consumers

### 3.4 本地数据

项目目前有两类历史数据：

1. SQLite 数据库里的旧版 Charging History
2. 前端内存和 localStorage 中的新版 dashboard 轻量记录

旧版 Charging History 暂时保留，但顶部入口已移除。新版首页使用自己的实时图表和充放电 session 记录。

## 4. 项目结构

```text
.
├── crates/
│   └── tpower/                 # 底层电源/电池数据读取与规范化 crate
├── src-tauri/                  # Tauri Rust 应用层
│   ├── src/
│   │   ├── lib.rs              # Tauri 初始化、命令注册、Specta 导出
│   │   ├── local.rs            # 本地 Mac 数据读取和规范化
│   │   ├── process_energy.rs   # Top Energy Consumers 估算
│   │   ├── history.rs          # 旧版充电历史记录
│   │   ├── database.rs         # SQLite 存储
│   │   ├── device.rs           # 远程/移动设备相关旧代码
│   │   ├── menu.rs             # 菜单
│   │   └── tray_icon.rs        # 菜单栏图标
│   └── migrations/             # SQLite migrations
├── src/
│   ├── components/
│   │   ├── power/              # Powerflow 2.0 dashboard 模块
│   │   ├── chart/              # 图表 tooltip 等
│   │   ├── ui/                 # 通用 UI 组件
│   │   └── history/            # 旧版历史详情组件
│   ├── composables/            # 前端状态与数据组合函数
│   ├── pages/                  # 页面
│   ├── bindings.ts             # Specta 生成的 TS bindings
│   └── main.ts                 # Vue Router 入口
├── package.json
├── vite.config.ts
└── docs/
    └── DEVELOPMENT.md
```

## 5. 架构概览

```text
macOS sensors / commands
        |
        v
crates/tpower
  - SMC / IOKit / provider
  - canonical units
  - battery health interpreter
        |
        v
src-tauri/src/local.rs
  - local Mac snapshot
  - system_profiler battery health merge
  - NormalizedResource compatibility
        |
        v
Tauri event: powerTickEvent
        |
        v
src/composables/usePower.ts
  - current power state
  - rolling statistics
  - charge/discharge sessions
        |
        v
Vue dashboard components
  - Energy Status
  - Power Flow
  - Battery Health
  - Top Energy Consumers
  - History
```

## 6. 核心数据模型

### 6.1 NormalizedResource

`NormalizedResource` 是当前前后端兼容的主要数据结构。它来自原项目，并被继续保留以避免大规模 UI 迁移。

常见字段包括：

- `systemLoad`
- `systemIn`
- `batteryPower`
- `batteryLevel`
- `brightnessPower`
- `heatpipePower`
- `efficiencyLoss`
- `isCharging`
- `externalConnected`
- `timeRemain`
- `batteryHealth`

### 6.2 Canonical unit model

新增的 canonical unit tracer bullet 位于 `crates/tpower/src/model.rs`、`crates/tpower/src/power.rs` 等文件中。

核心概念：

- `Unit`
- `UnitValue`
- watts
- milliwatts
- percent
- mAh
- Celsius
- cycle count

目标是避免 UI 或业务逻辑中出现重复单位换算，例如 `efficiencyLoss` 被二次除以 1000。

### 6.3 BatteryHealthSnapshot

电池健康度由后端解释，不再由 UI 直接计算 `maxCapacity / designCapacity * 100` 并当作系统健康度展示。

当前显示策略：

- `Maximum Capacity`：优先使用 macOS 系统电池健康信息中的最大容量百分比
- `Battery Condition`：优先使用 macOS 系统电池健康状态，例如 Normal
- `Cycle Count`：循环次数
- `Temperature`：温度

Raw capacity ratio 已从 UI 删除，因为 Apple 售后和系统设置更关注系统显示的 Maximum Capacity / Battery Condition。

## 7. 电源状态模型

前端统一使用 `PowerMode`：

```ts
type PowerMode = 'battery' | 'charging' | 'charged'
```

判断规则：

```text
externalConnected == false
  -> battery

externalConnected == true && isCharging == true
  -> charging

externalConnected == true && isCharging == false
  -> charged
```

重要原则：

- watts 不参与主状态判断
- 电流不参与主状态判断
- 电池百分比变化不参与主状态判断
- 曲线数据刷新不参与主状态判断
- 功率数据只用于展示数值和趋势

## 8. Energy Status 模块

文件：

- `src/components/power/EnergyStatusPanel.vue`
- `src/components/power/MetricTile.vue`
- `src/components/power/BatteryDischargeTile.vue`

### 8.1 当前展示

Energy Status 当前固定为四个实时卡片：

1. Screen
2. SoC
3. System
4. Battery level / charge-discharge session

### 8.2 Screen

显示屏幕功耗。

当前口径：

- 使用 `brightnessPower`
- 如果来源不是直接硬件传感器，应视为 estimated

### 8.3 SoC

显示 SoC 相关功耗。

SoC 包含：

- CPU
- GPU
- ANE
- Media Engine
- ISP
- Secure Enclave
- Apple Silicon package 内部单元

当前数据可能来自 `heatpipePower` 或系统估算值，因此 UI 文案保持为 estimate。

### 8.4 System

显示除 Screen 和 SoC 之外的系统功耗残差。

计算：

```text
System = Battery Output - Screen - SoC
```

如果小于 0，应 clamp 到 0 或显示 unavailable，不显示负数。

### 8.5 BatteryDischargeTile

此卡片现在同时支持：

- 当前放电
- 上一次放电
- 当前充电
- 上一次充电
- 插电满电/暂停时的 idle 状态

## 9. 充放电 Session 记录

文件：

- `src/composables/usePower.ts`

新增统一记录：

```ts
currentDischargeSession
lastDischargeSession
currentChargeSession
lastChargeSession
```

规则：

- 放电时写入 `currentDischargeSession`
- 插电后当前放电结束，转入 `lastDischargeSession`
- 充电时写入 `currentChargeSession`
- 充电结束、满电或拔电后转入 `lastChargeSession`
- 每个 session 最多 300 个采样点
- 只保留当前和上一次
- 下一次新的 session 会覆盖更旧数据
- 不会无限增长

存储位置：

- `localStorage`
- key: `powerflow.dischargeSessions.v1`

说明：key 名称沿用旧放电记录名称以兼容已有数据，内部已扩展为同时保存充电和放电 session。

## 10. Power Flow 模块

文件：

- `src/components/power/PowerFlowDiagram.vue`

Power Flow 是首页的主要解释型模块，用来表达电力从哪里来、流向哪里。

### 10.1 battery 模式

结构：

```text
Battery Total Output
├── Screen
├── SoC
└── System
```

UI 规则：

- 左侧主卡：Battery Total Output
- 中间：关系线 / flow lines
- 右侧：Screen、SoC、System
- 右侧子项显示 watts 和百分比
- Battery Total Output 显示 Estimated Runtime、Consumption Level、Primary Consumer

### 10.2 charging 模式

结构：

```text
Adapter Input
├── System Use
└── Battery Charging
```

### 10.3 charged 模式

结构：

```text
Adapter Input
└── System Use
```

已满或充电暂停时，不再把 Battery Charging 作为主要分支。

### 10.4 Power Loss

Power Loss 已不再作为首页核心指标。

原因：

```text
Power Loss = Adapter Input - System Use - Battery Flow
```

它本质是残差，可能来自：

- 采样不同步
- SMC 刷新延迟
- 传感器误差
- 适配器转换损耗
- 电池充电控制器损耗
- 四舍五入

因此不应让用户误以为它是某个真实耗电子项。

## 11. Battery Health 模块

文件：

- `src/components/power/BatteryHealthPanel.vue`
- `crates/tpower/src/health.rs`
- `crates/tpower/src/model.rs`
- `src-tauri/src/local.rs`

当前展示：

- Maximum Capacity
- Battery Condition
- Cycle Count
- Temperature

数据原则：

- 系统 Maximum Capacity 优先
- 系统 Battery Condition 优先
- Raw ratio 不展示
- 不把 `maxCapacity / designCapacity` 伪装成 Apple 官方健康度

后端会尝试读取：

```text
system_profiler SPPowerDataType -json
```

并解析其中的电池健康字段。

## 12. Top Energy Consumers 模块

文件：

- `src/components/power/PowerComponentsPanel.vue`
- `src-tauri/src/process_energy.rs`
- `src-tauri/src/lib.rs`

当前实现是估算版，不是 Apple Activity Monitor 的官方 Energy Impact。

数据来源：

```text
ps -axo pid=,pcpu=,pmem=,comm= -r
```

估算公式：

```text
energyImpact = cpuPercent + memoryPercent * 0.15
```

显示规则：

- 首页只显示 Top 5
- 展示进程名、CPU、内存、估算 energy impact
- 明确标注 estimated
- 不以 watts 展示

限制：

- 不能精确等同于 Activity Monitor
- 不能代表真实硬件功耗
- 后续如要提升精度，可考虑接入 macOS 能源诊断私有/半公开数据，但需要谨慎评估兼容性和权限风险

## 13. History 模块

文件：

- `src/components/power/PowerHistoryPanel.vue`
- `src/components/ui/chart-line/LineChart.vue`

当前 History 是首页实时功耗趋势图，不是旧版 Charging History 页面。

### 13.1 数据来源

使用 `usePower.ts` 中的 `statistics` 内存数组：

- 最多 300 个点
- 新点进来后旧点被挤掉
- 不写入数据库
- 刷新页面或重启后会清空

### 13.2 默认曲线

battery 模式：

- Battery Output
- 可选 10 min average

非 battery 模式：

- System Total
- 可选 10 min average

### 13.3 Overlay

Add Overlay 当前可选择：

- Screen Power
- SoC/System Power
- Derived System
- 10 min average

10 min average 已改为可开关，因为多图层叠加时强制显示平均线会造成认知混乱。

### 13.4 动画与刷新

History 图表关闭了线条重绘动画，避免每次功率刷新时整条线闪烁。现在只在新增历史点或模式切换时更新图表数据。

## 14. 已移除或隐藏的功能

### 14.1 Charge Limit

Charge Limit 首页模块已移除，组件文件也已删除。

原因：

- macOS 新版本已有系统级 Charge Limit
- 当前没有稳定公开 API 可安全读写系统 Charge Limit
- 不计划做 SMC hack / Private Framework / AlDente 式控制
- 不希望 UI 暗示可以控制系统充电上限

### 14.2 顶部旧 History 按钮

顶部右上角旧 History 按钮已删除。

原因：

- 它打开的是旧版 `/history` 页面
- 旧页面显示旧的 Charging History
- 它和首页新的实时 History 图表不是同一个概念
- 保留入口会让用户困惑

旧页面代码和数据库记录暂时未删除，避免误删用户已有历史。后续可单独做一次数据库和旧页面收敛。

## 15. 后端模块说明

### 15.1 `crates/tpower`

职责：

- 底层传感器读取
- SMC / IOKit 数据处理
- 电源数据规范化
- canonical unit 类型
- battery health interpreter
- power unit tests

关键文件：

- `src/lib.rs`
- `src/provider/mod.rs`
- `src/provider/remote.rs`
- `src/model.rs`
- `src/power.rs`
- `src/health.rs`
- `src/power_source.rs`
- `tests/*`

### 15.2 `src-tauri/src/local.rs`

职责：

- 获取本地 Mac power snapshot
- 合并 tpower 输出
- 补充 macOS 系统电池健康数据
- 输出前端兼容的 `NormalizedResource`

### 15.3 `src-tauri/src/process_energy.rs`

职责：

- 获取本机进程列表
- 估算进程 energy impact
- 返回 Top Energy Consumers

### 15.4 `src-tauri/src/history.rs`

旧版充电历史记录模块。

当前状态：

- 仍保留
- 顶部入口已隐藏
- 首页新 History 不依赖它

## 16. 前端模块说明

### 16.1 `MainContent.vue`

首页布局入口。

当前主要区域：

1. Energy Status
2. Power Flow + Battery Health
3. Top Energy Consumers + History

### 16.2 `EnergyStatusPanel.vue`

显示当前最重要的实时指标：

- Screen
- SoC
- System
- Battery charge/discharge tile

### 16.3 `PowerFlowDiagram.vue`

显示电源流向和功耗拆分。

### 16.4 `BatteryHealthPanel.vue`

显示 macOS 系统电池健康信息。

### 16.5 `PowerComponentsPanel.vue`

显示 Top Energy Consumers。

### 16.6 `PowerHistoryPanel.vue`

显示首页实时历史趋势图。

### 16.7 `MetricTile.vue`

通用小指标卡，用于 Energy Status。

### 16.8 `BatteryDischargeTile.vue`

显示当前/上一次放电或充电的电量曲线。

## 17. 运行方式

项目使用 pnpm。

安装依赖：

```bash
pnpm install
```

前端开发：

```bash
pnpm dev
```

Tauri 开发运行：

```bash
pnpm tauri dev
```

前端构建：

```bash
pnpm build
```

Tauri 打包：

```bash
pnpm tauri build
```

Rust 测试：

```bash
cargo test -p tpower
```

Specta 相关检查：

```bash
cargo test -p tpower --features specta
```

macOS clang module cache 检查：

```bash
CLANG_MODULE_CACHE_PATH=$PWD/target/clang-module-cache cargo check
```

## 18. 构建环境注意事项

推荐环境：

- macOS
- Apple Silicon Mac 优先
- Rust stable
- pnpm
- Xcode Command Line Tools

注意：

- 项目依赖 macOS 电源传感器和系统命令，在非 macOS 环境下无法完整运行。
- 部分 SMC / IOKit 数据在不同 macOS 版本、Apple Silicon / Intel 机型上可能不同。
- `system_profiler` 解析字段可能随 macOS 版本变化，需要保留 fallback。
- Tauri 相关 NPM 包和 Rust crate 必须保持同一主/次版本系列。当前已对齐为前端 2.11.x、Rust `tauri` 2.11.2。
- 如果出现 `Found version mismatched Tauri packages`，优先检查 `package.json` 与 `src-tauri/Cargo.toml` 中的 Tauri 和插件版本是否同时升级。
- Codex 沙盒环境可能无法写入 `~/.cargo/git/checkouts` 中的第三方 git 依赖缓存；普通本机终端通常不受此限制。

当前已确认的 Tauri/Rust 侧版本：

```text
tauri                      2.11.2
tauri-build                2.6.2
tauri-plugin-opener        2.5.4
tauri-plugin-fs            2.5.1
tauri-plugin-dialog        2.7.1
tauri-plugin-log           2.8.0
tauri-plugin-notification  2.3.3
tauri-plugin-positioner    2.3.2
tauri-plugin-shell         2.3.5
tauri-plugin-pinia         0.10.3
```

## 19. 数据口径与可信度

### 19.1 measured

直接来自系统或硬件传感器的数据。

例如：

- 电池百分比
- 循环次数
- 部分系统功耗字段

### 19.2 estimated

估算或间接推断的数据。

例如：

- Screen power
- SoC package estimate
- Top Energy Consumers energy impact

### 19.3 derived

由其他数值计算得到。

例如：

```text
System = Battery Output - Screen - SoC
```

### 19.4 unavailable

传感器不存在、字段缺失或数值无效。

原则：

- 不把 unavailable 显示成 0W
- 不把 missing value 当作真实 0
- 不显示负数残差

## 20. 当前限制

1. Top Energy Consumers 是估算，不是 Activity Monitor 官方能耗。
2. Screen / SoC 部分值可能是估算。
3. 首页 History 只保留内存中的最近 300 个点。
4. 充放电 session 使用 localStorage 保存，只保留当前和上一次。
5. 旧版 Charging History 数据库暂时保留但入口隐藏。
6. Charge Limit 已移除，不计划控制系统充电上限。
7. 不同 macOS 版本的电池健康字段可能需要继续适配。

## 21. 后续建议

### 21.1 数据层

- 把 `NormalizedResource` 逐步迁移到 canonical `PowerSnapshot`
- 为每个指标增加 source / confidence / availability
- 将 Screen / SoC / System 的 estimated / derived 口径完全后端化

### 21.2 UI 层

- 给 Overlay 增加更清晰的图层管理
- 为 History 增加时间窗口选择
- 为 Top Energy Consumers 增加进程分组合并
- 增加小窗口适配截图测试

### 21.3 兼容性

- 增加 macOS 版本差异日志
- 增加 Apple Silicon / Intel 传感器能力检测
- 增加缺失字段 fallback 测试

### 21.4 清理旧模块

可以在单独分支处理：

- 删除旧 `/history` 页面
- 删除旧 Charging History database commands
- 删除远程设备 UI 和相关旧代码
- 删除 MobileDevice diagnostics 相关路径

此类改动涉及数据库、路由、Tauri 命令和历史数据，建议不要和 UI 改动混在一个提交中。

## 22. 发布到 GitHub 前检查清单

- [ ] 保留 MIT License
- [ ] README 标注原始项目来源
- [ ] 确认不包含 `node_modules`
- [ ] 确认不包含 `target`
- [ ] 确认不包含 `dist`
- [ ] 确认不包含本地调试缓存
- [ ] 运行 `pnpm build`
- [ ] 运行 `cargo test -p tpower`
- [ ] 检查 `git status --short`
- [ ] 确认不提交个人机器路径、私钥、token

## 23. 当前验证状态

最近一次前端验证：

```text
vue-tsc --noEmit: passed
vite build: passed
```

最近一次后端测试建议在发布前重新运行：

```bash
cargo test -p tpower
```

## 24. 推荐 README 简短描述

```text
Powerflow Liquid is a macOS-only power analysis dashboard based on the original Powerflow project by lzt1008. It focuses on local Mac battery health, charging/discharging state, power flow visualization, estimated component power, process energy impact, and compact history charts.
```

## 25. 推荐提交信息

```text
feat: redesign local mac power dashboard

- add Mac-only Energy Status, Power Flow, Battery Health, Top Energy Consumers, and History panels
- add battery health interpreter and unit normalization tracer bullets
- sync displayed battery health with macOS system diagnostics where available
- add charge/discharge battery level sessions
- remove Charge Limit dashboard module
- hide legacy charging history titlebar entry
```
