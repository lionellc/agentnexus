import { useMemo } from "react";

import type { AgentConnectionRow } from "../../settings/components/data-settings/types";
import { getAgentPresetById } from "../../settings/components/data-settings/agentPresets";
import { AgentProviderEditorPage } from "./AgentProviderEditorPage";
import { AgentProviderListPage } from "./AgentProviderListPage";
import { ConfigDeliveryModal } from "./ConfigDeliveryModal";
import { useAgentProvidersController } from "../hooks/useAgentProvidersController";

type AgentProvidersModuleProps = {
  l: (zh: string, en: string) => string;
  enabledAgentRows: AgentConnectionRow[];
};

export function AgentProvidersModule({ l, enabledAgentRows }: AgentProvidersModuleProps) {
  const enabledPresets = useMemo(
    () => enabledAgentRows.map((row) => {
      const preset = getAgentPresetById(row.platform);
      return {
        id: row.platform,
        name: row.displayName,
        rootDirSuffix: preset?.rootDirSuffix ?? row.rootDir,
        ruleFile: preset?.ruleFile ?? row.ruleFile,
      };
    }),
    [enabledAgentRows],
  );
  const controller = useAgentProvidersController(enabledPresets);
  const selectedCapability = controller.capabilityByAgent.get(controller.draft.agentPresetId);

  return (
    <section className="flex h-full min-h-0 flex-col overflow-auto bg-slate-50 p-6 dark:bg-slate-950">
      {controller.error ? (
        <div className="mb-4 rounded-md border border-red-200 bg-red-50 px-3 py-2 text-sm text-red-700 dark:border-red-900 dark:bg-red-950/30 dark:text-red-300">
          {controller.error}
        </div>
      ) : null}

      {controller.view === "editor" ? (
        <AgentProviderEditorPage
          l={l}
          presets={controller.presets}
          draft={controller.draft}
          selectedProvider={controller.selectedProvider}
          selectedCapability={selectedCapability}
          capabilityByAgent={controller.capabilityByAgent}
          saving={controller.saving}
          fetchingModels={controller.fetchingModels}
          modelFetchResult={controller.modelFetchResult}
          onBack={controller.backToList}
          onSave={controller.save}
          onChange={controller.updateDraft}
          onFetchModels={controller.fetchModels}
          onPreviewDelivery={controller.previewDelivery}
        />
      ) : (
        <AgentProviderListPage
          l={l}
          presets={controller.presets}
          allPresetCount={controller.allPresetCount}
          providers={controller.providers}
          filteredProviders={controller.filteredProviders}
          selectedAgentId={controller.selectedAgentId}
          selectedProviderId={controller.selectedProviderId}
          query={controller.query}
          loading={controller.loading}
          testingId={controller.testingId}
          onAgentChange={controller.setSelectedAgentId}
          onQueryChange={controller.setQuery}
          onReload={controller.reload}
          onCreate={controller.startCreate}
          onEdit={controller.startEdit}
          onTest={controller.testProvider}
          onDefault={controller.setDefault}
          onDuplicate={controller.duplicate}
          onDelete={controller.remove}
        />
      )}

      <ConfigDeliveryModal
        l={l}
        open={controller.deliveryOpen}
        draft={controller.draft}
        preview={controller.deliveryPreview}
        capability={selectedCapability}
        onClose={() => controller.setDeliveryOpen(false)}
        onManualArtifact={controller.generateManualArtifact}
        onApply={controller.applyDelivery}
        onVerify={controller.verifyDelivery}
      />
    </section>
  );
}
