---
date: 2026-05-04
topic: agent-provider-proxy-management
---

# Agent 代理与供应商管理需求

## Problem Frame

AgentNexus 已经有全局 Agent 规则、Agent preset、技能管理、模型使用统计和渠道 API 测试台，但用户仍缺少一个像 cc-switch 截图那样的入口，用来管理各类 Agent 使用的模型代理/供应商配置。现在用户可以临时在测试台填写 Base URL、API Key、模型并运行测试，但这些配置无法沉淀为可复用的 provider，也不能统一应用到 Codex、Claude、Gemini、OpenCode 等 Agent 的本地配置。

本次能力要把“可测试的渠道”升级为“可管理、可测速、可应用到 Agent 的供应商代理”。用户选择的首版范围是多 Agent 全量，因此不是只覆盖 Codex，而是把 AgentNexus 当前内置的 14 个 Agent preset 全部纳入同一套管理体验：Codex、Claude、Gemini、GitHub Copilot、Cursor、Windsurf、Kiro、Trae、OpenCode、Roo Code、Amp、OpenClaw、Qoder、CodeBuddy。

“多 Agent 全量”的产品含义是全量纳管、分层交付：14 个 Agent 都必须出现在管理、筛选、provider 归属、状态展示和配置交付流程中；自动写入、手动配置产物、写后验证会按每个 Agent 的真实能力分层展示。核心目标是复刻 cc-switch 两个页面的产品价值：供应商列表和供应商编辑页，同时接入 AgentNexus 现有渠道 API 测试台。非目标是复制 cc-switch 的完整代理接管、托盘、自动 failover 或运行时热切换。

## Primary User Journey

1. 用户进入 Agent 代理/供应商管理页，选择一个 Agent 类型。
2. 用户新增 provider，填写名称、Base URL 或完整 URL、API Key、模型名和备注。
3. 用户运行基础测试或测速，确认 provider 可用。
4. 用户保存 provider，并把它设为该 Agent 在 AgentNexus 内的默认 provider。
5. 用户进入配置交付流程，预览将应用到目标 Agent 的配置。
6. 系统根据该 Agent 的能力执行自动写入，或生成手动配置产物和验证入口。
7. 用户回到列表，看到 provider 可用性状态和 Agent 配置交付状态。

## Requirements

**入口与范围**

- R1. 系统必须提供一个明确的“Agent 代理/供应商管理”入口，用于管理 Agent 使用的模型供应商、代理端点、API Key、模型名、默认 provider 和配置交付状态。
- R2. 首版必须把 AgentNexus 当前内置的 14 个 Agent preset 全部纳入管理体验，不能只展示或实现 Codex、Claude、Gemini 子集。
- R3. 14 个 Agent 的能力必须以矩阵展示和驱动体验，至少包含：Agent 可见性、provider 归属、支持的测试协议、模型自动拉取能力、自动写入能力、手动配置产物、写后验证能力。
- R4. 页面必须支持按 Agent 类型切换或过滤 provider；默认视图展示全部 provider，并提供 Agent tabs 或等价筛选控件。
- R5. 该入口必须与现有“渠道 API 测试台”区分定位：供应商管理负责保存和维护 provider，测试台负责展示更完整的运行历史、响应体和诊断详情。

**供应商列表**

- R6. 供应商列表必须支持新增、编辑、删除、设为默认；复制和排序为首版 should-have，不应阻塞新增、保存、测试、配置交付闭环。
- R7. 每个 provider card 必须至少展示供应商名称、Agent 类型、端点摘要、模型名、默认标识、最近测试状态、最近测试时间、配置交付状态。
- R8. Card 状态优先级必须明确：默认 provider 与配置交付状态优先展示，最近测试状态作为次级摘要；错误状态展示短文案，详情进入测试台或配置结果页。
- R9. 页面必须提供三类空态：全局无 provider、当前 Agent 无 provider、筛选无结果；每类空态都必须给出下一步操作。
- R10. “设为默认 provider”只改变 AgentNexus 内部默认选择，不自动写入外部 Agent 配置。是否应用到目标 Agent 必须通过配置交付流程完成。

**供应商编辑**

