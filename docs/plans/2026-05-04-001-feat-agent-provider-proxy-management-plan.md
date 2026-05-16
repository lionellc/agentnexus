---
title: "feat: Agent 代理与供应商管理"
type: feat
status: active
date: 2026-05-04
origin: docs/brainstorms/2026-05-04-agent-provider-proxy-management-requirements.md
---

# feat: Agent 代理与供应商管理

## Problem Frame

AgentNexus 已有 Agent preset、渠道 API 测试台、模型使用统计和配置写入类能力，但缺少一个面向 Agent 的供应商/代理管理入口。用户要复刻 cc-switch 截图里“供应商列表 + 编辑供应商”的核心价值：保存 provider、测试/测速、拉取模型、设置默认、预览并交付到目标 Agent 配置。

本计划以 `docs/brainstorms/2026-05-04-agent-provider-proxy-management-requirements.md` 为源需求。首版选择“多 Agent 全量”：14 个内置 Agent 都纳入管理、筛选、状态展示和配置交付矩阵；自动写入能力按真实 Agent 配置边界分层，不强行把所有 Agent 做成同质自动写入。

## Scope

### In Scope

- 新增“Agent 代理/供应商管理”主模块，独立于渠道 API 测试台。
- 管理 14 个内置 Agent preset 的 provider：新增、编辑、删除、复制、排序、设为默认。
- 保存 provider 元数据、密钥引用、最近测试摘要、配置交付状态。
- 复用渠道 API 测试台的协议能力和结果模型，provider 只保存最近一次摘要和跳转引用。
- OpenAI-compatible provider 支持模型列表拉取。
- 配置交付流程包含预览/diff、自动写入或手动产物、结果状态、写后验证。
- 密钥安全、递归脱敏、历史清洗、预览/diff/备份清单脱敏作为基础能力先落地。

### Out of Scope

- 不复制 cc-switch 的托盘、系统代理接管、运行时代理、热切换、自动 failover。
- 不做后台定时测速、自动选择最快 endpoint、自动路由采样切换。
- 不把费用、quota、订阅信息放入 provider card。
- 不扩展 Agent 编排、profile 预算、多 Agent 协作拓扑。
- 不把 Bedrock 伪装成 Anthropic-compatible。

## Requirements Trace

- R1-R5：新增独立入口、覆盖 14 个 Agent、能力矩阵、Agent 过滤、与渠道测试台定位分离。
- R6-R10：provider 列表、卡片字段、空态、默认 provider 不自动写入外部配置。
- R11-R16：编辑页字段、保存行为、完整 URL 开关、JSON 预览、模型拉取、测试入口。
- R17-R23：provider 测试复用渠道测试台结果模型，保存 provider id / Agent preset id / 协议，回写最近状态。
- R24-R27：OpenAI-compatible 模型拉取、其他协议明确 unsupported、失败分类和脱敏。
- R28-R34：统一配置交付状态、预览/diff、备份、手动产物、verified_applied 判定。
- R35-R42：密钥安全存储、递归脱敏、历史清洗、备份和手动产物敏感信息保护。
- R43-R46：状态分层、排障分类、避免高级 JSON 主导、键盘和可访问性。

## Local Context

### Existing Patterns To Follow

- Agent preset Rust 侧入口：`src-tauri/src/control_plane/agent_presets.rs`。
- Agent preset 前端镜像：`src/features/settings/components/data-settings/agentPresets.ts`。
- Agent 图标复用：`src/features/settings/components/data-settings/PlatformPresetIcon.tsx`。
- 主模块类型与侧边栏：`src/features/shell/types.ts`、`src/features/shell/Sidebar.tsx`。
- Tauri command 注册：`src-tauri/src/lib.rs`。
- SQLite 初始化和迁移风格：`src-tauri/src/db.rs`、`src-tauri/src/db/channel_test_migrations.rs`、`src-tauri/src/schema.rs`。
- 渠道 API 测试台前端：`src/features/channel-test/`。
- 渠道 API 测试类型：`src/shared/types/channelApiTest.ts`。
- 渠道 API 测试后端：`src-tauri/src/control_plane/channel_test/`。
- Tauri API facade：`src/shared/services/api/coreApi.ts`、`src/shared/services/tauriCommandTypes.ts`。
- 文件权限、路径和外部 URL 校验：`src-tauri/src/security.rs`。
- 本地配置写入/权限探测参考：`src-tauri/src/control_plane/agent_rules_v2/permissions.rs`、`src-tauri/src/control_plane/agent_rules_v2/apply.rs`。
- cc-switch 可借鉴模型拉取候选逻辑：`../cc-switch/src-tauri/src/services/model_fetch.rs`。
- cc-switch 可借鉴页面结构：`../cc-switch/src/components/providers/`。

