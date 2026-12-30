import "@testing-library/jest-dom/vitest";
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from "vitest";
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
/** Dave waits on a form and leads no project. */
const dave: UserWorkload = {
  userCode: "u4",
  userName: "Dave",
  missionWorkload: 1,
  leaderWorkload: 0,
};
/** Erin has a code and a name that are both longer than the axis. */
const erin: UserWorkload = {
  userCode: "USR-2024-000123",
  userName: "Wolfgang Amadeus Bartholomew",
  missionWorkload: 2,
  leaderWorkload: 0,
};

/** A person whose name the database does not hold. */
const nameless: UserWorkload = {
  userCode: "u7",
  userName: "",
  missionWorkload: 1,
  leaderWorkload: 0,
};

beforeAll(() => {
  // The chart library measures its labels with `getBBox`, which jsdom
  // does not implement. Without a measurement every label measures as
  // zero, so nothing is ever too long for the axis and nothing is ever
  // shortened — the truncation the axis does would go unseen.
  // jsdom's SVG elements are plain `SVGElement`s, which the type
  // definitions give no `getBBox` — the library calls it all the same.
  const svgElement = SVGElement.prototype as SVGElement & {
    getBBox: () => DOMRect;
  };
  svgElement.getBBox = function getBBox(this: SVGElement) {
    const text = this.textContent ?? "";
    return {
      x: 0,
      y: 0,
      width: text.length * 7,
      height: 15,
    } as DOMRect;
  };
});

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

/** The labels the people axis draws, in the order it draws them. */
function axisLabels(): string[] {
  return Array.from(
    document.querySelectorAll('[data-axis-id="y"] .MuiChartsAxis-tickLabel'),
  ).map((label) => label.textContent ?? "");
}

/** The dots of the leader workload. */
function dots(): Element[] {
  // The mark of a data point carries a transform; the legend's swatch
  // for the same series does not.
  return Array.from(document.querySelectorAll("circle[transform]"));
}

/** Where a mark sits on the scale, read from the transform it carries. */
function markX(mark: Element): number {
  return Number(/translate\(([\d.]+)/.exec(mark.getAttribute("transform") ?? "")?.[1]);
}

/** The left edge of the drawing area, where the scale reads zero. */
function originX(): number {
  return Number(
    document
      .querySelector('[data-axis-id="x"] .MuiChartsAxis-line')
      ?.getAttribute("x1"),
  );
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
    await waitFor(() => expect(axisLabels()).toHaveLength(3));
    // Alice waits on the most forms, Bob the next; Carol waits on none
    // and leads a project, so she comes last.
    expect(axisLabels()).toEqual(["Alice", "Bob", "Carol"]);
  });

  it("draws a dot for every person on the axis", async () => {
    await renderPage([alice, bob, carol]);
    await screen.findByText("Alice");
    // One dot per row, in the order of the rows — the tooltip reads a
    // row's value by the row's index, so the points line up with the
    // rows.
    await waitFor(() => expect(dots()).toHaveLength(3));
  });

  it("gives a person who leads no project a dot at zero", async () => {
    await renderPage([alice, dave]);
    await screen.findByText("Alice");
    await waitFor(() => expect(dots()).toHaveLength(2));
    // Dave leads nothing, so his dot sits where the scale reads zero.
    const origin = originX();
    expect(origin).toBeGreaterThan(0);
    expect(markX(dots()[1])).toBe(origin);
    expect(markX(dots()[1])).toBeLessThan(markX(dots()[0]));
  });

  it("draws a person's whole name, however long it is", async () => {
    await renderPage([erin, alice]);
    // The axis is as wide as the widest name it has to draw, so the
    // name is drawn whole. It is never shortened, and never replaced
    // by the code — the code is only the value the band carries.
    await waitFor(() =>
      expect(axisLabels()).toEqual(["Alice", "Wolfgang Amadeus Bartholomew"]),
    );
    expect(axisLabels()).not.toContain(erin.userCode);
  });

  it("shows a person with no name by their code", async () => {
    await renderPage([nameless]);
    // The code is the only thing that identifies a person with no
    // name, so that is what the axis draws.
    await waitFor(() => expect(axisLabels()).toEqual([nameless.userCode]));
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
    await waitFor(() => expect(axisLabels()).toHaveLength(3));

    const [missionBox] = checkboxes();
    await userEvent.click(missionBox!);

    await waitFor(() => expect(axisLabels()).toHaveLength(3));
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
