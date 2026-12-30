import "@testing-library/jest-dom/vitest";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { AegisI18nProvider } from "@aegis/ui/i18n";
import { AegisThemeProvider } from "@aegis/ui/theme";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

import { invoke } from "@tauri-apps/api/core";
import { WorkloadPage } from "../../../features/workload/pages/WorkloadPage";
import type { UserWorkload } from "../../../shared/api";
import { mockCommands, httpError } from "../../../test/helpers/tauri-mock";
import { renderInRouter } from "../../../test/helpers/file-route-utils";
import { TestQueryProvider } from "../../../test/helpers/test-query-provider";

/** Alice waits on three forms and leads one project. */
const alice: UserWorkload = {
  userCode: "u1",
  userName: "Alice",
  missionWorkload: 3,
  leaderWorkload: 1,
};
/** Bob waits on one form and leads two projects. */
const bob: UserWorkload = {
  userCode: "u2",
  userName: "Bob",
  missionWorkload: 1,
  leaderWorkload: 2,
};
/** Carol leads a project and waits on nothing. */
const carol: UserWorkload = {
  userCode: "u3",
  userName: "Carol",
  missionWorkload: 0,
  leaderWorkload: 1,
};

beforeEach(() => {
  (invoke as unknown as ReturnType<typeof vi.fn>).mockReset();
});
afterEach(() => cleanup());

async function renderPage(rows: UserWorkload[]) {
  mockCommands({
    list_user_workload: () => rows,
  });
  return renderInRouter(
    <AegisThemeProvider>
      <TestQueryProvider>
        <AegisI18nProvider>
          <WorkloadPage />
        </AegisI18nProvider>
      </TestQueryProvider>
    </AegisThemeProvider>,
  );
}

/** The names on the people axis, in the order they are drawn. */
function axisNames(): string[] {
  return Array.from(document.querySelectorAll("text"))
    .map((t) => t.textContent ?? "")
    .filter((text) => ["Alice", "Bob", "Carol"].includes(text));
}

/** The dots of the leader workload. */
function dots(): Element[] {
  // The mark of a data point carries a transform; the legend's swatch
  // for the same series does not.
  return Array.from(document.querySelectorAll("circle[transform]"));
}

/** The two checkboxes, in order. */
function checkboxes(): HTMLInputElement[] {
  return Array.from(
    document.querySelectorAll('input[type="checkbox"]'),
  ) as HTMLInputElement[];
}

describe("WorkloadPage — the graph", () => {
  it("names every person who is carrying something", async () => {
    await renderPage([alice, bob, carol]);
    await screen.findByText("Alice");
    expect(screen.getByText("Bob")).toBeInTheDocument();
    expect(screen.getByText("Carol")).toBeInTheDocument();
  });

  it("puts the heaviest at the top", async () => {
    await renderPage([alice, bob, carol]);
    await screen.findByText("Alice");
    await waitFor(() => expect(axisNames()).toHaveLength(3));
    // Alice waits on the most forms, Bob the next; Carol waits on none
    // and leads a project, so she comes last.
    expect(axisNames()).toEqual(["Alice", "Bob", "Carol"]);
  });

  it("draws a dot for each person who leads a project", async () => {
    await renderPage([alice, bob, carol]);
    await screen.findByText("Alice");
    await waitFor(() => expect(dots()).toHaveLength(3));
  });

  it("names both kinds of workload", async () => {
    await renderPage([alice, bob]);
    await screen.findByText("Alice");
    // The legend names the kinds, so a reader can tell the bar from
    // the dot.
    expect(await screen.findAllByText("Mission workload")).not.toHaveLength(0);
    expect(await screen.findAllByText("Leader workload")).not.toHaveLength(0);
  });
});

describe("WorkloadPage — the checkboxes", () => {
  it("drops the dots when the mission workload is switched off", async () => {
    await renderPage([alice, bob, carol]);
    await screen.findByText("Alice");
    await waitFor(() => expect(dots()).toHaveLength(3));

    const [missionBox] = checkboxes();
    await userEvent.click(missionBox!);

    await waitFor(() => expect(dots()).toHaveLength(0));
  });

  it("keeps the people on the axis when one kind is switched off", async () => {
    await renderPage([alice, bob, carol]);
    await screen.findByText("Alice");
    await waitFor(() => expect(axisNames()).toHaveLength(3));

    const [missionBox] = checkboxes();
    await userEvent.click(missionBox!);

    await waitFor(() => expect(axisNames()).toHaveLength(3));
    expect(screen.getByText("Carol")).toBeInTheDocument();
  });

  it("asks the reader to switch a kind on when both are off", async () => {
    await renderPage([alice, bob]);
    await screen.findByText("Alice");

    const [missionBox, leaderBox] = checkboxes();
    await userEvent.click(missionBox!);
    await userEvent.click(leaderBox!);

    expect(
      await screen.findByText(
        "Switch on a workload to see who is carrying it.",
      ),
    ).toBeInTheDocument();
    expect(dots()).toHaveLength(0);
  });
});

describe("WorkloadPage — the empty states", () => {
  it("says so when nobody is carrying anything", async () => {
    await renderPage([]);
    expect(
      await screen.findByText("Nobody is carrying anything yet."),
    ).toBeInTheDocument();
  });

  it("says so when the counts could not be fetched", async () => {
    mockCommands({
      list_user_workload: () => {
        throw httpError(500, "repository_error", "boom");
      },
    });
    renderInRouter(
      <AegisThemeProvider>
        <TestQueryProvider>
          <AegisI18nProvider>
            <WorkloadPage />
          </AegisI18nProvider>
        </TestQueryProvider>
      </AegisThemeProvider>,
    );
    expect(
      await screen.findByText(/Failed to load the workload/),
    ).toBeInTheDocument();
  });
});
