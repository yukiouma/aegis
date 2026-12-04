import "@testing-library/jest-dom/vitest";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { AegisI18nProvider } from "@aegis/ui/i18n";
import { AegisThemeProvider } from "@aegis/ui/theme";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

import { AgentCredentialListPage } from "../../../features/agent/pages/AgentCredentialListPage";
import { renderInRouter } from "../../helpers/file-route-utils";
import { httpError, mockCommands, mockInvoke } from "../../helpers/tauri-mock";
import { TestQueryProvider } from "../../helpers/test-query-provider";

// These tests drive the drawer the way a user does, which is dozens of
// keystrokes each. Under a loaded full-suite run that outgrows the
// default 5s timeout, so the file gets more room.
vi.setConfig({ testTimeout: 15_000 });

// The list response never carries the API key.
const local = {
  id: "6f0c1a3e-2f4b-4c8a-9d1e-5a7b3c9d2e11",
  name: "local",
  baseUrl: "http://localhost:11434",
  apiKey: null,
  modelId: "gpt-oss:20b",
  contextWindow: 4096,
  isActive: true,
  createdAt: "2026-01-01T00:00:00Z",
  updatedAt: "2026-01-02T00:00:00Z",
};

const cloud = {
  id: "0b7d2c5a-9e41-4f6b-8c2d-1a3e5f7b9d04",
  name: "cloud",
  baseUrl: "https://api.example.com",
  apiKey: null,
  modelId: "claude-sonnet-4",
  contextWindow: null,
  isActive: false,
  createdAt: "2026-02-01T00:00:00Z",
  updatedAt: "2026-02-03T00:00:00Z",
};

beforeEach(() => {
  mockInvoke.mockReset();
  mockCommands({ list_agent_credentials: () => [local, cloud] });
});

afterEach(() => cleanup());

function renderPage() {
  return renderInRouter(
    <AegisThemeProvider>
      <TestQueryProvider>
        <AegisI18nProvider>
          <AgentCredentialListPage />
        </AegisI18nProvider>
      </TestQueryProvider>
    </AegisThemeProvider>,
  );
}

async function openCreateDrawer() {
  await userEvent.click(
    await screen.findByRole("button", { name: /create credential/i }),
  );
}

async function fillCreateForm(values: {
  name: string;
  endpoint: string;
  apiKey: string;
  model: string;
  contextWindow?: string;
}) {
  await userEvent.type(
    screen.getByRole("textbox", { name: /^name$/i }),
    values.name,
  );
  await userEvent.type(
    screen.getByRole("textbox", { name: /^endpoint$/i }),
    values.endpoint,
  );
  await userEvent.type(screen.getByLabelText(/^api key/i), values.apiKey);
  await userEvent.type(
    screen.getByRole("textbox", { name: /^model$/i }),
    values.model,
  );
  if (values.contextWindow !== undefined) {
    await userEvent.type(
      screen.getByRole("textbox", { name: /^context window$/i }),
      values.contextWindow,
    );
  }
}

