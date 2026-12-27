import "@testing-library/jest-dom/vitest";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { AegisI18nProvider } from "@aegis/ui/i18n";
import { AegisThemeProvider } from "@aegis/ui/theme";
import { TestQueryProvider } from "../../helpers/test-query-provider";
import { renderWithFullRouter } from "../../helpers/file-route-utils";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

import { httpError, mockCommands, mockInvoke } from "../../helpers/tauri-mock";

const USER = {
  id: 1,
  code: "u",
  name: "U",
  role: "admin",
  active: true,
  createdAt: "2026-01-01T00:00:00Z",
  updatedAt: "2026-01-01T00:00:00Z",
};

const PROJECT = {
  id: 1,
  code: "P1",
  description: "",
  members: { leaders: [] as { code: string; name: string }[], workers: [] },
  unblindMembers: {
    leaders: [] as { code: string; name: string }[],
    workers: [],
  },
  tags: [],
  active: true,
  createdAt: "2026-01-01T00:00:00Z",
  updatedAt: "2026-01-01T00:00:00Z",
};

/** The same project, with the signed-in user among its leaders. */
const LEADER_PROJECT = {
  ...PROJECT,
  members: { leaders: [{ code: "u", name: "U" }], workers: [] },
  unblindMembers: { leaders: [{ code: "u", name: "U" }], workers: [] },
};

const VERSIONS = [
  {
    id: 1,
    projectCode: "P1",
    name: "v1",
    active: false,
    createdAt: "2026-01-01T00:00:00Z",
    updatedAt: "2026-01-01T00:00:00Z",
  },
  {
    id: 2,
    projectCode: "P1",
    name: "v2",
    active: true,
    createdAt: "2026-01-01T00:00:00Z",
    updatedAt: "2026-01-01T00:00:00Z",
  },
];

async function renderPage(
  opts: {
    leader?: boolean;
    versions?: typeof VERSIONS;
    listFails?: boolean;
    pendingVersions?: Promise<void>;
    updateFails?: boolean;
    activateFails?: boolean;
    deleteFails?: boolean;
    initialEntries?: string[];
  } = {},
) {
  // The versions the mock holds, so a rename is visible when the list
  // is read again.
  let versions = [...(opts.versions ?? VERSIONS)];
  mockCommands({
    is_logged_in: () => true,
    current_user: () => USER,
    get_project_by_code: () =>
      opts.leader ? LEADER_PROJECT : PROJECT,
    list_crf_versions: async () => {
      if (opts.pendingVersions) await opts.pendingVersions;
      if (opts.listFails) throw httpError(500, "boom", "cannot read");
      return { versions };
    },
    set_crf_version_active: (args) => {
      if (opts.activateFails) {
        throw httpError(409, "cannot_activate", "cannot activate");
      }
      const id = Number(args?.id);
      const body = args?.body as { active: boolean };
      versions = versions.map((v) => ({
        ...v,
        active: v.id === id ? body.active : false,
      }));
      return versions.find((v) => v.id === id);
    },
    delete_crf_version: (args) => {
      if (opts.deleteFails) {
        throw httpError(409, "cannot_delete", "cannot delete");
      }
      const id = Number(args?.id);
      versions = versions.filter((v) => v.id !== id);
      return undefined;
    },
    update_crf_version: (args) => {
      if (opts.updateFails) {
        throw httpError(409, "duplicate_crf_version", "cannot rename");
      }
      const id = Number(args?.id);
      const body = args?.body as { name: string };
      versions = versions.map((v) =>
        v.id === id ? { ...v, name: body.name } : v,
      );
      return versions.find((v) => v.id === id);
    },
  });
  const { router } = await renderWithFullRouter({
    initialEntries: opts.initialEntries ?? [
      "/project/P1/crf/versions",
    ],
    wrapper: ({ children }) => (
      <AegisThemeProvider>
        <TestQueryProvider>
          <AegisI18nProvider>{children}</AegisI18nProvider>
        </TestQueryProvider>
      </AegisThemeProvider>
    ),
  });
  return { router };
}

/** The table row that carries the given version's name. */
function rowFor(name: string): HTMLElement {
  const cell = screen.getByText(name);
  const row = cell.closest("tr");
  if (!row) throw new Error(`no row for ${name}`);
  return row;
}

beforeEach(() => {
  mockInvoke.mockReset();
});
afterEach(() => {
  cleanup();
  mockInvoke.mockReset();
});

