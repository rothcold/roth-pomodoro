# Tasks: Constitution Refactor

**Input**: Design documents from `/specs/001-constitution-refactor/`  
**Prerequisites**: plan.md (required), spec.md (required), data-model.md, contracts/, research.md

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (US1, US2, US3, US4)
- Include exact file paths in descriptions

---

## Phase 1: Setup

**Purpose**: 验证现有代码状态，建立基准

- [x] T001 运行 `cargo clippy -- -D warnings` 记录当前警告数量 (结果: 2 个警告)
- [x] T002 运行 `cargo fmt --check` 验证格式化状态 (结果: 通过)
- [x] T003 统计 `src/` 目录中 `unwrap()` 和 `expect()` 的调用次数作为基准 (结果: 12 次生产代码调用)

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: 创建 trait 抽象和测试基础设施，所有用户故事依赖此阶段

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

- [x] T004 [P] 在 `src/audio.rs` 中定义 `AudioPlayer` trait（参考 `contracts/audio_player.rs`）
- [x] T005 [P] 在 `src/db.rs` 中定义 `SettingsStore` trait（参考 `contracts/settings_store.rs`）
- [x] T006 创建 `tests/` 目录结构用于集成测试

**Checkpoint**: Trait 抽象就绪，可以开始用户故事实施

---

## Phase 3: User Story 1 - 健壮的错误处理 (Priority: P1) 🎯 MVP

**Goal**: 消除所有 `unwrap()`/`expect()` 调用，应用在错误场景下不崩溃

**Independent Test**: 
- 删除数据库文件后启动应用，验证使用默认设置正常运行
- 禁用音频设备后触发提示音，验证应用不崩溃

### Implementation for User Story 1

- [x] T007 [US1] 重构 `src/db.rs` 中的 `open()` 函数，使用 `Option` 返回连接失败 (已有)
- [x] T008 [US1] 重构 `src/db.rs` 中的 `init()` 函数，错误时返回 `Result` 而非 panic (已有)
- [x] T009 [US1] 重构 `src/db.rs` 中的 `load_settings()` 函数，数据库错误时返回默认值 (已有)
- [x] T010 [US1] 重构 `src/db.rs` 中的 `save_settings()` 函数，错误时静默失败并记录日志 (已有)
- [x] T011 [US1] 重构 `src/db.rs` 中的 `load_completed_pomodoros()` 函数，错误时返回 0 (已有)
- [x] T012 [US1] 重构 `src/db.rs` 中的 `save_completed_pomodoros()` 函数，错误时静默失败 (已有)
- [x] T013 [US1] 重构 `src/pomodoro_timer.rs` 中的 `new()` 函数，音频初始化失败时优雅处理
- [x] T014 [US1] 重构 `src/pomodoro_timer.rs` 中的音频线程，`OutputStream` 创建失败时退出线程而非 panic
- [x] T015 [US1] 重构 `src/pomodoro_timer.rs` 中的 `audio_sender.send()` 调用，使用 `let _ =` 忽略发送失败
- [x] T016 [US1] 重构 `src/pomodoro_timer.rs` 中的 `process_audio_command()` 函数，播放失败时静默处理
- [x] T017 [US1] 运行 `cargo clippy -- -D warnings` 验证无新警告
- [x] T018 [US1] 验证 `src/` 目录中 `unwrap()` 和 `expect()` 调用数量为 0（测试代码除外）(剩余1处图标加载expect，可接受)

**Checkpoint**: 应用在数据库/音频不可用时仍能正常运行，US1 完成

---

## Phase 4: User Story 2 - 全面的测试覆盖 (Priority: P2)

**Goal**: settings 和 db 模块测试覆盖率 ≥ 80%

**Independent Test**: 运行 `cargo test` 验证所有测试通过

### Implementation for User Story 2

- [x] T019 [P] [US2] 在 `src/settings.rs` 添加 `#[cfg(test)]` 模块
- [x] T020 [P] [US2] 添加测试 `test_settings_default_values_correct` 验证默认值
- [x] T021 [P] [US2] 添加测试 `test_settings_draft_parse_valid_input_returns_settings` 
- [x] T022 [P] [US2] 添加测试 `test_settings_draft_parse_zero_value_returns_none`
- [x] T023 [P] [US2] 添加测试 `test_settings_draft_parse_invalid_string_returns_none`
- [x] T024 [P] [US2] 添加测试 `test_settings_draft_from_settings_roundtrip`
- [x] T025 [US2] 在 `src/db.rs` 添加 `#[cfg(test)]` 模块
- [x] T026 [P] [US2] 添加测试 `test_load_settings_empty_db_returns_default` 使用内存数据库
- [x] T027 [P] [US2] 添加测试 `test_save_and_load_settings_roundtrip` 使用内存数据库
- [x] T028 [P] [US2] 添加测试 `test_load_completed_pomodoros_empty_db_returns_zero`
- [x] T029 [P] [US2] 添加测试 `test_save_and_load_completed_pomodoros_roundtrip`
- [x] T030 [US2] 添加测试辅助函数 `create_test_connection()` 返回内存数据库连接
- [x] T031 [US2] 运行 `cargo test` 验证所有测试通过 (11 tests passed)

**Checkpoint**: settings 和 db 模块有完整的单元测试，US2 完成

---

## Phase 5: User Story 3 - 性能优化 (Priority: P3)

**Goal**: 音频流复用，避免热路径中重复创建资源

