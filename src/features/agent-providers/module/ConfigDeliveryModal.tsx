import { Button, Modal } from "@douyinfe/semi-ui-19";
import { Copy, Send, ShieldCheck } from "lucide-react";

import type { AgentProviderCapability, AgentProviderDeliveryPreview } from "../../../shared/types";
import type { AgentProviderDraft } from "../hooks/useAgentProvidersController";

type ConfigDeliveryModalProps = {
  l: (zh: string, en: string) => string;
  open: boolean;
  draft: AgentProviderDraft;
  preview: AgentProviderDeliveryPreview | null;
  capability?: AgentProviderCapability;
  onClose: () => void;
  onManualArtifact: () => void;
  onApply: () => void;
  onVerify: () => void;
};

export function ConfigDeliveryModal({
  l,
  open,
  draft,
  preview,
  capability,
  onClose,
  onManualArtifact,
  onApply,
  onVerify,
}: ConfigDeliveryModalProps) {
  return (
    <Modal
      title={l("配置交付", "Config Delivery")}
      visible={open}
      width={760}
      onCancel={onClose}
      footer={null}
    >
      <div className="space-y-4">
        <div className="rounded-md border border-border p-3 text-sm">
          <div>{l("Agent", "Agent")}: {draft.agentPresetId}</div>
          <div>{l("目标", "Target")}: {preview?.targetSummary ?? capability?.homeSuffix}</div>
          <div>{l("能力", "Capability")}: {preview?.capabilityLevel ?? capability?.deliveryLevel}</div>
          <div>{l("验证", "Verification")}: {preview?.verificationLevel ?? capability?.verificationLevel}</div>
        </div>
        <pre className="max-h-72 overflow-auto rounded-md bg-slate-950 p-3 text-xs text-slate-100">
          {JSON.stringify(preview?.diff ?? {}, null, 2)}
        </pre>
        <div className="flex flex-wrap justify-end gap-2">
          <Button icon={<Copy className="h-4 w-4" />} onClick={onManualArtifact}>
            {l("生成手动产物", "Manual Artifact")}
          </Button>
          <Button theme="solid" icon={<Send className="h-4 w-4" />} onClick={onApply}>
            {l("应用配置", "Apply")}
          </Button>
          <Button icon={<ShieldCheck className="h-4 w-4" />} onClick={onVerify}>
            {l("验证", "Verify")}
          </Button>
        </div>
      </div>
    </Modal>
  );
}
