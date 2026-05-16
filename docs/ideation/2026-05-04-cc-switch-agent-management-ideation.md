---
date: 2026-05-04
topic: cc-switch-agent-provider-proxy-management
focus: 将 cc-switch 的 Agent 代理/供应商管理与测试能力借鉴到 AgentNexus
---

# Ideation: cc-switch Agent 代理管理迁移到 AgentNexus

## Assumptions

- 这里的“Agent 管理部分”不是 Agent 规则、Agent profile 或多 Agent 编排，而是截图里的两类页面：供应商/代理列表，以及供应商编辑、模型拉取、连通性测试、测速和配置写入。
- 第一版不直接复制 cc-switch 的完整代理接管运行时、托盘、全局热切换和多 App 外壳；AgentNexus 应先做本地控制面里的“可保存、可测试、可写入配置”的代理管理。
- AgentNexus 已有“渠道 API 测试台”，后端覆盖 OpenAI-compatible、Anthropic-compatible、AWS Bedrock 的运行与诊断记录；测速/测试应复用这条链路，而不是再造一套 stream check。
- 截图里的编辑页以 Codex/OpenAI-compatible 服务端点为主，第一版建议先覆盖 Codex + OpenAI-compatible provider，再逐步扩到 Claude、Gemini、OpenCode 等 agent 类型。
- 遵循奥卡姆剃刀：先落地 provider inventory、表单、模型列表、测试、配置写入这条闭环；failover、usage quota、proxy takeover 后置。

## Codebase Context

AgentNexus 是 local-first Agent control plane，当前已有：

- `src/features/channel-test`：渠道 API 测试台前端，支持协议、模型、Base URL、API Key、流式、题库、诊断探针、路由采样和历史结果。
- `src-tauri/src/control_plane/channel_test`：Rust 后端测试链路，覆盖 OpenAI、Anthropic、Bedrock、persistence、report、diagnostic、sampling。
- `src/features/settings`：本地 Agent、模型和数据设置入口，但尚未形成截图里这种 provider/proxy inventory。
- `src/features/agents`：更偏全局 Agent 规则资产，不应承载供应商代理密钥与端点管理。

cc-switch 截图和代码里可借鉴的关键能力是：

- Provider list：按 App/Agent 类型切换，卡片展示供应商名称、官网/API 地址、选中态、拖拽排序、添加、编辑、复制、删除、测试。
- Edit provider：供应商名称、备注、官网链接、API Key 显隐、API 请求地址、完整 URL 开关、管理与测速、模型名称、获取模型列表、auth.json/config JSON 编辑和保存。
- Model fetch：OpenAI-compatible `/v1/models` 拉取，能从 base URL 或完整 URL 推导候选模型列表地址。
- Endpoint speed test：围绕当前 endpoint 做连通性、延迟和响应体检查。

关键边界：AgentNexus 已经有渠道测试能力，缺的是“把可测试的渠道沉淀成可管理的 Agent 代理配置”，不是缺一个独立测试页面。

## Ranked Ideas

### 1. Agent Provider Inventory

**Description:** 新增“Agent 代理/供应商”管理视图，按 agent type 分组：Codex、Claude、Gemini、OpenCode 等。每组展示 provider cards：名称、端点、模型、最近测试状态、最近成功时间、默认标识、操作按钮。支持新增、编辑、复制、删除、排序、设为默认。

**Rationale:** 这是截图第一页的核心，也是 AgentNexus 当前缺口。没有 provider inventory，用户只能在测试台临时填 Base URL/API Key，测试结果无法沉淀成可复用配置。

**Downsides:** 需要新增 provider 数据模型和持久化；第一版必须限制字段，不把 cc-switch 的所有 provider 状态都搬进来。

**Confidence:** 94%

**Complexity:** Medium

**Status:** Corrected scope after screenshots

### 2. Minimal Provider Schema + Secret Boundary

**Description:** provider 第一版字段保持最小：id、agentType、name、baseUrl、isFullUrl、model、apiKeySecretRef、websiteUrl、notes、authJson、configJson、sortOrder、isDefault、lastTestStatus、lastTestAt。API Key 不直接明文长期塞进普通 JSON；前端表单可编辑，但持久化要走已有本地安全存储或明确的 secret ref。

**Rationale:** 截图编辑页本质是一个 provider 配置表单。字段过少无法写入 Codex 配置，字段过多会把 cc-switch 的产品历史一起搬来。这个 schema 足够支撑列表、编辑、测试、模型拉取和配置写入。

