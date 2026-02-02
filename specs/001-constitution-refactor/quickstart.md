# Quickstart: Constitution Refactor

**Feature**: 001-constitution-refactor  
**Date**: 2026-02-03

## 开发环境设置

### 前置条件

- Rust 2024 edition (rustup default nightly 或 stable 1.85+)
- 音频设备（用于测试提示音，可选）

### 克隆和构建

```bash
git clone <repo-url>
cd roth-pomodoro
git checkout 001-constitution-refactor

# 构建
cargo build

# 运行测试
cargo test

# 运行应用
cargo run
```

### 代码检查

在提交前运行：

```bash
# 格式化检查
cargo fmt --check

# Clippy 检查（必须通过）
cargo clippy -- -D warnings

# 运行所有测试
cargo test
```

## 项目结构

```
src/
├── main.rs              # 应用入口
├── pomodoro_timer.rs    # 定时器 UI 和状态管理
├── settings.rs          # 设置数据结构
├── db.rs                # 数据库操作
└── audio.rs             # 音频播放

specs/001-constitution-refactor/
├── spec.md              # 特性规格
├── plan.md              # 实施计划
├── research.md          # 技术研究
├── data-model.md        # 数据模型
├── contracts/           # 模块接口契约
│   ├── audio_player.rs
│   └── settings_store.rs
└── quickstart.md        # 本文件
```

## 开发任务概览

### P1: 错误处理 (优先级最高)

**目标**: 消除所有 `unwrap()`/`expect()` 调用

**关键文件**:
- `src/pomodoro_timer.rs` - 音频初始化、channel 发送
- `src/db.rs` - 数据库连接和查询

**模式**:
```rust
// 之前
let conn = Connection::open(path).unwrap();

// 之后
let conn = Connection::open(path).ok()?;
// 或
let Some(conn) = Connection::open(path).ok() else {
    return Settings::default();
};
```

### P2: 测试覆盖

**目标**: settings 和 db 模块覆盖率 ≥ 80%

**添加测试位置**:
- `src/settings.rs` - 添加 `#[cfg(test)]` 模块
- `src/db.rs` - 添加 `#[cfg(test)]` 模块，使用内存数据库

**测试命名**:
```rust
#[test]
fn test_<function>_<scenario>_<expected>() { ... }
```

### P3: 性能优化

**目标**: 音频流复用

**关键修改**:
- `src/pomodoro_timer.rs` 中的 `process_audio_command` 函数
- 将 `OutputStream` 创建移到线程启动时，而非每次播放时

### P4: 模块化

**目标**: 通过 trait 抽象依赖

**参考契约**:
- `contracts/audio_player.rs` - AudioPlayer trait
- `contracts/settings_store.rs` - SettingsStore trait

## 验证检查清单

完成开发后验证：

- [ ] `cargo fmt --check` 通过
- [ ] `cargo clippy -- -D warnings` 通过
- [ ] `cargo test` 全部通过
- [ ] 生产代码无 `unwrap()`/`expect()`
- [ ] settings 模块有单元测试
- [ ] db 模块有单元测试
- [ ] 应用在无音频设备时不崩溃
- [ ] 应用在数据库不可用时使用默认设置

## 常见问题

### Q: 如何测试数据库代码？

使用内存数据库：
```rust
let conn = Connection::open_in_memory().unwrap(); // 测试中允许 unwrap
```

### Q: 如何测试音频代码？

使用 mock 实现：
```rust
use crate::contracts::audio_player::mock::MockAudioPlayer;

let player = MockAudioPlayer::new();
player.play_alarm();
assert_eq!(player.play_count.load(Ordering::SeqCst), 1);
```

### Q: Clippy 报告 "unnecessary unwrap" 怎么办？

这正是我们要修复的！将 `unwrap()` 替换为：
- `?` 操作符（如果函数返回 Result/Option）
- `unwrap_or_default()` 或 `unwrap_or(fallback)`
- `if let Some(x) = ...` 或 `match`