### Technology Constraints

- 前端：React 19、Vite、TypeScript、Semi UI、lucide-react、dnd-kit。
- 后端：Tauri 2、Rust、rusqlite、reqwest、serde。
- 现有仓库没有明确的 keychain/secure-store 依赖；密钥存储必须作为第一批基础能力处理，不能把 API Key 明文写入业务表。

## 14 Agent Capability Matrix Baseline

矩阵是实现前的第一份事实表，后端和前端都应由同一份能力定义驱动体验。下表只使用当前可确认的内置 preset 范围和协议边界；每个 Agent 的真实配置路径、自动写入和验证方式需要在 Unit 1 中逐项落库确认。

| Agent preset | Provider 管理 | 默认测试协议 | 模型拉取 | 配置交付首版策略 | 验证要求 |
| --- | --- | --- | --- | --- | --- |
| codex | yes | OpenAI-compatible | yes | auto-write candidate + manual artifact fallback | 读取目标配置并匹配 base URL / model / secret reference |
| claude | yes | Anthropic-compatible | unsupported | manual artifact first; auto-write only after config path verified | 能读取目标配置才允许 verified_applied |
| gemini | yes | unsupported by current test protocols unless provider is OpenAI-compatible proxy | unsupported | manual artifact first | 验证能力待确认 |
| copilot | yes | unsupported by current test protocols unless provider is OpenAI-compatible proxy | unsupported | manual artifact / verification-only | 验证能力待确认 |
| cursor | yes | unsupported by current test protocols unless provider is OpenAI-compatible proxy | unsupported | manual artifact / verification-only | 验证能力待确认 |
| windsurf | yes | unsupported by current test protocols unless provider is OpenAI-compatible proxy | unsupported | manual artifact / verification-only | 验证能力待确认 |
| kiro | yes | unsupported by current test protocols unless provider is OpenAI-compatible proxy | unsupported | manual artifact / verification-only | 验证能力待确认 |
| trae | yes | unsupported by current test protocols unless provider is OpenAI-compatible proxy | unsupported | manual artifact / verification-only | 验证能力待确认 |
| opencode | yes | OpenAI-compatible candidate | yes if OpenAI-compatible endpoint | manual artifact first; auto-write only after config path verified | 能读取目标配置才允许 verified_applied |
| roo | yes | unsupported by current test protocols unless provider is OpenAI-compatible proxy | unsupported | manual artifact / verification-only | 验证能力待确认 |
| amp | yes | unsupported by current test protocols unless provider is OpenAI-compatible proxy | unsupported | manual artifact / verification-only | 验证能力待确认 |
| openclaw | yes | OpenAI-compatible candidate | yes if OpenAI-compatible endpoint | manual artifact first; auto-write only after config path verified | 能读取目标配置才允许 verified_applied |
| qoder | yes | unsupported by current test protocols unless provider is OpenAI-compatible proxy | unsupported | manual artifact / verification-only | 验证能力待确认 |
| codebuddy | yes | unsupported by current test protocols unless provider is OpenAI-compatible proxy | unsupported | manual artifact / verification-only | 验证能力待确认 |

Decision: 首版 UI 必须展示全部 14 个 Agent，但自动写入只对已验证 adapter 开放。未验证 Agent 不隐藏，显示为 `manual_artifact_supported`、`verification_only` 或 `drift_unknown`，避免用猜测配置路径写用户文件。

