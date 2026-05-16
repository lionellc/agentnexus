import type { ChannelApiTestProtocol, ChannelApiTestRunItem } from "./channelApiTest";

export type AgentProviderTestProtocol = ChannelApiTestProtocol | "unsupported";
export type AgentProviderTestStatus =
  | "idle"
  | "running"
  | "success"
  | "degraded"
  | "failed"
  | "timeout"
  | "unsupported"
  | "cancelled";
export type AgentProviderDeliveryStatus =
  | "not_configured"
  | "auto_write_supported"
  | "manual_artifact_supported"
  | "verification_only"
  | "applied"
  | "manual_artifact_generated"
  | "user_marked_applied"
  | "verified_applied"
  | "failed"
  | "drift_unknown"
  | "drift_detected";

export interface AgentProviderCapability {
  agentPresetId: string;
  homeSuffix: string;
  ruleFile: string;
  providerManagement: boolean;
  testProtocol: AgentProviderTestProtocol;
  modelFetch: "supported" | "supported_if_openai_compatible" | "unsupported";
  deliveryLevel: AgentProviderDeliveryStatus;
  verificationLevel: "readback" | "readback_required" | "unknown";
  unsupportedReason?: string | null;
}

export interface AgentProviderRecord {
  id: string;
  agentPresetId: string;
  name: string;
  websiteUrl: string;
  notes: string;
  protocol: AgentProviderTestProtocol;
  baseUrl: string;
  isFullUrl: boolean;
  model: string;
  apiKey?: string | null;
  secretRef?: string | null;
  secretHint: string;
  hasSecret: boolean;
  sortOrder: number;
  isDefault: boolean;
  isSystem: boolean;
  lastTestRunId?: string | null;
  lastTestStatus: AgentProviderTestStatus;
  lastTestAt?: string | null;
  lastTestLatencyMs?: number | null;
  lastTestErrorSummary?: string | null;
  configDeliveryStatus: AgentProviderDeliveryStatus;
  configDeliveryUpdatedAt?: string | null;
  createdAt: string;
  updatedAt: string;
}

export interface AgentProviderListInput {
  agentPresetId?: string;
  query?: string;
}

export interface AgentProviderUpsertInput {
  id?: string;
  agentPresetId: string;
  name: string;
  websiteUrl?: string;
  notes?: string;
  protocol: AgentProviderTestProtocol;
  baseUrl: string;
  isFullUrl?: boolean;
  model: string;
  apiKey?: string;
  sortOrder?: number;
  isDefault?: boolean;
}

export interface AgentProviderDeleteInput {
  id: string;
}

export interface AgentProviderReorderInput {
  agentPresetId: string;
  orderedIds: string[];
}

export interface AgentProviderFetchModelsInput {
  id?: string;
  protocol: AgentProviderTestProtocol;
  baseUrl: string;
  apiKey?: string;
}

export interface AgentProviderModelFetchResult {
  status: "loading" | "empty" | "success" | "failed" | "unsupported";
  models: string[];
  endpoint?: string;
  httpStatus?: number;
  message?: string;
}

export interface AgentProviderTestResult {
  provider: AgentProviderRecord;
  run?: ChannelApiTestRunItem | null;
}

export interface AgentProviderDeliveryInput {
  providerId: string;
  agentPresetId: string;
}

export interface AgentProviderDeliveryPreview {
  providerId: string;
  agentPresetId: string;
  capabilityLevel: AgentProviderDeliveryStatus;
  verificationLevel: string;
  targetSummary: string;
  diff: unknown;
  unsupportedReason?: string | null;
}

export interface AgentProviderManualArtifact {
  target: string;
  fields: Array<{ key: string; value: string }>;
  steps: string[];
  verification: string;
}
