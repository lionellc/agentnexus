import { useCallback, useEffect, useMemo, useState } from "react";

import { agentProviderApi } from "../../../shared/services/api";
import type {
  AgentProviderCapability,
  AgentProviderDeliveryPreview,
  AgentProviderModelFetchResult,
  AgentProviderRecord,
  AgentProviderTestProtocol,
  AgentProviderUpsertInput,
} from "../../../shared/types";
import { AGENT_PRESETS } from "../../settings/components/data-settings/agentPresets";

export type EnabledAgentProviderPreset = {
  id: string;
  name: string;
  rootDirSuffix: string;
  ruleFile: string;
};

export type AgentProviderDraft = {
  id?: string;
  agentPresetId: string;
  name: string;
  websiteUrl: string;
  notes: string;
  protocol: AgentProviderTestProtocol;
  baseUrl: string;
  isFullUrl: boolean;
  model: string;
  apiKey: string;
  isDefault: boolean;
};

const DEFAULT_AGENT_PRESET_ID = "codex";

const DEFAULT_DRAFT: AgentProviderDraft = {
  agentPresetId: DEFAULT_AGENT_PRESET_ID,
  name: "",
  websiteUrl: "",
  notes: "",
  protocol: "openai",
  baseUrl: "",
  isFullUrl: false,
  model: "",
  apiKey: "",
  isDefault: false,
};