## Technical Decisions

1. 新增独立模块 `agentProviders`。
   - 理由：provider 管理有持久化、默认值、密钥、配置交付状态，塞进 `channelTest` 会混淆“一次性测试”和“长期配置资产”。

2. 后端新增 `control_plane::agent_providers`。
   - 理由：provider、密钥引用、测试摘要、配置交付都属于控制面；复用现有 Tauri command 和 SQLite 迁移模式。

3. Provider 测试通过 wrapper 复用 `channel_test` runner。
   - 理由：R17-R19 要求同一结果模型；wrapper 负责按 provider id 取 secret、构造 run input、写回 provider 最近状态。

4. 密钥存储先于 provider CRUD。
   - 理由：R35-R42 是硬约束。业务表只允许保存 `secret_ref`、脱敏摘要、存在性标记，不允许保存明文 API Key。

5. 配置交付由 adapter registry 驱动。
   - 理由：14 个 Agent 不具备同质配置能力。每个 adapter 明确 `preview`、`apply`、`generate_manual_artifact`、`verify`、`backup` 能力。

6. 模型拉取首版只对 OpenAI-compatible 自动启用。
   - 理由：源需求明确 Anthropic-compatible、Bedrock 和其他协议不作为自动模型拉取验收项。

7. 默认 provider 与配置应用分离。
   - 理由：`set default` 只影响 AgentNexus 内部默认选择；写外部 Agent 配置必须走 preview/diff 和确认。

## Data Model

### New Tables

`agent_providers`

- `id`
- `agent_preset_id`
- `name`
- `website_url`
- `notes`
- `protocol`
- `base_url`
- `is_full_url`
- `model`
- `secret_ref`
- `secret_hint`
- `sort_order`
- `is_default`
- `last_test_run_id`
- `last_test_status`
- `last_test_at`
- `last_test_latency_ms`
- `last_test_error_summary`
- `config_delivery_status`
- `config_delivery_updated_at`
- `created_at`
- `updated_at`

`agent_provider_config_deliveries`

- `id`
- `provider_id`
- `agent_preset_id`
- `capability_level`
- `status`
- `target_summary`
- `preview_hash`
- `backup_ref`
- `manual_artifact_ref`
- `verification_summary`
- `error_summary`
- `created_at`
- `updated_at`

`agent_provider_secret_refs`

- Stores only reference metadata if the final secure-storage implementation needs local indexing.
- Does not store secret plaintext.

### Channel Test Extension

Add nullable metadata to existing channel test runs:

- `provider_id`
- `agent_preset_id`

Manual runs from `channelTest` leave these fields empty and must not update provider status.

## Backend API Shape

New commands should stay small and explicit:

- `agent_provider_list`
- `agent_provider_get`
- `agent_provider_upsert`
- `agent_provider_delete`
- `agent_provider_duplicate`
- `agent_provider_reorder`
- `agent_provider_set_default`
- `agent_provider_test`
- `agent_provider_fetch_models`
- `agent_provider_capability_matrix`
- `agent_provider_delivery_preview`
- `agent_provider_delivery_apply`
- `agent_provider_delivery_generate_manual_artifact`
- `agent_provider_delivery_verify`

All command responses that can include provider data must return masked secret information only.

## Implementation Units

### Unit 1: Capability Matrix And Secure Secret Foundation

Goal: define the canonical Agent capability matrix and secret boundary before CRUD exists.

Files:

- `src-tauri/src/control_plane/agent_providers/mod.rs`
- `src-tauri/src/control_plane/agent_providers/capabilities.rs`
- `src-tauri/src/control_plane/agent_providers/secrets.rs`
- `src-tauri/src/control_plane/agent_providers/redaction.rs`
- `src-tauri/src/control_plane/agent_providers/tests.rs`
- `src/shared/types/agentProviders.ts`

Implementation notes:

