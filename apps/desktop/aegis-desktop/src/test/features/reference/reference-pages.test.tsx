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
  return renderWithFullRouter({
    initialEntries,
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

beforeEach(() => {
  mockInvoke.mockReset();
});
afterEach(() => {
  cleanup();
  mockInvoke.mockReset();
});

describe("ReferencePagesPage", () => {
  it("renders a card for the CRF reference form kind", async () => {
    mockCommands({
      is_logged_in: () => true,
      current_user: () => admin,
    });

    await renderPage(["/references"]);

    expect(await screen.findByText("CRF reference forms")).toBeInTheDocument();
    // The card says what the kind is, not just what it is called.
    expect(
      screen.getByText("CRF forms kept as reference material."),
    ).toBeInTheDocument();
  });

  it("opens the catalogue when the card is clicked", async () => {
    mockCommands({
      is_logged_in: () => true,
      current_user: () => admin,
    });

    const { router } = await renderPage(["/references"]);

    await userEvent.click(await screen.findByText("CRF reference forms"));

    await waitFor(() =>
      expect(router.state.location.pathname).toBe("/references/crf"),
    );
  });
});