describe("CrfVersionManagementPage — the versions it lists", () => {
  it("lists every CRF version the project has, by name", async () => {
    await renderPage();
    await waitFor(() => expect(screen.getByText("v1")).toBeInTheDocument());
    expect(screen.getByText("v2")).toBeInTheDocument();
  });

  it("marks the version in force with a success-coloured icon, and the others apart from it", async () => {
    await renderPage();
    await waitFor(() => expect(screen.getByText("v1")).toBeInTheDocument());

    expect(within(rowFor("v2")).getByLabelText("Active")).toHaveClass(
      "MuiSvgIcon-colorSuccess",
    );
    expect(within(rowFor("v1")).getByLabelText("Not active")).toBeInTheDocument();
  });

  it("says so when the project has no CRF version at all", async () => {
    await renderPage({ versions: [] });
    await waitFor(() =>
      expect(screen.getByText(/no crf version/i)).toBeInTheDocument(),
    );
  });

  it("shows the loading state while the versions are being read", async () => {
    let release: () => void = () => {};
    const pending = new Promise<void>((resolve) => {
      release = resolve;
    });
    await renderPage({ pendingVersions: pending });
    expect(screen.getByRole("progressbar")).toBeInTheDocument();
    release();
    await waitFor(() => expect(screen.getByText("v1")).toBeInTheDocument());
  });

  it("shows the failure when the versions cannot be read", async () => {
    await renderPage({ listFails: true });
    await waitFor(() => expect(screen.getByRole("alert")).toBeInTheDocument());
    expect(screen.getByRole("alert")).toHaveTextContent("boom");
  });
});

describe("CrfVersionManagementPage — the operations column", () => {
  it("is absent for a user who is not a project leader", async () => {
    await renderPage({ leader: false });
    await waitFor(() => expect(screen.getByText("v1")).toBeInTheDocument());
    expect(
      screen.queryByTestId("crf-version-table-actions-header"),
    ).not.toBeInTheDocument();
    expect(
      screen.queryByRole("button", { name: /create version/i }),
    ).not.toBeInTheDocument();
  });

  it("is there for a project leader, with the create button in its header", async () => {
    await renderPage({ leader: true });
    await waitFor(() => expect(screen.getByText("v1")).toBeInTheDocument());
    expect(screen.getByTestId("crf-version-table-actions-header")).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: /create version/i }),
    ).toBeInTheDocument();
  });

  it("opens the create-version page from the create button", async () => {
    const { router } = await renderPage({ leader: true });
    await waitFor(() => expect(screen.getByText("v1")).toBeInTheDocument());
    await userEvent.click(
      screen.getByRole("button", { name: /create version/i }),
    );
    await waitFor(() =>
      expect(router.state.location.pathname).toBe(
        "/project/P1/crf/versions/new",
      ),
    );
  });
});

describe("CrfVersionManagementPage — the back button", () => {
  it("goes to the project's CRF form list", async () => {
    const { router } = await renderPage({
      initialEntries: ["/project/P1/crf/versions"],
    });
    await waitFor(() => expect(screen.getByText("v1")).toBeInTheDocument());
    await userEvent.click(screen.getByRole("button", { name: "Back" }));
    await waitFor(() =>
      expect(router.state.location.pathname).toBe("/project/P1/crf"),
    );
  });

  it("goes to the CRF form list even when the history holds somewhere else", async () => {
    // The history holds the dashboard, not the CRF form list. The back
    // button does not follow it there.
    const { router } = await renderPage({
      initialEntries: ["/project/P1/dashboard", "/project/P1/crf/versions"],
    });
    await waitFor(() => expect(screen.getByText("v1")).toBeInTheDocument());
    await userEvent.click(screen.getByRole("button", { name: "Back" }));
    await waitFor(() =>
      expect(router.state.location.pathname).toBe("/project/P1/crf"),
    );
  });
});

