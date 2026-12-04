import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { ReactElement } from "react";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

import {
  useActivateCredential,
  useCreateCredential,
  useDeactivateCredential,
  useDeleteCredential,
  useUpdateCredential,
} from "../../../features/agent";
import type {
  CreateCredentialInput,
  CredentialView,
} from "../../../shared/api";
import { queryKeys } from "../../../shared/query";
import { mockCommands, mockInvoke } from "../../helpers/tauri-mock";
import { renderWithQueryClient } from "../../helpers/render-with-query-client";

const credential: CredentialView = {
  id: "6f0c1a3e-2f4b-4c8a-9d1e-5a7b3c9d2e11",
  name: "local",
  baseUrl: "http://localhost:11434",
  apiKey: "sk-secret",
  modelId: "gpt-oss:20b",
  contextWindow: 4096,
  isActive: true,
  createdAt: "2026-01-01T00:00:00Z",
  updatedAt: "2026-01-02T00:00:00Z",
};

const input: CreateCredentialInput = {
  name: "local",
  baseUrl: "http://localhost:11434",
  apiKey: "sk-secret",
  modelId: "gpt-oss:20b",
  contextWindow: 4096,
};

beforeEach(() => {
  mockInvoke.mockReset();
});
afterEach(() => cleanup());

function CreateHarness() {
  const m = useCreateCredential();
  return <button onClick={() => m.mutate(input)}>run</button>;
}

function UpdateHarness() {
  const m = useUpdateCredential();
  return (
    <button
      onClick={() => m.mutate({ id: credential.id, body: { name: "renamed" } })}
    >
      run
    </button>
  );
}

function DeleteHarness() {
  const m = useDeleteCredential();
  return <button onClick={() => m.mutate(credential.id)}>run</button>;
}

function ActivateHarness() {
  const m = useActivateCredential();
  return <button onClick={() => m.mutate(credential.id)}>run</button>;
}

function DeactivateHarness() {
  const m = useDeactivateCredential();
  return <button onClick={() => m.mutate(credential.id)}>run</button>;
}

async function run(harness: ReactElement) {
  const { client } = renderWithQueryClient(harness);
  const spy = vi.spyOn(client, "invalidateQueries");
  await userEvent.click(screen.getByRole("button", { name: "run" }));
  return { client, spy };
}

describe("credential mutations", () => {
  it("create invalidates the credential list", async () => {
    mockCommands({ create_agent_credential: () => credential });
    const { spy } = await run(<CreateHarness />);
    await waitFor(() => {
      expect(spy).toHaveBeenCalledWith({
        queryKey: queryKeys.agent.credentials(),
      });
    });
  });

  it("update invalidates the list and the credential", async () => {
    mockCommands({ update_agent_credential: () => credential });
    const { spy } = await run(<UpdateHarness />);
    await waitFor(() => {
      expect(spy).toHaveBeenCalledWith({
        queryKey: queryKeys.agent.credentials(),
      });
      expect(spy).toHaveBeenCalledWith({
        queryKey: queryKeys.agent.credential(credential.id),
      });
    });
  });

  it("delete invalidates the list and drops the credential", async () => {
    mockCommands({ delete_agent_credential: () => undefined });
    const { client } = renderWithQueryClient(<DeleteHarness />);
    client.setQueryData(queryKeys.agent.credential(credential.id), credential);
    const spy = vi.spyOn(client, "invalidateQueries");
    await userEvent.click(screen.getByRole("button", { name: "run" }));
    await waitFor(() => {
      expect(spy).toHaveBeenCalledWith({
        queryKey: queryKeys.agent.credentials(),
      });
      expect(
        client.getQueryData(queryKeys.agent.credential(credential.id)),
      ).toBeUndefined();
    });
  });

  it("activate invalidates the credential list", async () => {
    mockCommands({ activate_agent_credential: () => credential });
    const { spy } = await run(<ActivateHarness />);
    await waitFor(() => {
      expect(spy).toHaveBeenCalledWith({
        queryKey: queryKeys.agent.credentials(),
      });
    });
  });

  it("deactivate invalidates the credential list", async () => {
    mockCommands({ deactivate_agent_credential: () => credential });
    const { spy } = await run(<DeactivateHarness />);
    await waitFor(() => {
      expect(spy).toHaveBeenCalledWith({
        queryKey: queryKeys.agent.credentials(),
      });
    });
  });
});
