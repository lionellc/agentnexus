import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const { agentProviderApi } = vi.hoisted(() => ({
  agentProviderApi: {
    capabilityMatrix: vi.fn(),
    list: vi.fn(),
    get: vi.fn(),
    upsert: vi.fn(),
    delete: vi.fn(),
    duplicate: vi.fn(),
    setDefault: vi.fn(),
    test: vi.fn(),
    fetchModels: vi.fn(),
    deliveryPreview: vi.fn(),
    deliveryApply: vi.fn(),
    deliveryGenerateManualArtifact: vi.fn(),
    deliveryVerify: vi.fn(),
  },
}));

vi.mock("../../../shared/services/api", () => ({
  agentProviderApi,
}));

import { AgentProvidersModule } from "./AgentProvidersModule";

const l = (zh: string) => zh;

const enabledAgentRows = [
  {
    platform: "codex",
    displayName: "Codex",
    rootDir: "/Users/liuc/.codex",
    ruleFile: "AGENTS.md",
    rootDirSource: "default",
    ruleFileSource: "default",
    detectionStatus: "detected",
    detectedAt: null,
    skillSearchDirs: [],
    enabled: true,
  },
];

const matrix = [
  "codex",
  "claude",
  "gemini",
  "copilot",
  "cursor",
  "windsurf",
  "kiro",
  "trae",
  "opencode",
  "roo",
  "amp",
  "openclaw",
  "qoder",
  "codebuddy",
].map((agentPresetId) => ({
  agentPresetId,
  homeSuffix: `.${agentPresetId}`,
  ruleFile: "AGENTS.md",
  providerManagement: true,
  testProtocol: agentPresetId === "claude" ? "anthropic" : agentPresetId === "codex" ? "openai" : "unsupported",
  modelFetch: agentPresetId === "codex" ? "supported" : "unsupported",
  deliveryLevel: "auto_write_supported",
  verificationLevel: "readback_required",
  unsupportedReason: null,
}));

const savedProvider = {
  id: "provider-1",
  agentPresetId: "codex",
  name: "OpenAI",
  websiteUrl: "",
  notes: "",
  protocol: "openai",
  baseUrl: "https://api.example.com",
  isFullUrl: false,
  model: "gpt-5.5",
  secretHint: "••••cret",
  hasSecret: true,
  sortOrder: 0,
  isDefault: false,
  isSystem: false,
  lastTestStatus: "idle",
  configDeliveryStatus: "not_configured",
  createdAt: "2026-05-04T00:00:00Z",
  updatedAt: "2026-05-04T00:00:00Z",
};

describe("AgentProvidersModule", () => {
  let container: HTMLDivElement;
  let root: Root;

  beforeEach(() => {
    agentProviderApi.capabilityMatrix.mockResolvedValue(matrix);
    agentProviderApi.list.mockResolvedValue([]);
    agentProviderApi.get.mockResolvedValue(savedProvider);
    container = document.createElement("div");
    document.body.appendChild(container);
    root = createRoot(container);
  });

  afterEach(() => {
    vi.clearAllMocks();
    act(() => {
      root.unmount();
    });
    container.remove();
  });

  it("只展示设置中已启用的 Agent 入口和空态", async () => {
    await act(async () => {
      root.render(<AgentProvidersModule l={l} enabledAgentRows={enabledAgentRows} />);
    });

    expect(document.body.textContent).toContain("Agent 代理与供应商");
    expect(document.body.textContent).toContain("仅展示设置中已启用的 1 个 Agent");
    expect(document.body.textContent).toContain("Codex");
    expect(document.body.textContent).not.toContain("CodeBuddy");
    expect(document.body.textContent).toContain("还没有供应商");
    expect(agentProviderApi.capabilityMatrix).toHaveBeenCalled();
    expect(agentProviderApi.list).toHaveBeenCalledWith({});
  });

  it("保存 provider 时不自动填入明文密钥以外的隐藏值", async () => {
    agentProviderApi.upsert.mockResolvedValue(savedProvider);

    await act(async () => {
      root.render(<AgentProvidersModule l={l} enabledAgentRows={enabledAgentRows} />);
    });

    const createButton = Array.from(document.body.querySelectorAll("button")).find((button) => button.textContent?.includes("新增供应商"));
    await act(async () => {
      createButton?.dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });

    expect(document.body.textContent).toContain("auth/config JSON 预览");
    const saveButton = Array.from(document.body.querySelectorAll("button")).find((button) => button.textContent?.includes("保存"));
    await act(async () => {
      saveButton?.dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });

    expect(agentProviderApi.upsert).toHaveBeenCalled();
    expect(agentProviderApi.upsert.mock.calls[0][0]).toMatchObject({ agentPresetId: "codex" });
  });

  it("编辑 provider 时完整密钥默认按密码隐藏，点眼睛后可见", async () => {
    agentProviderApi.list.mockResolvedValue([savedProvider]);
    agentProviderApi.get.mockResolvedValue({ ...savedProvider, apiKey: "sk-full-secret" });

    await act(async () => {
      root.render(<AgentProvidersModule l={l} enabledAgentRows={enabledAgentRows} />);
    });

    const providerButton = Array.from(document.body.querySelectorAll("button")).find((button) => button.textContent?.includes("OpenAI"));
    await act(async () => {
      providerButton?.dispatchEvent(new MouseEvent("click", { bubbles: true }));
      await Promise.resolve();
    });

    const apiKeyInput = document.body.querySelector('input[name="agent-provider-api-key-provider-1"]') as HTMLInputElement;
    expect(apiKeyInput.value).toBe("sk-full-secret");
    expect(apiKeyInput.type).toBe("password");
    expect(apiKeyInput.placeholder).toBe("••••cret");
    expect(agentProviderApi.get).toHaveBeenCalledWith("provider-1");

    const eyeButton = document.body.querySelector('[aria-label="Show password"]');
    expect(eyeButton).not.toBeNull();
    await act(async () => {
      eyeButton?.dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(apiKeyInput.type).toBe("text");
  });
});
