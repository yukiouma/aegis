import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

import { api } from "../../../shared/api";
import { mockInvoke } from "../../helpers/tauri-mock";

// The invoke payload keys are checked against the Rust command signatures
// by commands::agent::credential::tests::invoke_keys_match_the_documented_shape.
// Tauri v2 resolves each argument by the lower-camel-case of the Rust
// parameter name with no whole-payload fallback, so a flattened `body`
// would only fail at runtime, as "missing required key body".
beforeEach(() => {
  mockInvoke.mockReset();
});

describe("agent credential api wrappers", () => {
  it("listAgentCredentials -> invoke('list_agent_credentials')", async () => {
    mockInvoke.mockResolvedValueOnce([]);
    await api.listAgentCredentials();
    expect(mockInvoke).toHaveBeenCalledWith("list_agent_credentials");
  });

  it("getAgentCredential -> invoke('get_agent_credential', { credentialId })", async () => {
    mockInvoke.mockResolvedValueOnce({});
    await api.getAgentCredential("6f0c1a3e-2f4b-4c8a-9d1e-5a7b3c9d2e11");
    expect(mockInvoke).toHaveBeenCalledWith("get_agent_credential", {
      credentialId: "6f0c1a3e-2f4b-4c8a-9d1e-5a7b3c9d2e11",
    });
  });

  it("createAgentCredential -> invoke('create_agent_credential', { body })", async () => {
    mockInvoke.mockResolvedValueOnce({});
    await api.createAgentCredential({
      name: "local",
      baseUrl: "http://localhost:11434",
      apiKey: "sk-secret",
      modelId: "gpt-oss:20b",
      contextWindow: 4096,
    });
    expect(mockInvoke).toHaveBeenCalledWith("create_agent_credential", {
      body: {
        name: "local",
        baseUrl: "http://localhost:11434",
        apiKey: "sk-secret",
        modelId: "gpt-oss:20b",
        contextWindow: 4096,
      },
    });
  });

  it("updateAgentCredential -> invoke('update_agent_credential', { credentialId, body })", async () => {
    mockInvoke.mockResolvedValueOnce({});
    await api.updateAgentCredential("6f0c1a3e-2f4b-4c8a-9d1e-5a7b3c9d2e11", {
      name: "renamed",
      modelId: "gpt-oss:20b",
      contextWindow: null,
    });
    expect(mockInvoke).toHaveBeenCalledWith("update_agent_credential", {
      credentialId: "6f0c1a3e-2f4b-4c8a-9d1e-5a7b3c9d2e11",
      body: { name: "renamed", modelId: "gpt-oss:20b", contextWindow: null },
    });
  });

  it("deleteAgentCredential -> invoke('delete_agent_credential', { credentialId })", async () => {
    mockInvoke.mockResolvedValueOnce(undefined);
    await api.deleteAgentCredential("6f0c1a3e-2f4b-4c8a-9d1e-5a7b3c9d2e11");
    expect(mockInvoke).toHaveBeenCalledWith("delete_agent_credential", {
      credentialId: "6f0c1a3e-2f4b-4c8a-9d1e-5a7b3c9d2e11",
    });
  });

  it("activateAgentCredential -> invoke('activate_agent_credential', { credentialId })", async () => {
    mockInvoke.mockResolvedValueOnce({});
    await api.activateAgentCredential("6f0c1a3e-2f4b-4c8a-9d1e-5a7b3c9d2e11");
    expect(mockInvoke).toHaveBeenCalledWith("activate_agent_credential", {
      credentialId: "6f0c1a3e-2f4b-4c8a-9d1e-5a7b3c9d2e11",
    });
  });

  it("deactivateAgentCredential -> invoke('deactivate_agent_credential', { credentialId })", async () => {
    mockInvoke.mockResolvedValueOnce({});
    await api.deactivateAgentCredential("6f0c1a3e-2f4b-4c8a-9d1e-5a7b3c9d2e11");
    expect(mockInvoke).toHaveBeenCalledWith("deactivate_agent_credential", {
      credentialId: "6f0c1a3e-2f4b-4c8a-9d1e-5a7b3c9d2e11",
    });
  });
});