- R11. 编辑页必须覆盖 cc-switch 截图中的核心字段：供应商名称、备注、官网链接、API Key、API 请求地址、完整 URL 开关、模型名称、auth/config JSON 预览区域。
- R12. 新增、编辑、复制三种模式必须有一致表单行为：必填项校验、字段级错误、保存按钮状态、保存成功去向、取消/返回策略、未保存变更拦截。
- R13. API 请求地址必须支持两种语义：基础 Base URL 和完整请求 URL。完整 URL 开关打开时，系统必须明确告诉用户当前地址会按完整端点处理。
- R14. JSON 区域首版默认作为只读预览和逃生口。若后续允许高级编辑，必须先定义表单字段与 JSON 字段的优先级、校验规则和敏感字段脱敏规则。
- R15. 编辑页必须提供“获取模型列表”入口；选择模型只填入表单，不自动保存 provider。
- R16. 编辑页必须提供“管理与测速”入口，用于对当前 provider 端点做连通性、延迟、首字/首响应和错误摘要检查。

**测试与测速**

- R17. Provider 测试必须复用现有渠道 API 测试台的协议能力和结果口径，不能另起一套互不相通的测试历史。
- R18. 列表页和编辑页只是 provider 测试的发起入口和摘要入口；所有测试运行都必须落到渠道 API 测试台同一结果模型中，provider 只保存最近一次摘要和跳转引用。
- R19. Provider 发起的测试必须在结果中保留 provider id、Agent preset id 和协议；普通测试台手工运行不能误覆盖 provider 最近状态。
- R20. Provider 测试结果必须回写 provider 的最近状态，包括 `idle`、`running`、`success`、`degraded`、`failed`、`timeout`、`unsupported`、`cancelled`。
- R21. 运行中必须禁用重复触发同一 provider 的测试；失败后必须提供重试和跳转测试台详情。
- R22. 测试协议边界必须保持为 OpenAI-compatible、Anthropic-compatible 和 Bedrock。无法归入这三类协议的 Agent/provider 必须显示“不支持自动测试”，但仍可管理 provider 并进入配置交付流程。
- R23. 三类协议必须定义最低可测标准：必填字段、测试请求类型、成功判定、超时默认值、错误分类和是否支持模型发现。Bedrock 不能被伪装成 Anthropic-compatible。

**模型列表拉取**

- R24. OpenAI-compatible provider 必须支持通过模型列表接口拉取模型候选，并在模型输入框中展示可搜索候选项。
- R25. Anthropic-compatible、Bedrock 和其他不支持模型发现的 provider 不作为自动模型拉取验收项；页面必须明确展示“不支持自动拉取”，并保留手工填写模型名能力。
- R26. 模型拉取必须覆盖 `loading`、`empty`、`success`、`failed`、`unsupported` 状态；失败时展示可操作错误：鉴权失败、端点不可达、响应格式不兼容、超时或未知错误。
- R27. 模型拉取请求头和密钥不得进入日志或历史；失败详情只能展示脱敏后的 endpoint 摘要、状态码和分类原因。

**配置交付**

- R28. 系统必须为 14 个内置 Agent preset 提供统一的 provider 配置交付入口和状态展示。配置交付状态必须至少包括 `not_configured`、`auto_write_supported`、`manual_artifact_supported`、`verification_only`、`applied`、`manual_artifact_generated`、`user_marked_applied`、`verified_applied`、`failed`、`drift_unknown`、`drift_detected`。
- R29. 配置交付流程必须一致：选择 Agent -> 选择 provider -> 预览/diff -> 自动写入或生成手动配置产物 -> 结果页 -> 返回列表或继续配置。
- R30. 自动写入本地文件前必须展示可读预览或 diff，让用户知道会影响哪个 Agent、哪个配置位置、哪些关键字段会变化。
- R31. 自动写入本地文件前必须创建文件备份；写入失败时必须保留原配置，并展示失败原因。手动配置产物不声称可自动回滚，但必须保留本次生成内容和可读预览。
- R32. 自动写入不可行时，手动配置产物的最小形态必须包含：目标路径或外部入口、待写入字段、用户动作步骤、AgentNexus 可执行的验证方式。缺少任一项时，不能标记为已交付闭环。
- R33. 只有系统能读取目标配置并匹配关键字段时，才能显示 `verified_applied`；用户手动点击完成只能进入 `user_marked_applied`；无法验证时必须显示 `drift_unknown` 或等价状态。
- R34. 写入完成或手动产物生成后，provider 列表必须展示该 Agent 的配置交付状态。Provider 测试可用性和 Agent 配置交付状态必须分开展示。

