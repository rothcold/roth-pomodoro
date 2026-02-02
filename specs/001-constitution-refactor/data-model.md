# Data Model: Constitution Refactor

**Feature**: 001-constitution-refactor  
**Date**: 2026-02-03

## 实体定义

### Settings

用户配置，控制番茄钟的时间参数。

| 字段 | 类型 | 约束 | 说明 |
|------|------|------|------|
| work_seconds | u32 | > 0 | 工作时长（秒） |
| short_break_seconds | u32 | > 0 | 短休息时长（秒） |
| long_break_seconds | u32 | > 0 | 长休息时长（秒） |
| long_break_every | u32 | > 0 | 每 N 个番茄钟后长休息 |

**验证规则**:
- 所有字段必须 > 0
- 默认值: work=1500s, short_break=300s, long_break=900s, long_break_every=4

**状态转换**: 无（纯数据结构）

---

### SettingsDraft

设置界面的临时输入状态，用于表单验证。

| 字段 | 类型 | 说明 |
|------|------|------|
| work_minutes | String | 用户输入的工作分钟数 |
| short_break_minutes | String | 用户输入的短休息分钟数 |
| long_break_minutes | String | 用户输入的长休息分钟数 |
| long_break_every | String | 用户输入的长休息间隔 |

**验证规则**:
- `parse()` 方法将 String 转换为 Settings
- 任何字段解析失败或为 0 时返回 None

---

### TimerState (隐含在 PomodoroTimer 中)

定时器运行状态。

| 字段 | 类型 | 说明 |
|------|------|------|
| time_left | u32 | 剩余秒数 |
| end_time | Option<Instant> | 计时结束时刻 |
| is_running | bool | 是否正在计时 |
| started | bool | 是否已开始（用于区分暂停和未开始） |
| is_work_period | bool | 当前是否为工作阶段 |
| work_periods | u32 | 当前周期内已完成的工作数 |
| completed_pomodoros | u32 | 总完成番茄数（持久化） |

**状态转换**:

```
[未开始] --StartStop--> [运行中]
[运行中] --StartStop--> [暂停]
[暂停]   --StartStop--> [运行中]
[运行中] --Tick(time_left=0)--> [未开始] (切换工作/休息)
[任意]   --Reset--> [未开始]
```

---

### AudioCommand

音频线程命令。

| 变体 | 说明 |
|------|------|
| Alarm | 播放提示音 |
| Stop | 停止播放 |

---

### Screen

当前显示的界面。

| 变体 | 说明 |
|------|------|
| Timer | 定时器主界面 |
| Settings | 设置界面 |

## 关系图

```
┌─────────────────────────────────────────────────────────┐
│                    PomodoroTimer                        │
├─────────────────────────────────────────────────────────┤
│ - settings: Settings          ←──── 从 db 加载         │
│ - settings_draft: SettingsDraft    (编辑时的临时状态)  │
│ - screen: Screen                                        │
│ - audio_sender: Sender<AudioCommand>                    │
│ - [timer state fields...]                               │
└─────────────────────────────────────────────────────────┘
         │                              │
         │ load/save                    │ send
         ▼                              ▼
┌─────────────────┐           ┌─────────────────────────┐
│   SQLite DB     │           │   Audio Thread          │
│ (app_settings)  │           │ (OutputStream + Sink)   │
│ (app_counters)  │           └─────────────────────────┘
└─────────────────┘
```

## 数据库 Schema

### app_settings

```sql
CREATE TABLE app_settings (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    work_seconds INTEGER NOT NULL,
    short_break_seconds INTEGER NOT NULL,
    long_break_seconds INTEGER NOT NULL,
    long_break_every INTEGER NOT NULL
);
```

### app_counters

```sql
CREATE TABLE app_counters (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    completed_pomodoros INTEGER NOT NULL
);
```

**约束**: 两个表都只有一行（id=1），使用 `CHECK (id = 1)` 强制单例。

## Trait 抽象（新增）

### AudioPlayer Trait

```rust
pub trait AudioPlayer: Send + 'static {
    fn play_alarm(&self);
    fn stop(&self);
}
```

### SettingsStore Trait

```rust
pub trait SettingsStore {
    fn load_settings(&self) -> Settings;
    fn save_settings(&self, settings: &Settings);
    fn load_completed_pomodoros(&self) -> u32;
    fn save_completed_pomodoros(&self, count: u32);
}
```

这些 trait 允许在测试中使用 mock 实现，而生产代码使用真实的 Rodio 和 SQLite 实现。