describe("CrfVersionManagementPage — renaming a version", () => {
  it("opens the drawer with the version's own name", async () => {
    await renderPage({ leader: true });
    await waitFor(() => expect(screen.getByText("v1")).toBeInTheDocument());
    await userEvent.click(
      within(rowFor("v1")).getByRole("button", { name: /edit version/i }),
    );
    await waitFor(() =>
      expect(screen.getByLabelText(/version name/i)).toHaveValue("v1"),
    );
  });

  it("renames the version and shows the new name in the table", async () => {
    await renderPage({ leader: true });
    await waitFor(() => expect(screen.getByText("v1")).toBeInTheDocument());
    await userEvent.click(
      within(rowFor("v1")).getByRole("button", { name: /edit version/i }),
    );
    const field = await screen.findByLabelText(/version name/i);
    await userEvent.clear(field);
    await userEvent.type(field, "v1 renamed");
    await userEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() =>
      expect(mockInvoke).toHaveBeenCalledWith("update_crf_version", {
        id: 1,
        body: { name: "v1 renamed" },
      }),
    );
    await waitFor(() =>
      expect(screen.getByText("v1 renamed")).toBeInTheDocument(),
    );
  });

  it("sends no write when the name was not changed", async () => {
    await renderPage({ leader: true });
    await waitFor(() => expect(screen.getByText("v1")).toBeInTheDocument());
    await userEvent.click(
      within(rowFor("v1")).getByRole("button", { name: /edit version/i }),
    );
    await screen.findByLabelText(/version name/i);
    // The save button is disabled while the name is the version's own,
    // so there is no write to make.
    expect(screen.getByRole("button", { name: "Save" })).toBeDisabled();
    expect(mockInvoke).not.toHaveBeenCalledWith(
      "update_crf_version",
      expect.anything(),
    );
  });

  it("shows the failure in the drawer and keeps the drawer open", async () => {
    await renderPage({ leader: true, updateFails: true });
    await waitFor(() => expect(screen.getByText("v1")).toBeInTheDocument());
    await userEvent.click(
      within(rowFor("v1")).getByRole("button", { name: /edit version/i }),
    );
    const field = await screen.findByLabelText(/version name/i);
    await userEvent.clear(field);
    await userEvent.type(field, "v1 renamed");
    await userEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() =>
      expect(screen.getByRole("alert")).toHaveTextContent(
        /duplicate_crf_version/,
      ),
    );
    expect(screen.getByLabelText(/version name/i)).toBeInTheDocument();
  });

  it("offers no edit button to a user who is not a project leader", async () => {
    await renderPage({ leader: false });
    await waitFor(() => expect(screen.getByText("v1")).toBeInTheDocument());
    expect(
      screen.queryByRole("button", { name: /edit version/i }),
    ).not.toBeInTheDocument();
  });
});

describe("CrfVersionManagementPage — setting a version active", () => {
  it("carries the version's active state in the drawer", async () => {
    await renderPage({ leader: true });
    await waitFor(() => expect(screen.getByText("v1")).toBeInTheDocument());
    await userEvent.click(
      within(rowFor("v2")).getByRole("button", { name: /edit version/i }),
    );
    const toggle = await screen.findByRole("switch", {
      name: /set to active version/i,
    });
    expect(toggle).toBeChecked();
  });

  it("makes the version the one in force and moves the marker", async () => {
    await renderPage({ leader: true });
    await waitFor(() => expect(screen.getByText("v1")).toBeInTheDocument());
    await userEvent.click(
      within(rowFor("v1")).getByRole("button", { name: /edit version/i }),
    );
    const toggle = await screen.findByRole("switch", {
      name: /set to active version/i,
    });
    expect(toggle).not.toBeChecked();
    await userEvent.click(toggle);
    await userEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() =>
      expect(mockInvoke).toHaveBeenCalledWith("set_crf_version_active", {
        id: 1,
        body: { active: true },
      }),
    );
    // The marker moves to the version that is now in force, and away
    // from the one that was.
    await waitFor(() =>
      expect(within(rowFor("v1")).getByLabelText("Active")).toBeInTheDocument(),
    );
    expect(within(rowFor("v2")).getByLabelText("Not active")).toBeInTheDocument();
  });

  it("carries the flag through the set-active route, not the rename", async () => {
    await renderPage({ leader: true });
    await waitFor(() => expect(screen.getByText("v1")).toBeInTheDocument());
    await userEvent.click(
      within(rowFor("v1")).getByRole("button", { name: /edit version/i }),
    );
    const toggle = await screen.findByRole("switch", {
      name: /set to active version/i,
    });
    await userEvent.click(toggle);
    await userEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() =>
      expect(mockInvoke).toHaveBeenCalledWith("set_crf_version_active", {
        id: 1,
        body: { active: true },
      }),
    );
    expect(mockInvoke).not.toHaveBeenCalledWith(
      "update_crf_version",
      expect.anything(),
    );
  });

  it("sends no write when the switch was not moved", async () => {
    await renderPage({ leader: true });
    await waitFor(() => expect(screen.getByText("v1")).toBeInTheDocument());
    await userEvent.click(
      within(rowFor("v1")).getByRole("button", { name: /edit version/i }),
    );
    await screen.findByRole("switch", { name: /set to active version/i });
    expect(screen.getByRole("button", { name: "Save" })).toBeDisabled();
    expect(mockInvoke).not.toHaveBeenCalledWith(
      "set_crf_version_active",
      expect.anything(),
    );
  });

  it("shows the failure in the drawer and keeps the drawer open", async () => {
    await renderPage({ leader: true, activateFails: true });
    await waitFor(() => expect(screen.getByText("v1")).toBeInTheDocument());
    await userEvent.click(
      within(rowFor("v1")).getByRole("button", { name: /edit version/i }),
    );
    const toggle = await screen.findByRole("switch", {
      name: /set to active version/i,
    });
    await userEvent.click(toggle);
    await userEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() =>
      expect(screen.getByRole("alert")).toHaveTextContent(/cannot_activate/),
    );
    expect(
      screen.getByRole("switch", { name: /set to active version/i }),
    ).toBeInTheDocument();
  });
});

