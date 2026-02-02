# Implementation Plan: Constitution Refactor

**Branch**: `001-constitution-refactor` | **Date**: 2026-02-03 | **Spec**: [spec.md](./spec.md)
**Input**: Feature specification from `/specs/001-constitution-refactor/spec.md`

## Summary

按照项目宪法 v1.0.0 改造现有代码，主要目标：
1. **错误处理**: 消除所有 `unwrap()`/`expect()` 调用，使用 `Result`/`Option` 优雅处理错误
2. **测试覆盖**: 为 settings、db 模块添加单元测试，覆盖率 ≥ 80%
3. **性能优化**: 复用音频流资源，避免热路径中重复创建
4. **模块化**: 通过 trait 抽象音频和数据库依赖，便于测试

## Technical Context

**Language/Version**: Rust 2024 edition  
**Primary Dependencies**: Iced 0.14 (GUI), Rodio 0.20 (音频), Tokio 1.x (异步), Rusqlite 0.32 (数据库)  
**Storage**: SQLite (本地文件 `~/.local/share/roth-pomodoro/roth-pomodoro.sqlite`)  
**Testing**: cargo test, 计划添加 proptest 用于属性测试  
**Target Platform**: Windows/Linux/macOS 桌面应用  
**Project Type**: Single project (桌面 GUI 应用)  
**Performance Goals**: UI 60fps, 定时器更新 < 1ms, 启动 < 2s  
**Constraints**: 内存 < 100MB, 空闲 CPU < 1%  
**Scale/Scope**: 单用户本地应用, ~1000 行代码, 2 个主要界面

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| 原则 | 检查项 | 当前状态 | 目标状态 |
|------|--------|----------|----------|
| I. Rust Idiomatic Code | 无生产代码 unwrap/expect | ❌ 存在多处 | ✅ 全部消除 |
| I. Rust Idiomatic Code | Clippy 检查通过 | ⚠️ 未验证 | ✅ 通过 |
| II. Modular Architecture | 依赖通过 trait 抽象 | ❌ 直接调用 | ✅ trait 抽象 |
| III. Test Coverage | 核心逻辑覆盖率 ≥ 80% | ❌ ~0% | ✅ ≥ 80% |
| IV. Performance First | 资源复用 | ❌ 重复创建音频流 | ✅ 复用 |
| V. Simplicity & YAGNI | 函数 ≤ 50 行 | ⚠️ 部分超标 | ✅ 全部合规 |

**门控评估**: 当前代码存在多项违规，本特性的目标正是修复这些违规。

## Project Structure

### Documentation (this feature)

```text
specs/001-constitution-refactor/
├── plan.md              # This file
├── research.md          # Phase 0: 错误处理和测试策略研究
├── data-model.md        # Phase 1: 实体和状态模型
├── quickstart.md        # Phase 1: 开发快速入门
├── contracts/           # Phase 1: 模块接口契约
└── tasks.md             # Phase 2: 实施任务列表
```

### Source Code (repository root)

```text
src/
├── main.rs              # 应用入口
├── pomodoro_timer.rs    # 定时器 UI 和状态管理 (需重构)
├── settings.rs          # 设置数据结构
├── db.rs                # 数据库操作 (需添加测试)
└── audio.rs             # 音频播放 (需重构为 trait)

tests/                   # 新增测试目录
├── settings_test.rs     # settings 模块单元测试
├── db_test.rs           # db 模块单元测试
└── timer_state_test.rs  # 定时器状态转换测试
```

**Structure Decision**: 保持现有单项目结构，新增 `tests/` 目录存放集成测试。模块内测试使用 `#[cfg(test)]` 内联。

## Complexity Tracking

本特性不引入额外复杂性，目标是简化和规范化现有代码。