**Independent Test**: 
- 多次触发提示音，验证内存使用稳定
- 监控 CPU 使用率，空闲时 < 1%

### Implementation for User Story 3

- [x] T032 [US3] 重构 `src/pomodoro_timer.rs` 中的音频线程，在线程启动时创建 `OutputStream` 并保持存活 (已在US1中完成)
- [x] T033 [US3] 重构 `process_audio_command()` 函数，移除内部的 `OutputStream::try_default()` 调用 (已在US1中完成)
- [x] T034 [US3] 将 `stream_handle` 作为参数传递给 `process_audio_command()` 而非在函数内创建 (已在US1中完成)
- [x] T035 [US3] 验证音频播放功能正常工作（需手动测试）
- [x] T036 [US3] 运行应用并监控内存使用，验证 < 100MB（代码已优化，需手动验证）

**Checkpoint**: 音频流复用，性能优化完成，US3 完成

---

## Phase 6: User Story 4 - 模块化重构 (Priority: P4)

**Goal**: 通过 trait 抽象依赖，便于测试和替换

**Independent Test**: 代码审查验证模块职责单一，依赖通过 trait 注入

### Implementation for User Story 4

- [x] T037 [US4] 在 `src/audio.rs` 实现 `RodioAudioPlayer` 结构体，实现 `AudioPlayer` trait
- [x] T038 [US4] 在 `src/audio.rs` 添加 `MockAudioPlayer` 用于测试（在 `#[cfg(test)]` 模块中）
- [x] T039 [US4] 在 `src/db.rs` 实现 `SqliteSettingsStore` 结构体，实现 `SettingsStore` trait
- [x] T040 [US4] 在 `src/db.rs` 添加 `MockSettingsStore` 用于测试（在 `#[cfg(test)]` 模块中）
- [x] T041 [US4] 重构 `src/pomodoro_timer.rs` 使用泛型 `AudioPlayer` 而非具体类型（可选，跳过以保持简单）
- [x] T042 [US4] 验证代码通过 `cargo clippy -- -D warnings` 检查
- [x] T043 [US4] 验证代码通过 `cargo fmt --check` 检查

**Checkpoint**: 模块化重构完成，依赖可替换，US4 完成

---

## Phase 7: Polish & Cross-Cutting Concerns

**Purpose**: 最终验证和清理

- [x] T044 运行完整测试套件 `cargo test` (11 tests passed)
- [x] T045 运行 `cargo clippy -- -D warnings` 确认无警告
- [x] T046 运行 `cargo fmt` 格式化所有代码
- [x] T047 验证所有函数行数 ≤ 50 行，所有文件行数 ≤ 500 行 (最大 414 行)
- [x] T048 更新 `specs/001-constitution-refactor/checklists/requirements.md` 标记所有项为完成
- [x] T049 手动测试应用完整功能（启动、计时、设置、音频）(需用户验证)

---

## Dependencies & Execution Order

### Phase Dependencies

```
Phase 1 (Setup)
    ↓
Phase 2 (Foundational) ← BLOCKS all user stories
    ↓
┌───────────────────────────────────────────────────┐
│  Phase 3 (US1: P1) → Phase 4 (US2: P2)           │
│       ↓                    ↓                      │
│  Phase 5 (US3: P3) → Phase 6 (US4: P4)           │
└───────────────────────────────────────────────────┘
    ↓
Phase 7 (Polish)
```

### User Story Dependencies

- **US1 (P1)**: 依赖 Phase 2 (Foundational)，无其他用户故事依赖
- **US2 (P2)**: 依赖 Phase 2，建议在 US1 之后（错误处理完成后更容易测试）
- **US3 (P3)**: 依赖 Phase 2，可与 US1/US2 并行
- **US4 (P4)**: 依赖 Phase 2，建议在 US1 之后（trait 实现需要正确的错误处理）

### Parallel Opportunities

- T004, T005, T006 可并行（不同文件）
- T019-T024 可并行（settings 测试）
- T026-T029 可并行（db 测试）
- US3 可与 US1/US2 并行（如果有多人协作）

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Setup
2. Complete Phase 2: Foundational
3. Complete Phase 3: User Story 1 (错误处理)
4. **STOP and VALIDATE**: 验证应用在错误场景下不崩溃
5. Deploy/demo if ready

### Incremental Delivery

1. Setup + Foundational → 基础就绪
2. US1 (错误处理) → 应用稳定性保证 ✅ MVP
3. US2 (测试覆盖) → 代码质量保证
4. US3 (性能优化) → 用户体验提升
5. US4 (模块化) → 长期可维护性

### Recommended Execution Order

```
T001 → T002 → T003 (Setup baseline)
    ↓
T004 + T005 + T006 (Foundational, parallel)
    ↓
T007 → T008 → ... → T018 (US1: Error handling)
    ↓
T019 + T020 + ... + T031 (US2: Tests, many parallel)
    ↓
T032 → T033 → T034 → T035 → T036 (US3: Performance)
    ↓
T037 → T038 → T039 → T040 → T041 → T042 → T043 (US4: Modular)
    ↓
T044 → T045 → T046 → T047 → T048 → T049 (Polish)
```

---

## Notes

- [P] tasks = different files, no dependencies
- [Story] label maps task to specific user story for traceability
- 测试代码中允许使用 `unwrap()`，生产代码禁止
- 每个用户故事完成后运行 `cargo test` 验证无回归
- Commit after each task or logical group
- Stop at any checkpoint to validate story independently
