<!--
SYNC IMPACT REPORT
==================
Version Change: N/A → 1.0.0
Modified Principles: N/A (initial creation)
Added Sections:
  - Core Principles (5 principles)
  - Performance Standards
  - Development Workflow
  - Governance
Removed Sections: N/A
Templates Updated:
  - plan-template.md: ✅ Updated (Constitution Check table added)
  - spec-template.md: ✅ Compatible (no changes needed)
  - tasks-template.md: ✅ Updated (Compliance Checklist added)
Deferred TODOs: None
-->

# Roth Pomodoro Constitution

## Core Principles

### I. Rust Idiomatic Code

所有代码必须遵循 Rust 惯用风格和最佳实践：

- **所有权明确**: 优先使用借用而非克隆，避免不必要的 `clone()` 调用
- **错误处理**: 使用 `Result` 和 `Option` 进行显式错误处理，禁止在生产代码中使用 `unwrap()` 或 `expect()`（测试代码除外）
- **类型安全**: 利用 Rust 类型系统防止运行时错误，优先使用 newtype 模式封装语义
- **Clippy 合规**: 代码必须通过 `cargo clippy -- -D warnings` 检查
- **格式化**: 所有代码必须通过 `cargo fmt` 格式化

### II. Modular Architecture

模块化设计确保代码可维护性和可测试性：

- **单一职责**: 每个模块只负责一个明确的功能领域
- **依赖注入**: 外部依赖（如数据库、音频）通过 trait 抽象，便于测试和替换
- **公共 API 最小化**: 仅暴露必要的公共接口，内部实现保持私有
- **模块边界清晰**: 模块间通过明确定义的接口通信，避免循环依赖

### III. Test Coverage (NON-NEGOTIABLE)

测试是代码质量的基石：

- **最低覆盖率**: 核心业务逻辑（非 UI）测试覆盖率必须 ≥ 80%
- **测试类型**:
  - **单元测试**: 每个公共函数必须有对应的单元测试
  - **集成测试**: 模块间交互必须有集成测试覆盖
  - **属性测试**: 对于数值计算和状态转换，使用 `proptest` 或 `quickcheck`
- **测试命名**: 使用 `test_<function>_<scenario>_<expected>` 格式
- **测试隔离**: 测试不得依赖外部状态或执行顺序

### IV. Performance First

桌面应用必须保持响应性：

- **UI 响应**: 主线程操作必须在 16ms 内完成（60fps）
- **资源复用**: 避免在热路径中重复创建资源（如音频流、数据库连接）
- **异步 I/O**: 所有 I/O 操作必须异步执行，不得阻塞 UI 线程
- **内存效率**: 避免不必要的内存分配，优先使用栈分配和引用
- **启动时间**: 应用冷启动时间必须 < 2 秒

### V. Simplicity & YAGNI

保持代码简洁，避免过度工程：

- **最小实现**: 只实现当前需要的功能，不为假设的未来需求编码
- **代码行数**: 单个函数不超过 50 行，单个文件不超过 500 行
- **依赖精简**: 新增依赖必须有明确理由，优先使用标准库
- **注释适度**: 代码应自解释，注释用于解释"为什么"而非"是什么"

## Performance Standards

### 响应时间要求

| 操作 | 最大延迟 |
|------|----------|
| UI 渲染帧 | 16ms |
| 定时器更新 | 1ms |
| 设置保存 | 100ms |
| 应用启动 | 2000ms |

### 资源限制

- **内存占用**: 运行时内存 < 100MB
- **CPU 空闲**: 空闲状态 CPU 使用率 < 1%
- **数据库大小**: SQLite 文件 < 10MB

### 性能验证

- 使用 `cargo bench` 进行性能基准测试
- 关键路径必须有基准测试覆盖
- 性能回归必须在 PR 中说明原因

## Development Workflow

### 代码提交流程

1. **分支策略**: 功能分支从 `main` 创建，命名 `feature/<name>` 或 `fix/<name>`
2. **提交规范**: 使用 Conventional Commits 格式 (`feat:`, `fix:`, `refactor:`, `test:`, `docs:`)
3. **提交前检查**:
   ```bash
   cargo fmt --check
   cargo clippy -- -D warnings
   cargo test
   ```

### 质量门禁

- **必须通过**: 格式化检查、Clippy 检查、所有测试
- **建议通过**: 测试覆盖率不低于当前水平
- **文档要求**: 公共 API 必须有文档注释

### 依赖管理

- 定期更新依赖（至少每月一次）
- 新增依赖需评估：维护状态、安全记录、许可证兼容性
- 使用 `cargo audit` 检查安全漏洞

## Governance

本宪法是项目开发的最高准则：

- **优先级**: 宪法规则优先于个人偏好和临时决定
- **修订流程**: 修改宪法需要明确的理由和文档记录
- **版本控制**: 宪法使用语义版本控制（MAJOR.MINOR.PATCH）
- **合规检查**: 每次代码审查必须验证是否符合宪法原则
- **例外处理**: 违反宪法的代码必须有明确的注释说明原因和计划修复时间

**Version**: 1.0.0 | **Ratified**: 2026-02-03 | **Last Amended**: 2026-02-03