export function useAgentProvidersController(enabledPresets: EnabledAgentProviderPreset[]) {
  const [capabilities, setCapabilities] = useState<AgentProviderCapability[]>([]);
  const [providers, setProviders] = useState<AgentProviderRecord[]>([]);
  const [selectedAgentId, setSelectedAgentId] = useState("all");
  const [selectedProviderId, setSelectedProviderId] = useState<string | null>(null);
  const [draft, setDraft] = useState<AgentProviderDraft>(DEFAULT_DRAFT);
  const [view, setView] = useState<"list" | "editor">("list");
  const [deliveryOpen, setDeliveryOpen] = useState(false);
  const [query, setQuery] = useState("");
  const [loading, setLoading] = useState(false);
  const [saving, setSaving] = useState(false);
  const [testingId, setTestingId] = useState<string | null>(null);
  const [fetchingModels, setFetchingModels] = useState(false);
  const [modelFetchResult, setModelFetchResult] = useState<AgentProviderModelFetchResult | null>(null);
  const [deliveryPreview, setDeliveryPreview] = useState<AgentProviderDeliveryPreview | null>(null);
  const [error, setError] = useState<string | null>(null);

  const capabilityByAgent = useMemo(
    () => new Map(capabilities.map((item) => [item.agentPresetId, item])),
    [capabilities],
  );
  const enabledAgentIds = useMemo(() => new Set(enabledPresets.map((preset) => preset.id)), [enabledPresets]);
  const visibleProviders = useMemo(
    () => providers.filter((provider) => enabledAgentIds.has(provider.agentPresetId)),
    [enabledAgentIds, providers],
  );
  const filteredProviders = useMemo(() => {
    const q = query.trim().toLowerCase();
    return visibleProviders.filter((provider) => {
      if (selectedAgentId !== "all" && provider.agentPresetId !== selectedAgentId) {
        return false;
      }
      if (!q) {
        return true;
      }
      return `${provider.name} ${provider.baseUrl} ${provider.model} ${provider.notes}`.toLowerCase().includes(q);
    });
  }, [query, selectedAgentId, visibleProviders]);
  const selectedProvider = visibleProviders.find((item) => item.id === selectedProviderId) ?? null;

  const load = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const [matrix, list] = await Promise.all([
        agentProviderApi.capabilityMatrix(),
        agentProviderApi.list({}),
      ]);
      setCapabilities(matrix);
      setProviders(list);
      setSelectedProviderId((current) => {
        const nextVisibleProviders = list.filter((provider) => enabledAgentIds.has(provider.agentPresetId));
        if (current && nextVisibleProviders.some((provider) => provider.id === current)) {
          return current;
        }
        return nextVisibleProviders[0]?.id ?? null;
      });
    } catch (err) {
      setError(err instanceof Error ? err.message : "加载 Agent provider 失败");
    } finally {
      setLoading(false);
    }
  }, [enabledAgentIds]);

  useEffect(() => {
    void load();
  }, [load]);

  useEffect(() => {
    if (selectedProvider) {
      setDraft(recordToDraft(selectedProvider));
      setModelFetchResult(null);
      setDeliveryPreview(null);
    }
  }, [selectedProvider]);

  useEffect(() => {
    if (selectedAgentId !== "all" && !enabledAgentIds.has(selectedAgentId)) {
      setSelectedAgentId("all");
    }
    setSelectedProviderId((current) => {
      if (current && visibleProviders.some((provider) => provider.id === current)) {
        return current;
      }
      return visibleProviders[0]?.id ?? null;
    });
  }, [enabledAgentIds, selectedAgentId, visibleProviders]);

  const startCreate = useCallback((agentPresetId?: string) => {
    const fallbackAgent = enabledPresets[0]?.id ?? DEFAULT_AGENT_PRESET_ID;
    const targetAgent = agentPresetId && agentPresetId !== "all" && enabledAgentIds.has(agentPresetId)
      ? agentPresetId
      : fallbackAgent;
    if (!enabledAgentIds.has(targetAgent)) {
      setError("请先在设置中启用 Agent");
      return;
    }
    const capability = capabilityByAgent.get(targetAgent);
    setSelectedProviderId(null);
    setDraft({
      ...DEFAULT_DRAFT,
      agentPresetId: targetAgent,
      protocol: capability?.testProtocol ?? "openai",
    });
    setView("editor");
    setModelFetchResult(null);
    setDeliveryPreview(null);
  }, [capabilityByAgent, enabledAgentIds, enabledPresets]);

  const startEdit = useCallback(async (provider: AgentProviderRecord) => {
    setSelectedProviderId(provider.id);
    setDraft(recordToDraft(provider));
    setView("editor");
    setModelFetchResult(null);
    setDeliveryPreview(null);
    setError(null);
    try {
      const detail = await agentProviderApi.get(provider.id);
      setDraft(recordToDraft(detail));
    } catch (err) {
      setError(err instanceof Error ? err.message : "加载 provider 密钥失败");
    }
  }, []);

  const backToList = useCallback(() => {
    setView("list");
    setModelFetchResult(null);
  }, []);

  const updateDraft = useCallback((patch: Partial<AgentProviderDraft>) => {
    setDraft((current) => ({ ...current, ...patch }));
  }, []);

  const save = useCallback(async () => {
    setSaving(true);
    setError(null);
    try {
      const input: AgentProviderUpsertInput = {
        id: draft.id,
        agentPresetId: draft.agentPresetId,
        name: draft.name,
        websiteUrl: draft.websiteUrl,
        notes: draft.notes,
        protocol: draft.protocol,
        baseUrl: draft.baseUrl,
        isFullUrl: draft.isFullUrl,
        model: draft.model,
        apiKey: draft.apiKey.trim() || undefined,
        isDefault: draft.isDefault,
      };
      const saved = await agentProviderApi.upsert(input);
      await load();
      setSelectedProviderId(saved.id);
      setView("list");
    } catch (err) {
      setError(err instanceof Error ? err.message : "保存 provider 失败");
    } finally {
      setSaving(false);
    }
  }, [draft, load]);

  const remove = useCallback(async (id: string) => {
    setError(null);
    await agentProviderApi.delete({ id });
    await load();
    if (selectedProviderId === id) {
      setSelectedProviderId(null);
    }
  }, [load, selectedProviderId]);

  const setDefault = useCallback(async (id: string) => {
    setError(null);
    const updated = await agentProviderApi.setDefault(id);
    await load();
    setSelectedProviderId(updated.id);
  }, [load]);

  const duplicate = useCallback(async (id: string) => {
    setError(null);
    const duplicated = await agentProviderApi.duplicate(id);
    await load();
    setSelectedProviderId(duplicated.id);
  }, [load]);

  const testProvider = useCallback(async (id: string) => {
    setTestingId(id);
    setError(null);
    try {
      const result = await agentProviderApi.test(id);
      await load();
      setSelectedProviderId(result.provider.id);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Provider 测试失败");
    } finally {
      setTestingId(null);
    }
  }, [load]);

  const fetchModels = useCallback(async () => {
    setFetchingModels(true);
    setModelFetchResult(null);
    setError(null);
    try {
      const result = await agentProviderApi.fetchModels({
        id: draft.id,
        protocol: draft.protocol,
        baseUrl: draft.baseUrl,
        apiKey: draft.apiKey.trim() || undefined,
      });
      setModelFetchResult(result);
      if (result.status === "success" && result.models[0]) {
        setDraft((current) => ({ ...current, model: result.models[0] }));
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : "模型列表拉取失败");
    } finally {
      setFetchingModels(false);
    }
  }, [draft]);

  const previewDelivery = useCallback(async () => {
    if (!draft.id) {
      setError("请先保存 provider 再预览配置交付");
      return;
    }
    setError(null);
    const preview = await agentProviderApi.deliveryPreview({
      providerId: draft.id,
      agentPresetId: draft.agentPresetId,
    });
    setDeliveryPreview(preview);
    setDeliveryOpen(true);
  }, [draft.agentPresetId, draft.id]);

  const generateManualArtifact = useCallback(async () => {
    if (!draft.id) {
      return;
    }
    const result = await agentProviderApi.deliveryGenerateManualArtifact({
      providerId: draft.id,
      agentPresetId: draft.agentPresetId,
    });
    setDeliveryPreview(result.preview);
    await load();
  }, [draft.agentPresetId, draft.id, load]);

  const applyDelivery = useCallback(async () => {
    if (!draft.id) {
      return;
    }
    setError(null);
    try {
      const result = await agentProviderApi.deliveryApply({
        providerId: draft.id,
        agentPresetId: draft.agentPresetId,
      });
      await load();
      setSelectedProviderId(result.provider.id);
      setDeliveryOpen(false);
    } catch (err) {
      setError(err instanceof Error ? err.message : "配置应用失败");
    }
  }, [draft.agentPresetId, draft.id, load]);

  const verifyDelivery = useCallback(async () => {
    if (!draft.id) {
      return;
    }
    await agentProviderApi.deliveryVerify({
      providerId: draft.id,
      agentPresetId: draft.agentPresetId,
    });
    await load();
  }, [draft.agentPresetId, draft.id, load]);

  return {
    presets: enabledPresets,
    allPresetCount: AGENT_PRESETS.length,
    capabilities,
    capabilityByAgent,
    providers: visibleProviders,
    filteredProviders,
    selectedAgentId,
    selectedProvider,
    selectedProviderId,
    draft,
    view,
    deliveryOpen,
    query,
    loading,
    saving,
    testingId,
    fetchingModels,
    modelFetchResult,
    deliveryPreview,
    error,
    setSelectedAgentId,
    setSelectedProviderId,
    setDeliveryOpen,
    setQuery,
    startCreate,
    startEdit,
    backToList,
    updateDraft,
    save,
    remove,
    setDefault,
    duplicate,
    testProvider,
    fetchModels,
    previewDelivery,
    generateManualArtifact,
    applyDelivery,
    verifyDelivery,
    reload: load,
  };
}

function recordToDraft(provider: AgentProviderRecord): AgentProviderDraft {
  return {
    id: provider.id,
    agentPresetId: provider.agentPresetId,
    name: provider.name,
    websiteUrl: provider.websiteUrl,
    notes: provider.notes,
    protocol: provider.protocol,
    baseUrl: provider.baseUrl,
    isFullUrl: provider.isFullUrl,
    model: provider.model,
    apiKey: provider.apiKey ?? "",
    isDefault: provider.isDefault,
  };
}
