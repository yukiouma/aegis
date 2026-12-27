import "@testing-library/jest-dom/vitest";
import { cleanup, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { AegisI18nProvider } from "@aegis/ui/i18n";
import { AegisThemeProvider } from "@aegis/ui/theme";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

import { renderWithFullRouter } from "../../helpers/file-route-utils";
import { mockCommands, mockInvoke } from "../../helpers/tauri-mock";
import { TestQueryProvider } from "../../helpers/test-query-provider";

async function renderPage(initialEntries: string[]) {
  return renderWithFullRouter({    initialEntries,
    wrapper: ({ children }) => (
      <AegisThemeProvider>
        <TestQueryProvider>
          <AegisI18nProvider>{children}</AegisI18nProvider>
        </TestQueryProvider>
      </AegisThemeProvider>
    ),
  });
}

const admin = {
  id: 1,
  code: "u",
  name: "U",
  role: "admin",
  active: true,
  createdAt: "2026-01-01T00:00:00Z",
  updatedAt: "2026-01-01T00:00:00Z",
};

const project = {
  id: 1,
  code: "STUDY-1",
  description: "",
  members: { leaders: [], workers: [] },
  unblindMembers: { leaders: [], workers: [] },
  tags: [],
  active: true,
  createdAt: "2026-01-01T00:00:00Z",
  updatedAt: "2026-01-01T00:00:00Z",
};

const referenceForm = {
  id: 11,
  versionId: 7,
  code: "AE",
  name: "Adverse Events",
  order: 0,
  notSubmitted: false,
  approved: false,
  reference: true,
  createdAt: "2026-01-01T00:00:00Z",
  updatedAt: "2026-01-01T00:00:00Z",
};

beforeEach(() => {
  mockInvoke.mockReset();
});
afterEach(() => {
  cleanup();
  mockInvoke.mockReset();
});

describe("CrfReferenceFormListPage", () => {
  it("renders one reference form row with its project and version", async () => {
    mockCommands({
      is_logged_in: () => true,
      current_user: () => admin,
      list_crf_reference_forms: () => ({ forms: [referenceForm] }),
      list_projects: () => [project],
      list_crf_versions: () => ({
        versions: [
          {
            id: 7,
            projectCode: "STUDY-1",
            name: "Draft 1",
            active: true,
            createdAt: "2026-01-01T00:00:00Z",
            updatedAt: "2026-01-01T00:00:00Z",
          },
        ],
      }),
    });

    renderPage(["/references/crf"]);

    expect(await screen.findByText("Adverse Events")).toBeInTheDocument();
    expect(screen.getByText("AE")).toBeInTheDocument();
    // The project and the version the form was taken from — without
    // them two forms sharing a code cannot be told apart. They come
    // from a second query, so wait for them rather than racing them.
    expect(await screen.findByText("STUDY-1")).toBeInTheDocument();
    expect(await screen.findByText("Draft 1")).toBeInTheDocument();
  });

  it("renders the row even when the form's version cannot be resolved", async () => {
    mockCommands({
      is_logged_in: () => true,
      current_user: () => admin,
      list_crf_reference_forms: () => ({
        forms: [{ ...referenceForm, versionId: 999 }],
      }),
      list_projects: () => [project],
      list_crf_versions: () => ({ versions: [] }),
    });

    renderPage(["/references/crf"]);

    expect(await screen.findByText("Adverse Events")).toBeInTheDocument();
    expect(screen.getByText("AE")).toBeInTheDocument();
  });

  it("shows an empty state when nothing is reference material", async () => {
    mockCommands({
      is_logged_in: () => true,
      current_user: () => admin,
      list_crf_reference_forms: () => ({ forms: [] }),
      list_projects: () => [project],
      list_crf_versions: () => ({ versions: [] }),
    });

    renderPage(["/references/crf"]);

    expect(
      await screen.findByText("No CRF reference forms yet."),
    ).toBeInTheDocument();
    expect(screen.queryByText("Adverse Events")).not.toBeInTheDocument();
  });

  it("shows a spinner while it loads, so an empty list is never mistaken for an empty catalogue", async () => {
    mockCommands({
      is_logged_in: () => true,
      current_user: () => admin,
      // A read that never settles leaves the page in its loading state.
      list_crf_reference_forms: () => new Promise(() => {}),
      list_projects: () => [project],
      list_crf_versions: () => ({ versions: [] }),
    });

    await renderPage(["/references/crf"]);

    expect(await screen.findByRole("progressbar")).toBeInTheDocument();
    expect(
      screen.queryByText("No CRF reference forms yet."),
    ).not.toBeInTheDocument();
  });

  it("shows an error instead of an empty list when the fetch fails", async () => {
    mockCommands({
      is_logged_in: () => true,
      current_user: () => admin,
      list_crf_reference_forms: () => {
        throw {
          kind: "http",
          status: 500,
          code: "repository_error",
          message: "boom",
        };
      },
      list_projects: () => [project],
      list_crf_versions: () => ({ versions: [] }),
    });

    renderPage(["/references/crf"]);

    expect(
      await screen.findByText(/Could not load the CRF reference forms/),
    ).toBeInTheDocument();
    expect(screen.queryByText("No CRF reference forms yet.")).not.toBeInTheDocument();
  });

  it("offers an admin the control that opens the marking page", async () => {
    mockCommands({
      is_logged_in: () => true,
      current_user: () => admin,
      list_crf_reference_forms: () => ({ forms: [referenceForm] }),
      list_projects: () => [project],
      list_crf_versions: () => ({ versions: [] }),
    });

    const { router } = await renderPage(["/references/crf"]);

    await userEvent.click(
      await screen.findByLabelText("Add CRF reference forms"),
    );

    await waitFor(() =>
      expect(router.state.location.pathname).toBe("/references/crf/add"),
    );
  });

  it("hides that control from a general user", async () => {
    mockCommands({
      is_logged_in: () => true,
      current_user: () => ({ ...admin, role: "general" }),
      list_crf_reference_forms: () => ({ forms: [referenceForm] }),
      list_projects: () => [project],
      list_crf_versions: () => ({ versions: [] }),
    });

    await renderPage(["/references/crf"]);

    expect(await screen.findByText("Adverse Events")).toBeInTheDocument();
    expect(
      screen.queryByLabelText("Add CRF reference forms"),
    ).not.toBeInTheDocument();
  });

  it("offers an admin the control that removes a form from the catalogue", async () => {
    mockCommands({
      is_logged_in: () => true,
      current_user: () => admin,
      list_crf_reference_forms: () => ({ forms: [referenceForm] }),
      list_projects: () => [project],
      list_crf_versions: () => ({ versions: [] }),
    });

    await renderPage(["/references/crf"]);

    expect(
      await screen.findByLabelText("Remove from the CRF reference forms"),
    ).toBeInTheDocument();
  });

  it("hides the remove control from a general user", async () => {
    mockCommands({
      is_logged_in: () => true,
      current_user: () => ({ ...admin, role: "general" }),
      list_crf_reference_forms: () => ({ forms: [referenceForm] }),
      list_projects: () => [project],
      list_crf_versions: () => ({ versions: [] }),
    });

    await renderPage(["/references/crf"]);

    expect(await screen.findByText("Adverse Events")).toBeInTheDocument();
    expect(
      screen.queryByLabelText("Remove from the CRF reference forms"),
    ).not.toBeInTheDocument();
  });

  it("asks for confirmation before it removes a form, then unsets the state", async () => {
    const writes: unknown[] = [];
    let current = { ...referenceForm };
    mockCommands({
      is_logged_in: () => true,
      current_user: () => admin,
      list_crf_reference_forms: () => ({
        forms: current.reference ? [current] : [],
      }),
      list_projects: () => [project],
      list_crf_versions: () => ({ versions: [] }),
      set_crf_form_reference: (args: unknown) => {
        writes.push(args);
        current = {
          ...referenceForm,
          reference: (args as { reference: boolean }).reference,
        };
        return current;
      },
    });

    await renderPage(["/references/crf"]);

    await userEvent.click(
      await screen.findByLabelText("Remove from the CRF reference forms"),
    );

    // The removal is confirmed before it runs — nothing is written
    // until the confirmation is accepted.
    expect(
      await screen.findByText(
        /Remove "AE — Adverse Events" from the CRF reference forms\?/,
      ),
    ).toBeInTheDocument();
    expect(writes).toEqual([]);

    await userEvent.click(screen.getByRole("button", { name: "Remove" }));

    await waitFor(() =>
      expect(writes).toEqual([{ id: 11, reference: false }]),
    );
    // The catalogue refreshes, and the form is gone from it.
    await waitFor(
      () =>
        expect(screen.queryByText("Adverse Events")).not.toBeInTheDocument(),
      // The filter runs after the search field's debounce settles.
      { timeout: 3000 },
    );
  });

  it("filters the rows by the form's code or name", async () => {
    mockCommands({
      is_logged_in: () => true,
      current_user: () => admin,
      list_crf_reference_forms: () => ({
        forms: [
          referenceForm,
          {
            ...referenceForm,
            id: 12,
            code: "VS",
            name: "Vital Signs",
          },
        ],
      }),
      list_projects: () => [project],
      list_crf_versions: () => ({ versions: [] }),
    });

    await renderPage(["/references/crf"]);

    expect(await screen.findByText("Vital Signs")).toBeInTheDocument();

    await userEvent.type(
      await screen.findByPlaceholderText("Search by code or name"),
      "vital",
    );

    // The filter runs on the client, over the list already in hand.
    await waitFor(
      () =>
        expect(screen.queryByText("Adverse Events")).not.toBeInTheDocument(),
      // The filter runs after the search field's debounce settles.
      { timeout: 3000 },
    );
    expect(screen.getByText("Vital Signs")).toBeInTheDocument();
  });

  it("carries the keyword to the form, so the back control restores it", async () => {
    mockCommands({
      is_logged_in: () => true,
      current_user: () => admin,
      list_crf_reference_forms: () => ({
        forms: [
          referenceForm,
          {
            ...referenceForm,
            id: 12,
            code: "VS",
            name: "Vital Signs",
          },
        ],
      }),
      list_projects: () => [project],
      list_crf_versions: () => ({ versions: [] }),
      get_crf_form_by_id: () => referenceForm,
      get_crf_form_details: () => ({ form: referenceForm, formAnnotations: [], items: [], domainAnnotations: [] }),
    });

    const { router } = await renderPage(["/references/crf"]);

    await userEvent.type(
      await screen.findByPlaceholderText("Search by code or name"),
      "vital",
    );
    await waitFor(
      () =>
        expect(screen.queryByText("Adverse Events")).not.toBeInTheDocument(),
      // The filter runs after the search field's debounce settles.
      { timeout: 3000 },
    );

    await userEvent.click(await screen.findByLabelText("Open form detail"));
    // The filter left only the "Vital Signs" row, so that is the form
    // that opens.
    await waitFor(() =>
      expect(router.state.location.pathname).toBe("/references/crf/12"),
    );

    await userEvent.click(screen.getByLabelText("Back"));

    // The catalogue comes back with the keyword still applied.
    await waitFor(() =>
      expect(router.state.location.pathname).toBe("/references/crf"),
    );
    expect(
      await screen.findByPlaceholderText("Search by code or name"),
    ).toHaveValue("vital");
    await waitFor(
      () =>
        expect(screen.queryByText("Adverse Events")).not.toBeInTheDocument(),
      // The filter runs after the search field's debounce settles.
      { timeout: 3000 },
    );
    expect(screen.getByText("Vital Signs")).toBeInTheDocument();
  });
});
