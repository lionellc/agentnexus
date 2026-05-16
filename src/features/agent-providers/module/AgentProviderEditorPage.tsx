import { Button, Input, Select, Switch } from "@douyinfe/semi-ui-19";
import { ArrowLeft, Download, Eye, Save } from "lucide-react";

import type { AgentProviderCapability, AgentProviderModelFetchResult, AgentProviderRecord, AgentProviderTestProtocol } from "../../../shared/types";
import { PlatformPresetIcon } from "../../settings/components/data-settings/PlatformPresetIcon";
import { Field, buildPreview } from "./AgentProviderParts";
import type { AgentProviderDraft, EnabledAgentProviderPreset } from "../hooks/useAgentProvidersController";

type AgentProviderEditorPageProps = {
  l: (zh: string, en: string) => string;
  presets: EnabledAgentProviderPreset[];
  draft: AgentProviderDraft;
  selectedProvider: AgentProviderRecord | null;
  selectedCapability?: AgentProviderCapability;
  capabilityByAgent: Map<string, AgentProviderCapability>;
  saving: boolean;
  fetchingModels: boolean;
  modelFetchResult: AgentProviderModelFetchResult | null;
  onBack: () => void;
  onSave: () => void;
  onChange: (patch: Partial<AgentProviderDraft>) => void;
  onFetchModels: () => void;
  onPreviewDelivery: () => void;
};

export function AgentProviderEditorPage({
  l,
  presets,
  draft,
  selectedProvider,
  selectedCapability,
  capabilityByAgent,
  saving,
  fetchingModels,
  modelFetchResult,
  onBack,
  onSave,
  onChange,
  onFetchModels,
  onPreviewDelivery,
}: AgentProviderEditorPageProps) {
  return (
    <section className="rounded-md border border-border bg-white p-5 dark:bg-slate-900">
      <div className="mb-5 flex flex-wrap items-center justify-between gap-3">
        <div className="flex items-center gap-3">
          <Button icon={<ArrowLeft className="h-4 w-4" />} onClick={onBack} />
          <PlatformPresetIcon platformId={draft.agentPresetId} size={36} />
          <div>
            <h1 className="text-xl font-semibold text-foreground">{draft.id ? l("编辑供应商", "Edit Provider") : l("新增供应商", "New Provider")}</h1>
            <div className="text-sm text-muted-foreground">{selectedCapability?.deliveryLevel ?? "not_configured"} · {selectedCapability?.testProtocol ?? "openai"}</div>
          </div>
        </div>
        <div className="flex gap-2">
          <Button icon={<Eye className="h-4 w-4" />} disabled={!draft.id} onClick={onPreviewDelivery}>
            {l("配置交付", "Delivery")}
          </Button>
          <Button icon={<Save className="h-4 w-4" />} theme="solid" type="primary" loading={saving} onClick={onSave}>
            {l("保存", "Save")}
          </Button>
        </div>
      </div>

      <div className="grid gap-4 lg:grid-cols-2">
        <Field label={l("Agent", "Agent")}>
          <Select
            value={draft.agentPresetId}
            className="w-full"
            optionList={presets.map((preset) => ({ label: preset.name, value: preset.id }))}
            onChange={(value) => {
              const agentPresetId = String(value);
              const capability = capabilityByAgent.get(agentPresetId);
              onChange({ agentPresetId, protocol: capability?.testProtocol ?? draft.protocol });
            }}
          />
        </Field>
        <Field label={l("供应商名称", "Provider Name")}>
          <Input value={draft.name} placeholder="OpenAI Official" onChange={(value) => onChange({ name: value })} />
        </Field>
        <Field label={l("备注", "Notes")}>
          <Input value={draft.notes} placeholder={l("例如：公司专用账号", "Example: company account")} onChange={(value) => onChange({ notes: value })} />
        </Field>
        <Field label={l("官网链接", "Website")}>
          <Input value={draft.websiteUrl} placeholder="https://example.com" onChange={(value) => onChange({ websiteUrl: value })} />
        </Field>
      </div>

      <div className="mt-4 grid gap-4 lg:grid-cols-[180px_1fr]">
        <Field label={l("测试协议", "Protocol")}>
          <Select
            value={draft.protocol}
            className="w-full"
            optionList={[
              { label: "OpenAI-compatible", value: "openai" },
              { label: "Anthropic-compatible", value: "anthropic" },
              { label: "Bedrock", value: "bedrock" },
              { label: l("不支持自动测试", "Unsupported"), value: "unsupported" },
            ]}
            onChange={(value) => onChange({ protocol: value as AgentProviderTestProtocol })}
          />
        </Field>
        <Field label={l("API 请求地址", "API Endpoint")}>
          <Input value={draft.baseUrl} placeholder="https://api.example.com" onChange={(value) => onChange({ baseUrl: value })} />
        </Field>
      </div>

      <div className="mt-4 flex flex-wrap items-end gap-4">
        <div className="flex items-center gap-2 rounded-md border border-border px-3 py-2 text-sm">
          <Switch checked={draft.isFullUrl} onChange={(checked) => onChange({ isFullUrl: Boolean(checked) })} />
          <span>{l("完整 URL", "Full URL")}</span>
        </div>
        <div className="flex items-center gap-2 rounded-md border border-border px-3 py-2 text-sm">
          <Switch checked={draft.isDefault} onChange={(checked) => onChange({ isDefault: Boolean(checked) })} />
          <span>{l("设为默认", "Default")}</span>
        </div>
        <Button icon={<Download className="h-4 w-4" />} loading={fetchingModels} disabled={draft.protocol !== "openai"} onClick={onFetchModels}>
          {l("获取模型列表", "Fetch Models")}
        </Button>
      </div>

      <div className="mt-4 grid gap-4 lg:grid-cols-2">
        <Field label="API Key">
          <Input
            mode="password"
            name={`agent-provider-api-key-${draft.id ?? "new"}`}
            autoComplete="off"
            data-lpignore="true"
            data-1p-ignore="true"
            value={draft.apiKey}
            placeholder={selectedProvider?.secretHint || "sk-..."}
            onChange={(value) => onChange({ apiKey: value })}
          />
        </Field>
        <Field label={l("模型名称", "Model")}>
          <Input value={draft.model} placeholder="gpt-5.5" onChange={(value) => onChange({ model: value })} />
        </Field>
      </div>

      {modelFetchResult ? (
        <div className="mt-3 rounded-md border border-amber-200 bg-amber-50 px-3 py-2 text-sm text-amber-800 dark:border-amber-900 dark:bg-amber-950/30 dark:text-amber-200">
          {modelFetchResult.status === "success"
            ? l(`已获取 ${modelFetchResult.models.length} 个模型`, `${modelFetchResult.models.length} models fetched`)
            : modelFetchResult.message ?? modelFetchResult.status}
        </div>
      ) : null}

      <section className="mt-5 rounded-md border border-border p-4">
        <h2 className="mb-3 text-sm font-semibold text-foreground">{l("auth/config JSON 预览", "auth/config JSON Preview")}</h2>
        <pre className="max-h-64 overflow-auto rounded-md bg-slate-950 p-3 text-xs text-slate-100">
          {JSON.stringify(buildPreview(draft), null, 2)}
        </pre>
      </section>
    </section>
  );
}
