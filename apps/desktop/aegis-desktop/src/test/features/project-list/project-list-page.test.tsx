import "@testing-library/jest-dom/vitest";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { AegisI18nProvider } from "@aegis/ui/i18n";
import { AegisThemeProvider } from "@aegis/ui/theme";
import { TestQueryProvider } from "../../../test/helpers/test-query-provider";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

import { invoke } from "@tauri-apps/api/core";
import { ProjectListPage } from "../../../features/project-list/pages/ProjectListPage";
import type { ProjectView, UserView } from "../../../shared/api";
import { mockCommands } from "../../../test/helpers/tauri-mock";
import { renderInRouter } from "../../../test/helpers/file-route-utils";

const projectA: ProjectView = {
  id: 1,
  code: "alpha",
  description: "Alpha project",
  members: {
    leaders: [{ code: "alice", name: "Alice" }],
    workers: [{ code: "alice", name: "Alice" }],
  },
  unblindMembers: { leaders: [], workers: [] },
  configurations: { language: null, tags: [{ key: "Product", value: "DEMO-001" }] },
  active: true,
  createdAt: "2026-01-01T00:00:00Z",
  updatedAt: "2026-01-01T00:00:00Z",
};

const projectB: ProjectView = {
  id: 2,
  code: "beta",
  description: "Beta project",
  members: { leaders: [], workers: [] },
  unblindMembers: {
    leaders: [{ code: "alice", name: "Alice" }],
    workers: [],
  },
  configurations: { language: null, tags: [{ key: "Product", value: "OTHER-002" }] },
  active: false,
  createdAt: "2026-01-01T00:00:00Z",
  updatedAt: "2026-01-01T00:00:00Z",
};

const projectC: ProjectView = {
  ...projectA,
  id: 3,
  code: "gamma",
  description: "Gamma project",
  members: { leaders: [{ code: "zoe", name: "Zoe" }], workers: [] },
  unblindMembers: { leaders: [], workers: [] },
  configurations: { language: null, tags: [{ key: "Client", value: "ACME" }] },
};

const adminUser: UserView = {
  id: 1,
  code: "alice",
  name: "Alice",
  role: "admin",
  active: true,
  createdAt: "2026-01-01T00:00:00Z",
  updatedAt: "2026-01-01T00:00:00Z",
};

const generalUser: UserView = {
  ...adminUser,
  id: 2,
  code: "bob",
  name: "Bob",
  role: "general",
};

beforeEach(() => {
  (invoke as unknown as ReturnType<typeof vi.fn>).mockReset();
});
afterEach(() => cleanup());

function renderPage(
  user: UserView,
  projects: ProjectView[],
  extra: Record<string, (args?: Record<string, unknown>) => unknown> = {},
) {
  mockCommands({
    current_user: () => user,
    list_projects: () => projects,
    ...extra,
  });
  return renderInRouter(
    <AegisThemeProvider>
      <TestQueryProvider>
        <AegisI18nProvider>
          <ProjectListPage />
        </AegisI18nProvider>
      </TestQueryProvider>
    </AegisThemeProvider>,
  );
}

/** The one template structure the dialog offers. */
const TEMPLATES = [
  {
    id: 2,
    name: "Minimal",
    rootpath: "/templates/minimal",
    level: "template",
    projectCode: null,
    templateId: null,
  },
];

describe("ProjectListPage — basic rendering", () => {
  it("renders one row per project", async () => {
    await renderPage(adminUser, [projectA, projectB]);
    expect(await screen.findByText("alpha")).toBeInTheDocument();
    expect(await screen.findByText("beta")).toBeInTheDocument();
  });
});

describe("ProjectListPage — search filter", () => {
  it("filters rows by code (case-insensitive)", async () => {
    await renderPage(adminUser, [projectA, projectB, projectC]);
    await screen.findByText("alpha");
    await userEvent.type(screen.getByPlaceholderText(/search/i), "BET");
    await waitFor(() => {
      expect(screen.queryByText("alpha")).not.toBeInTheDocument();
      expect(screen.getByText("beta")).toBeInTheDocument();
    });
  });

  it("filters rows by description", async () => {
    await renderPage(adminUser, [projectA, projectB, projectC]);
    await screen.findByText("alpha");
    await userEvent.type(screen.getByPlaceholderText(/search/i), "gamma project");
    await waitFor(() => {
      expect(screen.queryByText("alpha")).not.toBeInTheDocument();
      expect(screen.getByText("gamma")).toBeInTheDocument();
    });
  });

  it("filters rows by leader code/name", async () => {
    await renderPage(adminUser, [projectA, projectB, projectC]);
    await screen.findByText("alpha");
    await userEvent.type(screen.getByPlaceholderText(/search/i), "zoe");
    await waitFor(() => {
      expect(screen.queryByText("alpha")).not.toBeInTheDocument();
      expect(screen.getByText("gamma")).toBeInTheDocument();
    });
  });
});