- Expose all 14 presets from one backend capability list, using Rust preset ids as source of truth.
- Include protocol support, model fetch support, delivery level, verification level, and unsupported reason.
- Implement recursive redaction for object-like JSON, string excerpts, headers, query strings, auth/config previews, and error summaries.
- Add a secret storage adapter interface with test double. If an OS secure storage dependency is introduced, keep it isolated behind this adapter. Business persistence must only receive `secret_ref`.

Tests:

- Capability list contains exactly the 14 built-in presets and stable ids.
- Frontend type fixtures match backend response shape.
- Recursive redaction masks keys containing `api_key`, `token`, `secret`, `password`, `authorization`, `cookie`, `client_secret`, `access_key`, `session`.
- Redaction handles nested objects, arrays, URL query tokens, Authorization headers, and environment-style strings.
- Secret adapter tests prove provider persistence receives references, not plaintext.

### Unit 2: Provider Persistence And Tauri Commands

Goal: persist provider assets and expose minimal management commands.

Files:

- `src-tauri/src/db/agent_provider_migrations.rs`
- `src-tauri/src/db.rs`
- `src-tauri/src/schema.rs`
- `src-tauri/src/control_plane/agent_providers/api.rs`
- `src-tauri/src/control_plane/agent_providers/persistence.rs`
- `src-tauri/src/lib.rs`
- `src/shared/services/tauriCommandTypes.ts`
- `src/shared/services/api/coreApi.ts`

Implementation notes:

- Add migrations with `migration_meta` pattern.
- Enforce one default provider per `agent_preset_id`.
- Validate required fields, URL shape, protocol enum, and Agent preset id.
- Delete should remove provider metadata and revoke/dereference secret through the secret adapter.
- Duplicate should copy metadata but require an explicit secret handling decision in UI; do not silently clone secret plaintext.

Tests:

- Create/update/delete provider without plaintext secret in DB rows.
- Setting default clears previous default for the same Agent only.
- Sorting is scoped to Agent filter and stable across reload.
- Invalid preset id, invalid URL, empty name, and unsupported protocol return field-level errors.
- Deleting a default provider leaves no phantom default.

### Unit 3: Channel Test Integration And Model Fetch

Goal: let provider testing reuse the existing channel API testbench and write provider summaries.

Files:

- `src/shared/types/channelApiTest.ts`
- `src-tauri/src/db/channel_test_migrations.rs`
- `src-tauri/src/control_plane/channel_test/input.rs`
- `src-tauri/src/control_plane/channel_test/persistence.rs`
- `src-tauri/src/control_plane/channel_test/query.rs`
- `src-tauri/src/control_plane/agent_providers/testing.rs`
- `src-tauri/src/control_plane/agent_providers/model_fetch.rs`

Implementation notes:

- Add nullable `provider_id` and `agent_preset_id` to channel test runs.
- Provider test command fetches provider + secret, builds channel test input, runs existing runner, and updates provider latest status.
- Ordinary channel test runs must not mutate provider summaries.
- Model fetch reuses the cc-switch idea of URL candidates for OpenAI-compatible endpoints, but the implementation should be minimal and local to AgentNexus.

Tests:

- Provider test creates a channel test run with provider metadata.
- Provider status transitions through `running` then terminal state.
- Manual channel test run with no provider metadata does not update any provider.
- OpenAI model fetch handles success, empty list, incompatible JSON, timeout, auth failure, and redacted errors.
- Anthropic, Bedrock, and unsupported protocols return `unsupported` for model fetch without network calls.

### Unit 4: Config Delivery Engine

Goal: implement preview/apply/manual/verify flow without guessing unsupported Agent config files.

Files:

- `src-tauri/src/control_plane/agent_providers/config_delivery.rs`
- `src-tauri/src/control_plane/agent_providers/delivery_adapters.rs`
- `src-tauri/src/control_plane/agent_providers/manual_artifacts.rs`
- `src-tauri/src/control_plane/agent_providers/backups.rs`
- `src-tauri/src/control_plane/agent_providers/verification.rs`

Implementation notes:

