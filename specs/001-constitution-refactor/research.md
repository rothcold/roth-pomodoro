# Research: Constitution Refactor

**Feature**: 001-constitution-refactor  
**Date**: 2026-02-03  
**Status**: Complete

## 研究任务

### 1. Rust 错误处理最佳实践

**决策**: 使用 `Result<T, E>` 和 `Option<T>` 进行显式错误处理，配合 `?` 操作符传播错误。

**理由**:
- Rust 标准库和生态系统的惯用方式
- 编译时强制处理错误，避免运行时崩溃
- `?` 操作符使错误传播简洁且可读

**考虑的替代方案**:
- `anyhow` crate: 适合应用程序级错误处理，但对于本项目规模过重
- `thiserror` crate: 适合库开发，本项目暂不需要自定义错误类型
- 直接使用标准库: ✅ 选择此方案，足够简单且符合 YAGNI 原则

**实施策略**:
```rust
// 之前 (不安全)
let conn = Connection::open(path).unwrap();

// 之后 (安全)
let conn = Connection::open(path).ok()?;
// 或在顶层函数中
let conn = match Connection::open(path) {
    Ok(c) => c,
    Err(e) => {
        eprintln!("Database error: {}", e);
        return Settings::default();
    }
};
```

### 2. Rust 单元测试策略

**决策**: 使用内联 `#[cfg(test)]` 模块进行单元测试，`tests/` 目录进行集成测试。

**理由**:
- 内联测试可以访问私有函数，便于细粒度测试
- 集成测试验证模块间交互
- 符合 Rust 社区标准实践

**考虑的替代方案**:
- 仅使用 `tests/` 目录: 无法测试私有函数
- 使用 `#[test]` 在源文件中: 会增加编译时间
- 使用 proptest 进行属性测试: ✅ 计划在后续迭代中添加

**测试命名约定**:
```rust
#[test]
fn test_settings_parse_valid_input_returns_settings() { ... }

#[test]
fn test_settings_parse_zero_value_returns_none() { ... }
```

### 3. Rodio 音频流复用

**决策**: 在应用启动时创建单个 `OutputStream`，通过 channel 发送播放命令。

**理由**:
- `OutputStream` 创建成本高，应该复用
- 当前代码在 `process_audio_command` 中每次播放都创建新的 `OutputStream`
- 使用 channel 模式可以解耦 UI 线程和音频线程

**考虑的替代方案**:
- 每次播放创建新流: ❌ 当前方案，性能差
- 使用全局静态变量: ❌ 不符合 Rust 惯用风格
- 使用 `Arc<Mutex<>>` 共享: 可行但增加复杂性
- Channel + 专用线程: ✅ 选择此方案，已有基础结构

**实施策略**:
```rust
// 在音频线程中保持 OutputStream 存活
thread::spawn(move || {
    let (_stream, stream_handle) = rodio::OutputStream::try_default()
        .expect("Audio initialization"); // 仅在启动时允许 panic
    
    loop {
        if let Ok(command) = receiver.recv() {
            // 使用已有的 stream_handle 播放
            process_audio_command(command, &stream_handle);
        }
    }
});
```

### 4. 数据库测试策略

**决策**: 使用内存数据库 (`:memory:`) 进行测试，通过依赖注入传递连接。

**理由**:
- 内存数据库速度快，测试隔离性好
- 不会污染用户数据
- Rusqlite 原生支持

**考虑的替代方案**:
- 使用临时文件: 需要清理，速度较慢
- Mock 数据库: 过度工程
- 内存数据库: ✅ 选择此方案

**实施策略**:
```rust
// 生产代码
pub fn load_settings_with_conn(conn: &Connection) -> Settings { ... }

// 测试代码
#[test]
fn test_load_settings_returns_default_when_empty() {
    let conn = Connection::open_in_memory().unwrap();
    init(&conn).unwrap();
    let settings = load_settings_with_conn(&conn);
    assert_eq!(settings, Settings::default());
}
```

### 5. Trait 抽象设计

**决策**: 为音频播放和数据库操作定义 trait，便于测试时替换实现。

**理由**:
- 符合宪法原则 II (Modular Architecture)
- 便于单元测试中使用 mock 实现
- 不增加运行时开销（Rust trait 是零成本抽象）

**考虑的替代方案**:
- 直接调用: ❌ 当前方案，难以测试
- 函数指针: 不够类型安全
- Trait 对象: 有运行时开销
- 泛型 + trait bound: ✅ 选择此方案，零成本抽象

**实施策略**:
```rust
pub trait AudioPlayer {
    fn play_alarm(&self);
    fn stop(&self);
}

pub trait SettingsStore {
    fn load(&self) -> Settings;
    fn save(&self, settings: &Settings);
}

// 测试时使用 mock
struct MockAudioPlayer {
    play_count: Cell<u32>,
}

impl AudioPlayer for MockAudioPlayer {
    fn play_alarm(&self) {
        self.play_count.set(self.play_count.get() + 1);
    }
    fn stop(&self) {}
}
```

## 技术决策总结

| 领域 | 决策 | 依赖 |
|------|------|------|
| 错误处理 | 标准库 Result/Option | 无新增 |
| 单元测试 | 内联 #[cfg(test)] | 无新增 |
| 属性测试 | proptest (后续) | proptest (可选) |
| 音频复用 | Channel + 单例 OutputStream | 无新增 |
| 数据库测试 | 内存数据库 | 无新增 |
| 模块抽象 | Trait + 泛型 | 无新增 |

**结论**: 所有技术决策均使用标准库或现有依赖，不引入新的外部依赖，符合宪法原则 V (Simplicity & YAGNI)。