describe("ProjectListPage — Involve filter", () => {
  it("shows only projects where the current user is in any members array when Involve is checked", async () => {
    await renderPage(adminUser, [projectA, projectB, projectC]);
    await screen.findByText("alpha");
    await userEvent.click(screen.getByRole("checkbox", { name: /involve/i }));
    await waitFor(() => {
      expect(screen.getByText("alpha")).toBeInTheDocument();
      expect(screen.getByText("beta")).toBeInTheDocument();
      expect(screen.queryByText("gamma")).not.toBeInTheDocument();
    });
  });

  it("search AND Involve combine (commutative order)", async () => {
    await renderPage(adminUser, [projectA, projectB, projectC]);
    await screen.findByText("alpha");
    await userEvent.type(screen.getByPlaceholderText(/search/i), "alpha");
    await userEvent.click(screen.getByRole("checkbox", { name: /involve/i }));
    await waitFor(() => {
      expect(screen.getByText("alpha")).toBeInTheDocument();
      expect(screen.queryByText("beta")).not.toBeInTheDocument();
      expect(screen.queryByText("gamma")).not.toBeInTheDocument();
    });
  });
});

describe("ProjectListPage — role gating", () => {
  it("shows the Add button for admin", async () => {
    await renderPage(adminUser, [projectA]);
    expect(
      await screen.findByRole("button", { name: /add project/i }),
    ).toBeInTheDocument();
  });

  it("hides the Add button for general users", async () => {
    await renderPage(generalUser, [projectA]);
    await screen.findByText("alpha");
    expect(
      screen.queryByRole("button", { name: /add project/i }),
    ).not.toBeInTheDocument();
  });

  it("opens the drawer with mode='create' when Add is clicked", async () => {
    await renderPage(adminUser, [projectA]);
    await userEvent.click(
      await screen.findByRole("button", { name: /add project/i }),
    );
    expect(
      await screen.findByRole("heading", { name: /create project/i }),
    ).toBeInTheDocument();
  });
});

describe("ProjectListPage — search filter spans tags", () => {
  it("filters rows by tag value substring (case-insensitive) through the single search field", async () => {
    await renderPage(adminUser, [projectA, projectB, projectC]);
    await screen.findByText("alpha");
    await userEvent.type(screen.getByPlaceholderText(/search/i), "demo");
    await waitFor(() => {
      expect(screen.getByText("alpha")).toBeInTheDocument();
      expect(screen.queryByText("beta")).not.toBeInTheDocument();
      expect(screen.queryByText("gamma")).not.toBeInTheDocument();
    });
  });

  it("tag match ORs with the existing code / description / leaders match", async () => {
    // projectB has tag value "OTHER-002"; projectC has tag "ACME";
    // projectA has tag "DEMO-001". Typing "002" matches projectB via
    // its tag, even though no code/description/leader contains "002".
    await renderPage(adminUser, [projectA, projectB, projectC]);
    await screen.findByText("alpha");
    await userEvent.type(screen.getByPlaceholderText(/search/i), "002");
    await waitFor(() => {
      expect(screen.queryByText("alpha")).not.toBeInTheDocument();
      expect(screen.getByText("beta")).toBeInTheDocument();
      expect(screen.queryByText("gamma")).not.toBeInTheDocument();
    });
  });

  it("leaves all rows visible when search is empty", async () => {
    await renderPage(adminUser, [projectA, projectB, projectC]);
    await screen.findByText("alpha");
    expect(screen.getByText("beta")).toBeInTheDocument();
    expect(screen.getByText("gamma")).toBeInTheDocument();
  });
});
describe("ProjectListPage — folder initialization failure", () => {
  it("shows a Snackbar when the project folder could not be initialized", async () => {
    await renderPage(adminUser, [], {
      list_users: () => [adminUser],
      list_structures: () => TEMPLATES,
      create_project: () => projectA,
      initialize_project_folder: () => {
        throw { kind: "parse", message: "rootpath is not writable" };
      },
    });

    await userEvent.click(
      await screen.findByRole("button", { name: /add project/i }),
    );
    await userEvent.type(await screen.findByLabelText(/\bcode\b/i), "AK001-001");
    await userEvent.type(
      await screen.findByLabelText(/\bdescription\b/i),
      "New desc",
    );
    await userEvent.click(screen.getByRole("button", { name: /^create$/i }));

    // The page's own search field is also a combobox, so the dialog's
    // select is addressed by its test id.
    const structureSelect = await screen.findByTestId(
      "initialize-folder-structure",
    );
    await userEvent.click(within(structureSelect).getByRole("combobox"));
    await userEvent.click(await screen.findByRole("option", { name: "Minimal" }));
    await userEvent.click(screen.getByRole("button", { name: /confirm/i }));

    expect(
      await screen.findByText(
        /project was created, but its folder could not be initialized/i,
      ),
    ).toBeInTheDocument();
  });
});