- Adapter registry maps each Agent preset to delivery capabilities.
- `preview` returns target summary, masked config diff, capability level, unsupported reason if any.
- `apply` is available only for verified auto-write adapters and always creates backup first.
- `generate_manual_artifact` is available for non-auto Agents and must include target path or external entry, fields, user steps, and verification method.
- `verify` can return `verified_applied` only if the system reads target config and matches key fields.

Tests:

- Auto-write preview never includes plaintext secret.
- Apply creates backup before write and leaves original config unchanged on simulated failure.
- Manual artifact contains the four required parts.
- User-marked applied never becomes `verified_applied` without read-back verification.
- Unknown or unsupported Agent returns `verification_only` or `drift_unknown`, not success.

### Unit 5: Frontend API, Routing, And Controller

Goal: wire the new module into the app shell and create a controller that mirrors backend states.

Files:

- `src/features/shell/types.ts`
- `src/features/shell/Sidebar.tsx`
- `src/features/shell/AppShell.tsx`
- `src/features/agent-providers/module/AgentProvidersModule.tsx`
- `src/features/agent-providers/hooks/useAgentProvidersController.ts`
- `src/features/agent-providers/types.ts`
- `src/shared/services/api/coreApi.ts`

Implementation notes:

- Add `agentProviders` as a new main module.
- Keep controller state explicit: selected Agent, search/filter, selected provider, edit mode, test state, model fetch state, delivery state.
- Avoid putting provider state into channel-test controller; call backend provider commands directly.

Tests:

- Sidebar renders the new entry and selects it correctly.
- Controller loads capability matrix and provider list.
- Agent filter changes list without losing pending edit state incorrectly.
- API errors map to user-facing error states without exposing secret values.

### Unit 6: Provider List And Edit UX

Goal: build the two user-facing pages represented by the screenshots.

Files:

- `src/features/agent-providers/components/AgentProviderTabs.tsx`
- `src/features/agent-providers/components/ProviderList.tsx`
- `src/features/agent-providers/components/ProviderCard.tsx`
- `src/features/agent-providers/components/ProviderEditor.tsx`
- `src/features/agent-providers/components/ProviderJsonPreview.tsx`
- `src/features/agent-providers/components/ModelFetchControl.tsx`
- `src/features/agent-providers/styles/agent-providers.css`

Implementation notes:

- Use Semi UI controls and existing icon patterns.
- Keep card actions keyboard reachable.
- Show three empty states: global empty, current Agent empty, search empty.
- API Key visibility is field/session scoped only.
- JSON preview is read-only and always masked.
- Full URL switch changes validation/help text but does not hide the URL field.

Tests:

- Create/edit/cancel/save flows validate required fields.
- Unsaved changes prompt appears before navigating away.
- API Key hides after save, tab switch, and refresh-like remount.
- Model fetch success fills the model field but does not auto-save.
- Unsupported model fetch shows explicit unsupported state and preserves manual model input.
- Card renders default status, test status, and delivery status as separate information.

### Unit 7: Config Delivery UX

Goal: expose the delivery matrix and guided preview/apply/manual/verify flow.

Files:

- `src/features/agent-providers/components/CapabilityMatrix.tsx`
- `src/features/agent-providers/components/ConfigDeliveryPanel.tsx`
- `src/features/agent-providers/components/ConfigPreviewDiff.tsx`
- `src/features/agent-providers/components/ManualArtifactPanel.tsx`
- `src/features/agent-providers/components/DeliveryResult.tsx`

Implementation notes:

- The matrix must make unsupported or verification-only states visible, not hidden.
- Auto-write button appears only when backend preview says it is supported.
- Manual artifact path shows masked config and clear verification action.
- Provider availability and config delivery status remain visually separate.

Tests:

- Matrix displays all 14 Agents and the correct capability labels.
- Auto-write unsupported Agents never show an apply button.
- Preview/diff never displays plaintext secret.
- Manual artifact includes target/action/fields/verification sections.
- Verified state only appears after backend verification response.

### Unit 8: Documentation, Regression, And Release Readiness