**Downsides:** 需要确认 AgentNexus 当前 secret 存储边界；如果没有现成能力，第一版可以先走本地 SQLite 加密/受限存储方案，但必须把 API Key 与普通展示字段分开。

**Confidence:** 88%

**Complexity:** Medium

**Status:** Unexplored

### 3. Edit Provider Form

**Description:** 按截图复刻核心编辑体验：顶部返回与标题，中间 provider icon/name，表单字段包括供应商名称、备注、官网链接、API Key 显隐、API 请求地址、完整 URL 开关、模型名称、auth.json/config JSON 编辑器、保存按钮。不要第一版就做所有 cc-switch App 特化字段。

**Rationale:** 这是用户明确指出的第二个页面。它直接解决“对 agent 的代理进行管理”的日常操作：新增服务商、换 Key、换 endpoint、换模型、检查生成配置。

**Downsides:** JSON 编辑器容易变成高级配置主入口；需要把常用字段表单化，JSON 只作为 Codex auth/config 的可预览与必要逃生口。

**Confidence:** 92%

**Complexity:** Medium

**Status:** Corrected scope after screenshots

### 4. Reuse Channel API Testbench as Provider Test Engine

**Description:** provider 卡片和编辑页的“测试/管理与测速”按钮不要新造后端，而是把 provider 字段转换为现有 `ChannelApiTestRunInput`：protocol、model、baseUrl、apiKey、stream、caseId、runMode。测试结果回写 provider 的 lastTestStatus/lastTestAt，并保留完整历史在渠道测试台。

**Rationale:** AgentNexus 已经有测试台和 Rust 测试链路，复用它最简单，也能让“临时测试”和“已保存 provider 测试”汇合到同一套历史结果与报告里。

**Downsides:** 现有测试台输入是一次性 form，不带 providerId；需要在测试 run 记录或调用入参中补可选 providerId，或者第一版只回写最近一次结果。

**Confidence:** 90%

**Complexity:** Low-Medium

**Status:** Supported by current codebase

### 5. Model List Fetch

**Description:** 在模型名称字段旁提供“获取模型列表”。OpenAI-compatible provider 先实现 `GET /v1/models`，Authorization 使用 Bearer API key。URL 生成参考 cc-switch：普通 base URL 追加 `/v1/models`，完整 URL 尝试推导 root，再兼容常见后缀剥离后重试。返回后按 provider/owned_by 分组展示下拉候选。

**Rationale:** 用户配置第三方代理时最容易填错模型名。模型拉取比手工输入更直接，也能在保存前暴露 Key 或 endpoint 问题。

**Downsides:** 不同供应商的 models API 不完全一致；第一版只承诺 OpenAI-compatible，不要承诺所有 agent 生态。

**Confidence:** 86%

**Complexity:** Medium

**Status:** Borrow from cc-switch

### 6. Endpoint Management and Speed Test Modal

**Description:** “管理与测速”打开一个轻量弹窗：展示当前 endpoint、候选模型列表 URL、连通性状态、HTTP 状态、首字/首包时间、总耗时、错误摘要。可以选择把通过测试的 endpoint 写回 provider。

**Rationale:** 截图里的入口不是普通“测试一下”，而是 endpoint 管理和测速。AgentNexus 已有诊断探针、路由采样、历史结果，可以把复杂细节沉到弹窗和测试台详情里。

**Downsides:** 不能变成复杂的 endpoint 路由系统。第一版只管理当前 provider 的 endpoint，不做多 endpoint 自动切换。

**Confidence:** 82%

**Complexity:** Medium

**Status:** Unexplored

### 7. Config Write Preview for Codex

**Description:** 从 provider 生成 Codex 所需的 `auth.json` 与 `config.toml` 片段，保存前展示 diff/preview，确认后写入目标配置。第一版只覆盖 Codex/OpenAI-compatible，后续再扩 Claude/Gemini/OpenCode。

**Rationale:** 截图里的 auth.json JSON 编辑说明 cc-switch 不只是保存 provider，还会服务具体 agent 的配置文件。AgentNexus 要形成闭环，也必须把 provider 管理连接到 agent 配置写入。

**Downsides:** 写真实配置文件有破坏风险，需要备份和预览。不要第一版就做全 App 多格式写入。