describe("AgentCredentialListPage", () => {
  it("lists the credentials", async () => {
    await renderPage();

    const localRow = (await screen.findByText("local")).closest("tr")!;
    expect(
      within(localRow).getByText("http://localhost:11434"),
    ).toBeInTheDocument();
    expect(within(localRow).getByText("gpt-oss:20b")).toBeInTheDocument();

    const cloudRow = screen.getByText("cloud").closest("tr")!;
    expect(
      within(cloudRow).getByText("https://api.example.com"),
    ).toBeInTheDocument();
    expect(within(cloudRow).getByText("claude-sonnet-4")).toBeInTheDocument();
  });

  it("shows the context window of each credential", async () => {
    await renderPage();

    const localRow = (await screen.findByText("local")).closest("tr")!;
    expect(within(localRow).getByText("4096")).toBeInTheDocument();

    // A credential without one has not had it measured.
    const cloudRow = screen.getByText("cloud").closest("tr")!;
    expect(within(cloudRow).getByText("—")).toBeInTheDocument();

    expect(
      screen.queryByRole("columnheader", { name: /updated at/i }),
    ).not.toBeInTheDocument();
  });

  it("shows which credential is in use with a switch", async () => {
    await renderPage();

    const localRow = (await screen.findByText("local")).closest("tr")!;
    expect(
      within(localRow).getByRole("switch", { name: /active/i }),
    ).toBeChecked();

    const cloudRow = screen.getByText("cloud").closest("tr")!;
    expect(
      within(cloudRow).getByRole("switch", { name: /active/i }),
    ).not.toBeChecked();
  });

  it("does not show the API key in the list", async () => {
    await renderPage();

    await screen.findByText("local");
    expect(
      screen.queryByRole("columnheader", { name: /api key/i }),
    ).not.toBeInTheDocument();
    expect(screen.queryByText("••••••••")).not.toBeInTheDocument();
  });

  it("has no header over the row actions", async () => {
    await renderPage();

    await screen.findByText("local");
    expect(
      screen.queryByRole("columnheader", { name: /actions/i }),
    ).not.toBeInTheDocument();
  });

  it("puts the create action in the table header", async () => {
    await renderPage();

    const header = (await screen.findByText("local"))
      .closest("table")!
      .querySelector("thead")!;
    expect(
      within(header).getByRole("button", { name: /create credential/i }),
    ).toBeInTheDocument();
    // The page header no longer carries one.
    expect(
      screen.getAllByRole("button", { name: /create credential/i }),
    ).toHaveLength(1);
  });

  it("creates a credential with the fields trimmed", async () => {
    mockCommands({
      list_agent_credentials: () => [local],
      create_agent_credential: () => ({ ...cloud, name: "prod", apiKey: "sk-secret" }),
    });
    await renderPage();

    await openCreateDrawer();
    await fillCreateForm({
      name: "  prod  ",
      endpoint: " https://api.example.com ",
      apiKey: " sk-secret ",
      model: " claude-sonnet-4 ",
      contextWindow: "200000",
    });
    await userEvent.click(screen.getByRole("button", { name: /^create$/i }));

    await waitFor(() => {
      expect(mockInvoke).toHaveBeenCalledWith("create_agent_credential", {
        body: {
          name: "prod",
          baseUrl: "https://api.example.com",
          apiKey: "sk-secret",
          modelId: "claude-sonnet-4",
          contextWindow: 200000,
        },
      });
    });
    // An active credential already exists, so the new one is not made
    // active without being asked.
    expect(mockInvoke).not.toHaveBeenCalledWith(
      "activate_agent_credential",
      expect.anything(),
    );
  });

  it("shows the API key in plain text while creating", async () => {
    await renderPage();

    await openCreateDrawer();
    const key = screen.getByLabelText(/^api key/i);
    await userEvent.type(key, "sk-secret");

    expect(key).toHaveAttribute("type", "text");
    expect(key).toHaveValue("sk-secret");
  });

  it("activates a new credential when 'Use this credential now' is ticked", async () => {
    mockCommands({
      list_agent_credentials: () => [cloud],
      create_agent_credential: () => ({ ...local, apiKey: "sk-secret" }),
      activate_agent_credential: () => ({ ...local, isActive: true }),
    });
    await renderPage();

    await openCreateDrawer();
    // No credential is active, so the box starts ticked.
    expect(
      screen.getByRole("checkbox", { name: /use this credential now/i }),
    ).toBeChecked();
    await fillCreateForm({
      name: "local",
      endpoint: "http://localhost:11434",
      apiKey: "sk-secret",
      model: "gpt-oss:20b",
    });
    await userEvent.click(screen.getByRole("button", { name: /^create$/i }));

    await waitFor(() => {
      expect(mockInvoke).toHaveBeenCalledWith("activate_agent_credential", {
        credentialId: local.id,
      });
    });
  });

  it("keeps a created credential and reports the error when its activation fails", async () => {
    mockCommands({
      list_agent_credentials: () => [cloud],
      create_agent_credential: () => ({ ...local, apiKey: "sk-secret" }),
      activate_agent_credential: () => {
        throw httpError(500, "repository_error", "boom");
      },
    });
    await renderPage();

    await openCreateDrawer();
    await fillCreateForm({
      name: "local",
      endpoint: "http://localhost:11434",
      apiKey: "sk-secret",
      model: "gpt-oss:20b",
    });
    await userEvent.click(screen.getByRole("button", { name: /^create$/i }));

    // The credential was created, so the drawer closes even though the
    // activation failed.
    await waitFor(() => {
      expect(
        screen.queryByRole("textbox", { name: /^name$/i }),
      ).not.toBeInTheDocument();
    });
    expect(await screen.findByRole("alert")).toHaveTextContent(
      /repository_error: boom/,
    );
  });

  it("refuses a context window that is not a positive whole number", async () => {
    mockCommands({
      list_agent_credentials: () => [local],
      create_agent_credential: () => ({ ...cloud, apiKey: "sk-secret" }),
    });
    await renderPage();

    await openCreateDrawer();
    await fillCreateForm({
      name: "prod",
      endpoint: "https://api.example.com",
      apiKey: "sk-secret",
      model: "claude-sonnet-4",
      contextWindow: "0",
    });

    expect(screen.getByRole("button", { name: /^create$/i })).toBeDisabled();
    expect(
      screen.getByText(/must be a positive whole number/i),
    ).toBeInTheDocument();
  });

  it("leaves the endpoint and API key read-only when editing", async () => {
    mockCommands({
      list_agent_credentials: () => [local],
      get_agent_credential: () => ({ ...local, apiKey: "sk-secret-1234" }),
    });
    await renderPage();

    const row = (await screen.findByText("local")).closest("tr")!;
    await userEvent.click(within(row).getByRole("button", { name: /edit/i }));

    const endpoint = await screen.findByRole("textbox", {
      name: /^endpoint$/i,
    });
    expect(endpoint).toBeDisabled();
    expect(endpoint).toHaveValue("http://localhost:11434");

    // The key comes from the single-credential read; until it arrives the
    // field shows the fixed mask, and never the plaintext.
    const key = await screen.findByLabelText(/^api key/i);
    expect(key).toBeDisabled();
    await waitFor(() => expect(key).toHaveValue("••••••••1234"));
    expect(screen.queryByDisplayValue("sk-secret-1234")).not.toBeInTheDocument();

    await userEvent.click(screen.getByRole("button", { name: /show api key/i }));
    expect(key).toHaveValue("sk-secret-1234");
    await userEvent.click(screen.getByRole("button", { name: /hide api key/i }));
    expect(key).toHaveValue("••••••••1234");
  });

  it("saves an edit with only the name, model and context window", async () => {
    mockCommands({
      list_agent_credentials: () => [local],
      get_agent_credential: () => ({ ...local, apiKey: "sk-secret-1234" }),
      update_agent_credential: () => ({ ...local, name: "renamed" }),
    });
    await renderPage();

    const row = (await screen.findByText("local")).closest("tr")!;
    await userEvent.click(within(row).getByRole("button", { name: /edit/i }));

    const name = await screen.findByRole("textbox", { name: /^name$/i });
    await userEvent.clear(name);
    await userEvent.type(name, "renamed");
    await userEvent.click(screen.getByRole("button", { name: /^save$/i }));

    await waitFor(() => {
      expect(mockInvoke).toHaveBeenCalledWith("update_agent_credential", {
        credentialId: local.id,
        body: { name: "renamed", modelId: "gpt-oss:20b", contextWindow: 4096 },
      });
    });
  });

  it("clears the context window when its field is emptied", async () => {
    mockCommands({
      list_agent_credentials: () => [local],
      get_agent_credential: () => ({ ...local, apiKey: "sk-secret-1234" }),
      update_agent_credential: () => ({ ...local, contextWindow: null }),
    });
    await renderPage();

    const row = (await screen.findByText("local")).closest("tr")!;
    await userEvent.click(within(row).getByRole("button", { name: /edit/i }));

    const contextWindow = await screen.findByRole("textbox", {
      name: /^context window$/i,
    });
    expect(contextWindow).toHaveValue("4096");
    await userEvent.clear(contextWindow);
    await userEvent.click(screen.getByRole("button", { name: /^save$/i }));

    await waitFor(() => {
      expect(mockInvoke).toHaveBeenCalledWith("update_agent_credential", {
        credentialId: local.id,
        body: { name: "local", modelId: "gpt-oss:20b", contextWindow: null },
      });
    });
  });

  it("offers delete in the row and not in the drawer", async () => {
    mockCommands({
      list_agent_credentials: () => [local, cloud],
      get_agent_credential: () => ({ ...local, apiKey: "sk-secret-1234" }),
    });
    await renderPage();

    const row = (await screen.findByText("local")).closest("tr")!;
    expect(
      within(row).getByRole("button", { name: /^delete$/i }),
    ).toBeInTheDocument();

    // With the drawer open the table is behind its backdrop, so any
    // delete action still reachable belongs to the drawer.
    await userEvent.click(within(row).getByRole("button", { name: /edit/i }));
    expect(
      screen.queryByRole("button", { name: /^delete$/i }),
    ).not.toBeInTheDocument();
  });

  it("deletes the credential once the confirmation is accepted", async () => {
    mockCommands({
      list_agent_credentials: () => [cloud],
      delete_agent_credential: () => undefined,
    });
    await renderPage();

    const row = (await screen.findByText("cloud")).closest("tr")!;
    await userEvent.click(
      within(row).getByRole("button", { name: /^delete$/i }),
    );

    // The confirmation names the credential, and nothing is deleted yet.
    const dialog = await screen.findByRole("dialog", {
      name: /delete credential/i,
    });
    expect(dialog).toHaveTextContent("cloud");
    expect(mockInvoke).not.toHaveBeenCalledWith(
      "delete_agent_credential",
      expect.anything(),
    );

    await userEvent.click(
      within(dialog).getByRole("button", { name: /^confirm$/i }),
    );

    await waitFor(() => {
      expect(mockInvoke).toHaveBeenCalledWith("delete_agent_credential", {
        credentialId: cloud.id,
      });
    });
  });

  it("warns in the delete confirmation when the credential is active", async () => {
    mockCommands({ list_agent_credentials: () => [local] });
    await renderPage();

    const row = (await screen.findByText("local")).closest("tr")!;
    await userEvent.click(
      within(row).getByRole("button", { name: /^delete$/i }),
    );

    const dialog = await screen.findByRole("dialog", {
      name: /delete credential/i,
    });
    expect(dialog).toHaveTextContent(
      /no credential until one is activated/i,
    );
  });

  it("activates a credential from its row", async () => {
    mockCommands({
      list_agent_credentials: () => [local, cloud],
      activate_agent_credential: () => ({ ...cloud, isActive: true }),
    });
    await renderPage();

    const row = (await screen.findByText("cloud")).closest("tr")!;
    await userEvent.click(within(row).getByRole("switch"));

    await waitFor(() => {
      expect(mockInvoke).toHaveBeenCalledWith("activate_agent_credential", {
        credentialId: cloud.id,
      });
    });
  });

  it("deactivates the active credential from its row", async () => {
    mockCommands({
      list_agent_credentials: () => [local, cloud],
      deactivate_agent_credential: () => ({ ...local, isActive: false }),
    });
    await renderPage();

    const row = (await screen.findByText("local")).closest("tr")!;
    await userEvent.click(within(row).getByRole("switch"));

    await waitFor(() => {
      expect(mockInvoke).toHaveBeenCalledWith("deactivate_agent_credential", {
        credentialId: local.id,
      });
    });
  });

  it("shows the error in the drawer when a create fails", async () => {
    mockCommands({
      list_agent_credentials: () => [local],
      create_agent_credential: () => {
        throw httpError(
          409,
          "duplicate_name",
          "credential name already exists",
        );
      },
    });
    await renderPage();

    await openCreateDrawer();
    await fillCreateForm({
      name: "local",
      endpoint: "http://localhost:11434",
      apiKey: "sk-secret",
      model: "gpt-oss:20b",
    });
    await userEvent.click(screen.getByRole("button", { name: /^create$/i }));

    expect(await screen.findByRole("alert")).toHaveTextContent(/duplicate_name/);
    // The drawer stays open, with the fields, so they can be corrected.
    expect(screen.getByRole("textbox", { name: /^name$/i })).toHaveValue(
      "local",
    );
  });

  it("shows the error above the table when a row action fails", async () => {
    mockCommands({
      list_agent_credentials: () => [local, cloud],
      deactivate_agent_credential: () => {
        throw httpError(500, "repository_error", "boom");
      },
    });
    await renderPage();

    const row = (await screen.findByText("local")).closest("tr")!;
    await userEvent.click(within(row).getByRole("switch"));

    expect(await screen.findByRole("alert")).toHaveTextContent(
      /repository_error: boom/,
    );
  });

  it("shows an empty state with a create action when there are no credentials", async () => {
    mockCommands({ list_agent_credentials: () => [] });
    await renderPage();

    expect(await screen.findByText(/no credentials yet/i)).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: /create credential/i }),
    ).toBeInTheDocument();
  });
});