Goal: make the feature maintainable and prevent secret regressions.

Files:

- `docs/plans/2026-05-04-001-feat-agent-provider-proxy-management-plan.md`
- `docs/brainstorms/2026-05-04-agent-provider-proxy-management-requirements.md`
- `src-tauri/src/control_plane/agent_providers/tests.rs`
- `src/features/agent-providers/module/AgentProvidersModule.test.tsx`

Implementation notes:

- Add brief developer notes only if the implementation introduces non-obvious secret storage or config delivery adapter behavior.
- Keep docs focused on behavior and maintenance boundaries; no speculative future roadmap in code comments.

Tests:

- `npm run typecheck`
- `npm run test`
- `npm run build`
- Tauri/Rust targeted tests for `agent_providers` and `channel_test` integration.
- Manual browser verification for list, editor, model fetch states, provider test launch, delivery preview, and secret redaction.

## Sequencing

1. Unit 1 must land first because capability matrix and secret redaction constrain every later unit.
2. Unit 2 can start after the secret adapter interface exists.
3. Unit 3 depends on provider persistence and channel test metadata migration.
4. Unit 4 depends on provider persistence and capability matrix, but can initially implement manual/verification flows before auto-write adapters.
5. Unit 5 can start once API shapes stabilize.
6. Unit 6 and Unit 7 can proceed after controller and backend command contracts exist.
7. Unit 8 closes the feature with regression and manual verification.

## Risks And Mitigations

- Risk: exact config paths for some Agents are unknown.
  - Mitigation: capability matrix explicitly supports manual/verification-only states; auto-write requires verified adapter evidence.

- Risk: secure storage dependency is absent.
  - Mitigation: isolate secret storage behind adapter in Unit 1 and block provider persistence from accepting plaintext.

- Risk: provider testing duplicates channel-test logic.
  - Mitigation: implement provider test as wrapper around existing channel-test runner.

- Risk: UI mixes provider test status with config delivery status.
  - Mitigation: card schema and components render default, test, and delivery status separately.

- Risk: config preview/diff leaks API Key.
  - Mitigation: one recursive redaction layer shared by preview, diff, model fetch errors, test summaries, manual artifacts, and backups UI.

## Acceptance Checklist

- [ ] New sidebar entry opens Agent provider management.
- [ ] Capability matrix displays all 14 built-in Agents.
- [ ] Provider CRUD stores secret references only.
- [ ] Provider list supports Agent filtering and required empty states.
- [ ] Provider editor includes name, notes, website, API Key, URL, full URL switch, model, JSON preview.
- [ ] OpenAI-compatible model fetch works and other protocols show unsupported.
- [ ] Provider test creates a channel-test run with provider metadata.
- [ ] Provider latest test status updates without ordinary channel-test runs mutating it.
- [ ] Default provider does not write external Agent config.
- [ ] Config delivery preview/diff appears before auto-write.
- [ ] Auto-write creates backup and failed write preserves original config.
- [ ] Manual artifact contains target/action/fields/verification.
- [ ] `verified_applied` only appears after read-back verification.
- [ ] No plaintext secret appears in list, preview, diff, errors, test history, model fetch history, or backup list.

## Sources

- Origin requirements: `docs/brainstorms/2026-05-04-agent-provider-proxy-management-requirements.md`
- Ideation notes: `docs/ideation/2026-05-04-cc-switch-agent-management-ideation.md`
- Existing channel test plan: `docs/plans/2026-05-02-001-feat-channel-api-testbench-plan.md`
- Existing Agent preset backend: `src-tauri/src/control_plane/agent_presets.rs`
- Existing Agent preset frontend: `src/features/settings/components/data-settings/agentPresets.ts`
- Existing channel-test backend: `src-tauri/src/control_plane/channel_test/`
- Existing channel-test frontend: `src/features/channel-test/`
- cc-switch model fetch reference: `../cc-switch/src-tauri/src/services/model_fetch.rs`
- cc-switch provider UI reference: `../cc-switch/src/components/providers/`
