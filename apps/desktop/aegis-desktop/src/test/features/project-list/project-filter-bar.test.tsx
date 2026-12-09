import "@testing-library/jest-dom/vitest";
import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { AegisI18nProvider } from "@aegis/ui/i18n";
import { AegisThemeProvider } from "@aegis/ui/theme";

import { ProjectFilterBar } from "../../../features/project-list/components/ProjectFilterBar";

afterEach(() => cleanup());

function renderBar(props: {
  query?: string;
  involve?: boolean;
  onQueryChange?: (v: string) => void;
  onInvolveChange?: (v: boolean) => void;
} = {}) {
  const onQueryChange = props.onQueryChange ?? vi.fn();
  const onInvolveChange = props.onInvolveChange ?? vi.fn();
  return {
    onQueryChange,
    onInvolveChange,
    ...render(
      <AegisThemeProvider>
        <AegisI18nProvider>
          <ProjectFilterBar
            query={props.query ?? ""}
            involve={props.involve ?? false}
            onQueryChange={onQueryChange}
            onInvolveChange={onInvolveChange}
          />
        </AegisI18nProvider>
      </AegisThemeProvider>,
    ),
  };
}

describe("ProjectFilterBar", () => {
  it("renders the search field with the current value", () => {
    renderBar({ query: "alpha" });
    expect(screen.getByPlaceholderText(/search/i)).toHaveValue("alpha");
  });

  it("renders the Involve checkbox", () => {
    renderBar({ involve: false });
    expect(screen.getByRole("checkbox", { name: /involve/i })).not.toBeChecked();
  });

  it("checks the Involve checkbox when involve=true", () => {
    renderBar({ involve: true });
    expect(screen.getByRole("checkbox", { name: /involve/i })).toBeChecked();
  });

  it("calls onQueryChange when the search field changes", async () => {
    const { onQueryChange } = renderBar();
    await userEvent.type(screen.getByPlaceholderText(/search/i), "a");
    expect(onQueryChange).toHaveBeenLastCalledWith("a");
  });

  it("calls onInvolveChange when the checkbox is clicked", async () => {
    const { onInvolveChange } = renderBar({ involve: false });
    await userEvent.click(screen.getByRole("checkbox", { name: /involve/i }));
    expect(onInvolveChange).toHaveBeenCalledWith(true);
  });

  it("does not render a separate tag filter input (merged into search)", () => {
    renderBar({ query: "demo" });
    // The old tag field carried a `label`; the merged design has a single
    // search input, so neither spelling of a tag filter may appear.
    expect(screen.queryByLabelText(/filter by tag/i)).not.toBeInTheDocument();
    expect(
      screen.queryByPlaceholderText(/filter by tag/i),
    ).not.toBeInTheDocument();
    expect(screen.getByPlaceholderText(/search/i)).toHaveValue("demo");
  });
});