**安全与敏感信息**

- R35. API Key、Bearer Token 等密钥必须进入系统安全存储或等价加密存储；业务表只能保存 secret reference、摘要或脱敏展示值。
- R36. 密钥不得进入普通日志、测试历史、配置预览持久化缓存、错误详情、模型拉取历史或应用内事件记录。
- R37. API Key、Bearer Token 等敏感字段必须默认脱敏展示；显隐只作用于当前会话和当前字段，切页、刷新、保存后必须恢复隐藏。
- R38. 编辑态可以由用户主动显隐密钥；预览、diff、列表、历史、错误详情、备份清单和配置结果页一律只展示脱敏值，并用字段存在性或变化标记替代明文。
- R39. 手动配置产物默认使用占位符或 secret reference。只有用户显式点击显示或复制密钥时才短时暴露明文，并且该动作不得进入应用内历史。
- R40. JSON 预览、diff、复制、导出、错误提示必须复用同一套递归脱敏规则，至少覆盖 key 名包含 `api_key`、`token`、`secret`、`password`、`authorization`、`cookie`、`client_secret`、`access_key`、`session` 的字段。
- R41. 自动写入备份必须有受限文件权限、脱敏备份清单和删除入口；如备份必须包含密钥，UI、日志和测试历史不得展示备份内明文。
- R42. 测试历史保存前必须统一清洗 Authorization、API key 字段、cookie、query token、auth/config JSON、环境变量样式密钥；响应体只保留截断后的脱敏摘要。

**状态、排障与可访问性**

- R43. 页面必须区分 provider 可用性状态、AgentNexus 默认 provider 状态、Agent 配置交付状态。一个 provider 可能测试可用，但尚未应用到某个 Agent。
- R44. 错误提示必须面向排障：用户应能区分 Key 错误、端点错误、模型错误、协议错误、网络超时、配置文件读取失败、配置文件写入失败、验证失败。
- R45. 页面必须避免把高级 JSON 当作主操作方式。常用字段必须可表单化编辑，JSON 只作为配置预览和必要逃生口。
- R46. 所有 card actions 必须可键盘聚焦和触发；Agent tab 必须有可识别选中态；API Key 显隐按钮必须有可理解的标签；模型下拉必须支持键盘选择；测试状态不能只依赖颜色表达。

## Success Criteria

- Provider 管理入口展示 14 个内置 Agent preset，并能按 Agent 过滤 provider。
- 全局无 provider、当前 Agent 无 provider、筛选无结果三类空态均可触达新增 provider。
- 任意内置 Agent 都能创建 provider，保存名称、端点、API Key secret reference、模型名和备注。
- Provider card 显示名称、Agent 类型、端点摘要、模型名、默认标识、最近测试状态、最近测试时间、配置交付状态。
- OpenAI-compatible provider 能拉取模型列表；其他协议清楚显示不支持自动拉取并允许手工填写模型名。
- 从 provider 列表或编辑页发起测试后，provider 最近状态会更新，并能跳转到关联的渠道测试详情。
- 设为默认 provider 不会静默写入外部 Agent 配置；配置应用必须走预览/确认/交付流程。
- 14 个内置 Agent 都在配置能力矩阵中标注自动写入、手动配置产物或验证能力；自动写入不可行时，手动产物必须包含目标路径或外部入口、待写入字段、用户动作步骤和验证方式。
- 自动写入本地文件前有预览/diff 和文件备份；手动配置产物不声称可自动回滚。
- 只有系统验证目标配置匹配关键字段时，状态才能显示 `verified_applied`。
- 敏感信息不会出现在列表、测试历史、错误详情、模型拉取失败详情、配置预览、diff、备份清单或应用内日志中。
- API Key 显隐只影响当前会话当前字段，切页、刷新、保存后恢复隐藏。

