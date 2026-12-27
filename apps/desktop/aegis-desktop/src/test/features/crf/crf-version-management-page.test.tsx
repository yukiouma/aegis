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
    initialEntries?: string[];
  } = {},
) {
  mockCommands({
    is_logged_in: () => true,
    current_user: () => USER,
    get_project_by_code: () =>
      opts.leader ? LEADER_PROJECT : PROJECT,
    list_crf_versions: () => {
      if (opts.listFails) throw httpError(500, "boom", "cannot read");
      return { versions: opts.versions ?? VERSIONS };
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
  it("goes back in the browser's history", async () => {
    const { router } = await renderPage({
      initialEntries: ["/project/P1/crf", "/project/P1/crf/versions"],
    });
    await waitFor(() => expect(screen.getByText("v1")).toBeInTheDocument());
    await userEvent.click(screen.getByRole("button", { name: "Back" }));
    await waitFor(() =>
      expect(router.state.location.pathname).toBe("/project/P1/crf"),
    );
  });

  it("goes to the CRF form list when there is no history to go back to", async () => {
    const { router } = await renderPage({
      initialEntries: ["/project/P1/crf/versions"],
    });
    await waitFor(() => expect(screen.getByText("v1")).toBeInTheDocument());
    await userEvent.click(screen.getByRole("button", { name: "Back" }));
    await waitFor(() =>
      expect(router.state.location.pathname).toBe("/project/P1/crf"),
    );
  });
});
