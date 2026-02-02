# Feature Specification: Constitution Refactor

**Feature Branch**: `001-constitution-refactor`  
**Created**: 2026-02-03  
**Status**: Draft  
**Input**: User description: "按照现有constitution改造项目，修复错误处理、提升测试覆盖率、优化性能"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - 健壮的错误处理 (Priority: P1)

作为开发者，我希望应用程序在遇到错误时能够优雅地处理，而不是崩溃或出现未定义行为，这样用户可以获得稳定的使用体验。

**Why this priority**: 错误处理是应用稳定性的基础。当前代码中存在多处 `unwrap()` 调用，任何一处失败都会导致程序崩溃，这是最紧迫需要修复的问题。

**Independent Test**: 可以通过模拟各种错误场景（数据库不可用、音频设备缺失等）验证应用不会崩溃，并能显示友好的错误信息。

**Acceptance Scenarios**:

1. **Given** 数据库文件不存在或损坏, **When** 应用启动, **Then** 应用使用默认设置正常启动，并在日志中记录警告
2. **Given** 音频设备不可用, **When** 番茄钟计时结束, **Then** 应用继续正常运行，不播放声音但不崩溃
3. **Given** 设置值解析失败, **When** 用户保存设置, **Then** 显示友好的错误提示，保留原有设置

---

### User Story 2 - 全面的测试覆盖 (Priority: P2)

作为开发者，我希望核心业务逻辑有完善的单元测试覆盖，这样我可以放心地进行重构和添加新功能，而不担心引入回归问题。

**Why this priority**: 测试覆盖率是代码质量的保障。当前项目几乎没有测试，需要建立测试基础设施并覆盖核心逻辑。

**Independent Test**: 运行 `cargo test` 并使用覆盖率工具验证核心模块（settings、db）覆盖率 ≥ 80%。

**Acceptance Scenarios**:

1. **Given** settings 模块的所有公共函数, **When** 运行测试套件, **Then** 每个函数至少有一个正向测试和一个边界测试
2. **Given** db 模块的数据持久化功能, **When** 运行测试套件, **Then** 覆盖保存/加载/默认值场景
3. **Given** 定时器状态转换逻辑, **When** 运行测试套件, **Then** 覆盖所有状态转换路径

---

### User Story 3 - 性能优化 (Priority: P3)

作为用户，我希望应用程序响应迅速、资源占用低，这样我可以在工作时保持应用运行而不影响其他任务。

**Why this priority**: 性能问题虽然不影响功能正确性，但影响用户体验。当前代码存在资源重复创建的问题。

**Independent Test**: 使用性能分析工具验证 UI 帧率稳定在 60fps，内存占用 < 100MB。

**Acceptance Scenarios**:

1. **Given** 应用正在运行, **When** 定时器每秒更新, **Then** UI 更新延迟 < 16ms
2. **Given** 音频播放功能, **When** 播放提示音, **Then** 不重复创建音频流，复用已有资源
3. **Given** 应用空闲状态, **When** 监控资源使用, **Then** CPU 使用率 < 1%

---

### User Story 4 - 模块化重构 (Priority: P4)

作为开发者，我希望代码结构清晰、模块职责单一，这样我可以更容易理解和维护代码。

**Why this priority**: 模块化是长期可维护性的基础，但优先级低于功能正确性和测试。

**Independent Test**: 代码审查验证每个模块职责单一，依赖关系清晰。

**Acceptance Scenarios**:

1. **Given** 音频播放逻辑, **When** 审查代码结构, **Then** 音频逻辑封装在独立模块中，通过 trait 抽象
2. **Given** 数据库操作, **When** 审查代码结构, **Then** 数据库连接可配置，便于测试时使用内存数据库

---

### Edge Cases

- 数据库文件被其他进程锁定时如何处理？
- 设置值超出合理范围（如工作时间设为 0 或负数）时如何处理？
- 应用在定时器运行中被强制关闭，下次启动时如何恢复？
- 系统时间被修改（向前或向后跳跃）时定时器如何处理？

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: 系统必须使用 `Result` 类型处理所有可能失败的操作，禁止在生产代码中使用 `unwrap()` 或 `expect()`
- **FR-002**: 系统必须在数据库不可用时回退到默认设置，不影响核心功能
- **FR-003**: 系统必须在音频设备不可用时静默失败，记录日志但不中断用户流程
- **FR-004**: 核心业务逻辑（settings、db、timer state）测试覆盖率必须 ≥ 80%
- **FR-005**: 每个公共函数必须有对应的单元测试
- **FR-006**: UI 渲染必须保持 60fps（每帧 < 16ms）
- **FR-007**: 音频流必须复用，不在每次播放时重新创建
- **FR-008**: 代码必须通过 `cargo clippy -- -D warnings` 检查
- **FR-009**: 代码必须通过 `cargo fmt` 格式化检查
- **FR-010**: 单个函数不超过 50 行，单个文件不超过 500 行

### Key Entities

- **Settings**: 用户配置，包含工作时长、短休息时长、长休息时长、长休息间隔
- **TimerState**: 定时器状态，包含当前剩余时间、是否运行中、当前阶段（工作/休息）
- **AudioPlayer**: 音频播放抽象，支持播放提示音和停止播放

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 生产代码中 `unwrap()` 和 `expect()` 调用数量为 0
- **SC-002**: `cargo clippy -- -D warnings` 检查通过，无警告
- **SC-003**: settings 和 db 模块测试覆盖率 ≥ 80%
- **SC-004**: 所有公共函数有对应的单元测试
- **SC-005**: 应用在数据库不可用时仍能正常启动和运行
- **SC-006**: 应用在音频设备不可用时仍能正常运行
- **SC-007**: UI 帧率稳定在 60fps，无明显卡顿
- **SC-008**: 运行时内存占用 < 100MB