## Scope Boundaries

- 不复制 cc-switch 的托盘、系统代理接管、全局热切换、自动代理运行时或 proxy takeover。
- 不做自动 failover、自动选择最快 endpoint、自动路由采样切换或后台定时巡检。
- 不把 usage quota、费用统计或订阅额度塞进 provider card；这些属于 usage 模块的后续扩展。
- 不新增 Agent 编排、Agent profile 运行预算或多 Agent 协作拓扑；本需求只管理模型供应商代理。
- 不把 Bedrock 混成 Anthropic-compatible；Bedrock 必须保持独立协议语义。
- 不要求第一版完成所有外部供应商的特殊协议适配；OpenAI-compatible、Anthropic-compatible 和 Bedrock 是当前测试协议边界。
- 不要求所有 Agent 具备同质化自动写入能力；但 14 个 Agent 都必须进入统一管理和配置交付矩阵。
- 不要求手动配置产物具备自动回滚能力；只有自动写入本地文件才要求文件备份。

## Key Decisions

- 多 Agent 全量采用“全量纳管、分层交付”：14 个内置 Agent 都进入同一管理体验，但能力按真实配置边界标注。
- 复用渠道 API 测试台：AgentNexus 已有测试台和历史结果，provider 测试应沉淀到同一结果口径。
- 默认 provider 与配置应用分离：默认 provider 是 AgentNexus 内部选择，外部 Agent 配置必须通过配置交付流程应用。
- Provider 状态分层：测试通过不代表已应用到 Agent，用户手动标记也不等于系统验证成功。
- 密钥安全是产品需求，不是实现细节：存储、预览、diff、备份、历史、手动产物都必须统一脱敏。
- 不复制代理运行时：截图需求是管理、测试和配置，不是 cc-switch 的完整代理接管产品。

## Dependencies / Assumptions

- AgentNexus 当前内置 Agent preset 以 `src/features/settings/components/data-settings/agentPresets.ts` 和 Rust 侧对应 preset 为准。
- 现有 `docs/brainstorms/2026-05-02-channel-api-testbench-requirements.md` 定义了渠道测试台的协议、测试结果和历史记录口径，本功能应复用而不是替代它。
- 具体配置格式、写入位置、备份策略、验证方式需要在 planning 阶段逐 Agent 验证；planning 必须先产出 14 Agent 配置能力矩阵，再进入实现分解。

## Alternatives Considered

- **只做 Codex/OpenAI-compatible。** 拒绝，因为用户选择了多 Agent 全量。
- **14 个 Agent 全部等强度自动写入。** 拒绝，因为当前只验证了内置 preset 存在，未验证每个 Agent 都有可靠本地 provider 配置接口。
- **全量纳管、分层交付。** 采纳。它满足多 Agent 全量的产品目标，同时避免把首版成功绑定到所有 Agent 的自动写入可行性。
- **只做 provider 管理和测试，不做配置交付。** 拒绝，因为这不能闭环到实际 Agent 使用。
- **复制 cc-switch 完整代理运行时。** 拒绝，因为它会引入托盘、代理接管、自动切换和 failover，超出截图页面核心价值。
- **把 provider 能力塞进现有渠道 API 测试台。** 拒绝，因为测试台是一次性测试工具，provider 管理需要持久化、默认值、写入状态和配置预览。

## Outstanding Questions

### Resolve Before Planning

- None.

### Deferred to Planning

- [Affects R3/R28-R34][Needs research] 14 个内置 Agent preset 的配置能力矩阵：协议类型、配置位置、自动写入可行性、手动配置产物形态、备份方式、验证方式。
- [Affects R23][Technical] 三类测试协议的最低可测标准：请求类型、成功判定、超时默认值、错误分类和模型发现能力。
- [Affects R35-R42][Technical] 安全存储或等价加密存储的现有能力、密钥引用格式、递归脱敏器复用点。

## Next Steps

-> `/ce:plan docs/brainstorms/2026-05-04-agent-provider-proxy-management-requirements.md` for structured implementation planning. Planning must start by producing the 14 Agent configuration capability matrix before implementation units are finalized.