**Confidence:** 78%

**Complexity:** Medium-High

**Status:** Needs target path confirmation before implementation

## Borrow / Not-Borrow Matrix

| cc-switch 能力 | 是否借鉴 | 借鉴方式 |
|---|---:|---|
| Provider list/card | Yes | 做成 AgentNexus provider inventory |
| App/Agent 类型图标切换 | Partial | 作为 agentType 过滤，不复制整个顶部产品壳 |
| Add/Edit provider | Yes | 复刻核心表单字段 |
| Drag sort | Yes | provider sortOrder |
| Duplicate/Delete | Yes | 列表基础操作 |
| API Key 显隐 | Yes | 表单体验保留，持久化走 secret boundary |
| Full URL toggle | Yes | 支持 base URL 与完整请求 URL |
| Model fetch | Yes | 先做 OpenAI-compatible `/v1/models` |
| Endpoint speed test | Yes | 复用 Channel API Testbench |
| auth.json/config JSON editor | Partial | Codex 第一版支持预览/编辑，其他 agent 后置 |
| Stream check/toast | Partial | 复用现有测试历史和状态，不复制 cc-switch hook |
| Health badge | Partial | 用 lastTestStatus/lastTestAt 轻量展示 |
| Usage quota/footer | No for V1 | 与 provider 管理主线不同，后续可接 usage 模块 |
| Failover queue | No for V1 | 执行语义过重，先不做自动切换 |
| Proxy takeover/tray/runtime | No | 不符合 AgentNexus 控制面最小边界 |
| OpenClaw/Hermes/OMO 特化表单 | No for V1 | 先做 Codex/OpenAI-compatible |

## Rejection Summary

| # | Idea | Reason Rejected |
|---|---|---|
| 1 | 继续做 Agent profile/rules 迁移 | 用户截图已明确范围是供应商代理管理与测试，不是规则资产或多 Agent profile |
| 2 | 直接复制 cc-switch 完整 provider/proxy shell | 会把托盘、代理接管、多 App 状态、failover 一起带入，超出 AgentNexus 最小目标 |
| 3 | 另起一套 stream check 后端 | AgentNexus 已有渠道测试台和 Rust 测试链路，重复实现没有必要 |
| 4 | 第一版支持所有 Agent 类型配置写入 | 风险和格式差异过大，先 Codex/OpenAI-compatible 更可控 |
| 5 | 把 usage quota 做进 provider 卡片 | usage 是独立能力，先只展示连通性和最近测试状态 |
| 6 | 自动 failover / 自动选择最快 endpoint | 这会改变运行时行为，第一版只做测速与手动写回 |
| 7 | 高级 JSON 作为主配置方式 | 用户需要可管理页面，JSON 只能作为 Codex 配置预览/逃生口 |
| 8 | 恢复全局 workspace scope | 与 AgentNexus 已清理的全局 workspace 语义冲突，也不是截图需求 |

## Suggested First Implementation Slice

1. Provider 数据模型与 API
   - Add SQLite table: `agent_providers`
   - Add Tauri commands: list/create/update/delete/duplicate/reorder/set_default
   - Verify: Rust unit tests cover CRUD and default uniqueness per `agentType`

2. Provider 列表页
   - Add “Agent 代理” module or settings tab
   - Cards show name, baseUrl, model, default, lastTestStatus
   - Verify: React tests cover empty/list/default/edit/delete entry

3. Provider 编辑页
   - Implement screenshot fields for Codex/OpenAI-compatible
   - Add API Key reveal and full URL toggle
   - Verify: form validation and save test

4. 测试台复用
   - Add provider-to-`ChannelApiTestRunInput` adapter
   - Card/edit page can run standard/diagnostic test
   - Verify: provider test updates lastTestStatus and channel test history remains queryable

5. 模型列表拉取
   - Add OpenAI-compatible model fetch command
   - Verify: URL candidate generation tests and frontend dropdown test

6. Codex config preview/write
   - Generate `auth.json` and `config.toml` preview from provider
   - Add backup before write
   - Verify: dry-run preview test and write-path integration test with temp dir

## Session Log

- 2026-05-04: Initial ideation incorrectly interpreted “Agent 管理” as Agent profile/rules migration.
- 2026-05-04: Scope corrected after user provided cc-switch screenshots. Main target is provider/proxy management, model fetch, endpoint testing/speed test, and agent config writeback.
