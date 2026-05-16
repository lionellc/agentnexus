import { Button, Input } from "@douyinfe/semi-ui-19";
import { Plus, RefreshCw } from "lucide-react";

import type { AgentProviderRecord } from "../../../shared/types";
import type { EnabledAgentProviderPreset } from "../hooks/useAgentProvidersController";
import { AgentFilterButton, EmptyState, ProviderCard } from "./AgentProviderParts";

type AgentProviderListPageProps = {
  l: (zh: string, en: string) => string;
  presets: EnabledAgentProviderPreset[];
  allPresetCount: number;
  providers: AgentProviderRecord[];
  filteredProviders: AgentProviderRecord[];
  selectedAgentId: string;
  selectedProviderId: string | null;
  query: string;
  loading: boolean;
  testingId: string | null;
  onAgentChange: (agentId: string) => void;
  onQueryChange: (query: string) => void;
  onReload: () => void;
  onCreate: (agentId?: string) => void;
  onEdit: (provider: AgentProviderRecord) => void;
  onTest: (id: string) => void;
  onDefault: (id: string) => void;
  onDuplicate: (id: string) => void;
  onDelete: (id: string) => void;
};

export function AgentProviderListPage({
  l,
  presets,
  allPresetCount,
  providers,
  filteredProviders,
  selectedAgentId,
  selectedProviderId,
  query,
  loading,
  testingId,
  onAgentChange,
  onQueryChange,
  onReload,
  onCreate,
  onEdit,
  onTest,
  onDefault,
  onDuplicate,
  onDelete,
}: AgentProviderListPageProps) {
  const hasEnabledAgents = presets.length > 0;

  return (
    <>
      <div className="mb-5 flex flex-wrap items-start justify-between gap-3">
        <div>
          <h1 className="text-2xl font-semibold text-foreground">{l("Agent 代理与供应商", "Agent Providers")}</h1>
          <p className="mt-2 text-sm text-muted-foreground">
            {l(
              `仅展示设置中已启用的 ${presets.length} 个 Agent，用于管理模型供应商、代理端点、测试状态和配置交付。`,
              `Manage provider endpoints, tests, and config delivery for ${presets.length} enabled agents.`,
            )}
          </p>
        </div>
        <Button icon={<Plus className="h-4 w-4" />} theme="solid" type="primary" disabled={!hasEnabledAgents} onClick={() => onCreate(selectedAgentId)}>
          {l("新增供应商", "New Provider")}
        </Button>
      </div>

      {hasEnabledAgents ? (
        <div className="mb-4 flex flex-wrap items-center gap-2">
          <AgentFilterButton active={selectedAgentId === "all"} label={l("全部", "All")} onClick={() => onAgentChange("all")} />
          {presets.map((preset) => (
            <AgentFilterButton
              key={preset.id}
              active={selectedAgentId === preset.id}
              label={preset.name}
              agentId={preset.id}
              onClick={() => onAgentChange(preset.id)}
            />
          ))}
        </div>
      ) : null}

      <section className="rounded-md border border-border bg-white p-4 dark:bg-slate-900">
        {!hasEnabledAgents ? (
          <EmptyState
            title={l("暂无已启用 Agent", "No enabled agents")}
            description={l(
              `请先到设置中启用需要管理的 Agent。系统内置 ${allPresetCount} 个 Agent，但这里只展示已启用项。`,
              `Enable agents in Settings first. ${allPresetCount} built-in agents exist, but this page only shows enabled ones.`,
            )}
          />
        ) : (
          <>
            <div className="mb-4 flex items-center gap-2">
              <Input value={query} placeholder={l("搜索名称、端点或模型", "Search name, endpoint, or model")} onChange={onQueryChange} />
              <Button icon={<RefreshCw className="h-4 w-4" />} loading={loading} onClick={onReload} />
            </div>
            <div className="grid gap-3 xl:grid-cols-2">
              {filteredProviders.length === 0 ? (
                <EmptyState
                  title={providers.length === 0 ? l("还没有供应商", "No providers yet") : l("没有匹配的供应商", "No matching providers")}
                  description={providers.length === 0 ? l("先为已启用 Agent 新增一个 provider。", "Create a provider for an enabled agent first.") : l("调整 Agent 筛选或搜索条件。", "Adjust the agent filter or search query.")}
                  onCreate={() => onCreate(selectedAgentId)}
                />
              ) : filteredProviders.map((provider) => (
                <ProviderCard
                  key={provider.id}
                  provider={provider}
                  active={provider.id === selectedProviderId}
                  testing={testingId === provider.id}
                  l={l}
                  onSelect={() => onEdit(provider)}
                  onTest={() => onTest(provider.id)}
                  onDefault={() => onDefault(provider.id)}
                  onDuplicate={() => onDuplicate(provider.id)}
                  onDelete={() => onDelete(provider.id)}
                />
              ))}
            </div>
          </>
        )}
      </section>
    </>
  );
}
