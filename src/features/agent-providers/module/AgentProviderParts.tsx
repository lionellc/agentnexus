import { Button, Tag } from "@douyinfe/semi-ui-19";
import { Copy, FlaskConical, Plus, Star, Trash2 } from "lucide-react";
import type { ReactNode } from "react";

import type { AgentProviderRecord } from "../../../shared/types";
import { PlatformPresetIcon } from "../../settings/components/data-settings/PlatformPresetIcon";
import { getAgentPresetById } from "../../settings/components/data-settings/agentPresets";

export function Field({ label, children }: { label: string; children: ReactNode }) {
  return (
    <label className="space-y-1 text-sm">
      <span className="font-medium text-foreground">{label}</span>
      {children}
    </label>
  );
}

export function AgentFilterButton({
  active,
  label,
  agentId,
  onClick,
}: {
  active: boolean;
  label: string;
  agentId?: string;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      className={`flex h-9 items-center gap-2 rounded-md border px-3 text-sm transition ${
        active
          ? "border-primary bg-white text-primary shadow-sm dark:bg-slate-900"
          : "border-border bg-white text-slate-600 hover:text-slate-950 dark:bg-slate-900 dark:text-slate-300"
      }`}
      onClick={onClick}
    >
      {agentId ? <PlatformPresetIcon platformId={agentId} size={18} /> : null}
      <span>{label}</span>
    </button>
  );
}

export function ProviderCard({
  provider,
  active,
  testing,
  l,
  onSelect,
  onTest,
  onDefault,
  onDuplicate,
  onDelete,
}: {
  provider: AgentProviderRecord;
  active: boolean;
  testing: boolean;
  l: (zh: string, en: string) => string;
  onSelect: () => void;
  onTest: () => void;
  onDefault: () => void;
  onDuplicate: () => void;
  onDelete: () => void;
}) {
  const preset = getAgentPresetById(provider.agentPresetId);
  return (
    <article className={`rounded-md border p-3 transition ${active ? "border-primary bg-blue-50/50 dark:bg-blue-950/20" : "border-border bg-white dark:bg-slate-900"}`}>
      <button type="button" className="block w-full text-left" onClick={onSelect}>
        <div className="flex items-start gap-3">
          <PlatformPresetIcon platformId={provider.agentPresetId} size={32} />
          <div className="min-w-0 flex-1">
            <div className="flex items-center gap-2">
              <h3 className="truncate text-sm font-semibold text-foreground">{provider.name}</h3>
              {provider.isDefault ? <Tag color="blue">{l("默认", "Default")}</Tag> : null}
              {provider.isSystem ? <Tag color="green">{l("官方", "Official")}</Tag> : null}
            </div>
            <div className="mt-1 truncate text-sm text-blue-600">{provider.baseUrl}</div>
            <div className="mt-1 flex flex-wrap gap-1 text-xs text-muted-foreground">
              <span>{preset?.name ?? provider.agentPresetId}</span>
              <span>·</span>
              <span>{provider.model}</span>
              <span>·</span>
              <span>{provider.secretHint || l("未保存密钥", "No secret")}</span>
            </div>
          </div>
        </div>
      </button>
      <div className="mt-3 flex flex-wrap items-center gap-2">
        <Tag color={statusColor(provider.lastTestStatus)}>{provider.lastTestStatus}</Tag>
        <Tag>{provider.configDeliveryStatus}</Tag>
        <div className="ml-auto flex gap-1">
          <Button size="small" icon={<FlaskConical className="h-3.5 w-3.5" />} loading={testing} onClick={onTest} />
          <Button size="small" icon={<Star className="h-3.5 w-3.5" />} onClick={onDefault} />
          <Button size="small" icon={<Copy className="h-3.5 w-3.5" />} onClick={onDuplicate} />
          <Button
            size="small"
            type="danger"
            icon={<Trash2 className="h-3.5 w-3.5" />}
            disabled={provider.isSystem}
            title={provider.isSystem ? l("官方默认供应商不可删除", "Official provider cannot be deleted") : l("删除", "Delete")}
            onClick={onDelete}
          />
        </div>
      </div>
    </article>
  );
}

export function EmptyState({
  title,
  description,
  onCreate,
  actionLabel = "新增供应商",
}: {
  title: string;
  description: string;
  onCreate?: () => void;
  actionLabel?: string;
}) {
  return (
    <div className="rounded-md border border-dashed border-border p-6 text-center">
      <div className="text-sm font-semibold text-foreground">{title}</div>
      <div className="mt-1 text-sm text-muted-foreground">{description}</div>
      {onCreate ? (
        <Button className="mt-4" icon={<Plus className="h-4 w-4" />} onClick={onCreate}>
          {actionLabel}
        </Button>
      ) : null}
    </div>
  );
}

export function buildPreview(draft: { name: string; baseUrl: string; model: string; apiKey: string }) {
  return {
    provider: draft.name,
    base_url: draft.baseUrl,
    model: draft.model,
    api_key: draft.apiKey ? "••••••••" : "",
  };
}

function statusColor(status: AgentProviderRecord["lastTestStatus"]) {
  if (status === "success") {
    return "green";
  }
  if (status === "failed" || status === "timeout") {
    return "red";
  }
  if (status === "unsupported") {
    return "grey";
  }
  return "blue";
}