describe("CrfVersionManagementPage — deleting a version", () => {
  it("names the version and says its forms go with it", async () => {
    await renderPage({ leader: true });
    await waitFor(() => expect(screen.getByText("v1")).toBeInTheDocument());
    await userEvent.click(
      within(rowFor("v1")).getByRole("button", { name: /delete version/i }),
    );
    const dialog = await screen.findByRole("dialog");
    expect(dialog).toHaveTextContent("v1");
    expect(dialog).toHaveTextContent(/forms and their annotations are deleted/i);
  });

  it("warns that the project is left with no active version when the version is the one in force", async () => {
    await renderPage({ leader: true });
    await waitFor(() => expect(screen.getByText("v2")).toBeInTheDocument());
    await userEvent.click(
      within(rowFor("v2")).getByRole("button", { name: /delete version/i }),
    );
    const dialog = await screen.findByRole("dialog");
    expect(dialog).toHaveTextContent(/no active crf version/i);
  });

  it("says no such thing about a version that is not the one in force", async () => {
    await renderPage({ leader: true });
    await waitFor(() => expect(screen.getByText("v1")).toBeInTheDocument());
    await userEvent.click(
      within(rowFor("v1")).getByRole("button", { name: /delete version/i }),
    );
    const dialog = await screen.findByRole("dialog");
    expect(dialog).not.toHaveTextContent(/leaves the project with no active/i);
  });

  it("removes the version and drops the row", async () => {
    await renderPage({ leader: true });
    await waitFor(() => expect(screen.getByText("v1")).toBeInTheDocument());
    await userEvent.click(
      within(rowFor("v1")).getByRole("button", { name: /delete version/i }),
    );
    await userEvent.click(
      within(await screen.findByRole("dialog")).getByRole("button", {
        name: "Delete",
      }),
    );
    await waitFor(() =>
      expect(mockInvoke).toHaveBeenCalledWith("delete_crf_version", { id: 1 }),
    );
    await waitFor(() => expect(screen.queryByText("v1")).not.toBeInTheDocument());
  });

  it("leaves the version alone when the confirmation is cancelled", async () => {
    await renderPage({ leader: true });
    await waitFor(() => expect(screen.getByText("v1")).toBeInTheDocument());
    await userEvent.click(
      within(rowFor("v1")).getByRole("button", { name: /delete version/i }),
    );
    await userEvent.click(
      within(await screen.findByRole("dialog")).getByRole("button", {
        name: "Cancel",
      }),
    );
    expect(mockInvoke).not.toHaveBeenCalledWith(
      "delete_crf_version",
      expect.anything(),
    );
    expect(screen.getByText("v1")).toBeInTheDocument();
  });

  it("puts the delete button in the error colour", async () => {
    await renderPage({ leader: true });
    await waitFor(() => expect(screen.getByText("v1")).toBeInTheDocument());
    expect(
      within(rowFor("v1")).getByRole("button", { name: /delete version/i }),
    ).toHaveClass("MuiIconButton-colorError");
  });

  it("offers no delete button to a user who is not a project leader", async () => {
    await renderPage({ leader: false });
    await waitFor(() => expect(screen.getByText("v1")).toBeInTheDocument());
    expect(
      screen.queryByRole("button", { name: /delete version/i }),
    ).not.toBeInTheDocument();
  });
});

describe("CrfVersionManagementPage — saving both at once", () => {
  it("makes both writes when the name and the active state both changed", async () => {
    await renderPage({ leader: true });
    await waitFor(() => expect(screen.getByText("v1")).toBeInTheDocument());
    await userEvent.click(
      within(rowFor("v1")).getByRole("button", { name: /edit version/i }),
    );
    const field = await screen.findByLabelText(/version name/i);
    await userEvent.clear(field);
    await userEvent.type(field, "v1 renamed");
    await userEvent.click(
      screen.getByRole("switch", { name: /set to active version/i }),
    );
    await userEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() =>
      expect(mockInvoke).toHaveBeenCalledWith("update_crf_version", {
        id: 1,
        body: { name: "v1 renamed" },
      }),
    );
    await waitFor(() =>
      expect(mockInvoke).toHaveBeenCalledWith("set_crf_version_active", {
        id: 1,
        body: { active: true },
      }),
    );
  });
});
