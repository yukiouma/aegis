import "@testing-library/jest-dom/vitest";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { AegisI18nProvider } from "@aegis/ui/i18n";
import { AegisThemeProvider } from "@aegis/ui/theme";

vi.mock("@tauri-apps/api/core", () => {
  class Channel<T> {
    onmessage: (response: T) => void = () => undefined;
    constructor(onmessage?: (response: T) => void) {
      if (onmessage) {
        this.onmessage = onmessage;
      }
    }
    toJSON(): string {
      return "__CHANNEL__:1";
    }
  }
  return { invoke: vi.fn(), Channel };
});

import { AgentChat } from "../../../features/agent";
import type { AgentChatEvent } from "../../../shared/api";
import { mockInvoke } from "../../helpers/tauri-mock";
import { TestQueryProvider } from "../../helpers/test-query-provider";

const CONVERSATION_ID = "6f0c1a3e-2f4b-4c8a-9d1e-5a7b3c9d2e11";
const REPLY_TURN_ID = "7a0c1a3e-2f4b-4c8a-9d1e-5a7b3c9d2e11";

/**
 * The distance from the bottom, in pixels, within which the runtime
 * still counts the reader as being at the bottom.
 *
 * It is the runtime's own default, and the chat surface is designed
 * around it: a tool card that is taller than this stops the transcript
 * from following the reply, so the card keeps its sections collapsed.
 */
const AT_BOTTOM_ZONE = 150;

type MockChannel = { onmessage: (event: AgentChatEvent) => void };

/**
 * A ResizeObserver the test fires by hand.
 *
 * jsdom has no layout, so no row ever grows and the observer never
 * fires on its own. The runtime follows a streaming reply through that
 * observer, so the test has to fire it — and the scroller's geometry
 * has to be faked for the runtime to read.
 */
class TestResizeObserver {
  static readonly instances: TestResizeObserver[] = [];

  constructor(private readonly callback: ResizeObserverCallback) {
    TestResizeObserver.instances.push(this);
  }

  observe(): void {}
  unobserve(): void {}
  disconnect(): void {}

  /** The row grew. */
  fire(): void {
    this.callback([], this as unknown as ResizeObserver);
  }

  /** Fire every observer that is watching a row. */
  static fireAll(): void {
    for (const instance of TestResizeObserver.instances) {
      instance.fire();
    }
  }
}

/** The scroller's geometry, faked the way a browser would report it. */
interface Geometry {
  scrollHeight: number;
  clientHeight: number;
  scrollTop: number;
}

/**
 * Give the scroller a size, and let the test grow it.
 *
 * `scrollTop` clamps the way a browser's does, so "at the bottom" is
 * the same number the runtime computes it against.
 */
function fakeGeometry(scroller: HTMLElement): Geometry {
  const geometry: Geometry = {
    scrollHeight: 1000,
    clientHeight: 400,
    scrollTop: 0,
  };
  Object.defineProperty(scroller, "scrollHeight", {
    configurable: true,
    get: () => geometry.scrollHeight,
  });
  Object.defineProperty(scroller, "clientHeight", {
    configurable: true,
    get: () => geometry.clientHeight,
  });
  Object.defineProperty(scroller, "scrollTop", {
    configurable: true,
    get: () => geometry.scrollTop,
    set: (value: number) => {
      geometry.scrollTop = Math.min(
        Math.max(value, 0),
        Math.max(geometry.scrollHeight - geometry.clientHeight, 0),
      );
    },
  });
  return geometry;
}

/** Let the runtime's animation frames run. */
async function frames(count = 4): Promise<void> {
  for (let index = 0; index < count; index += 1) {
    await new Promise((resolve) => setTimeout(resolve, 20));
  }
}

beforeEach(() => {
  mockInvoke.mockReset();
  mockInvoke.mockImplementation((command: string) =>
    Promise.resolve(command === "list_agent_conversations" ? [] : {}),
  );
  TestResizeObserver.instances.length = 0;
  vi.stubGlobal("ResizeObserver", TestResizeObserver);
});

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

async function startATurn() {
  const user = userEvent.setup();
  await user.type(screen.getByRole("textbox"), "hello");
  await user.click(screen.getByRole("button", { name: "Send message" }));

  await waitFor(() =>
    expect(
      mockInvoke.mock.calls.some(([command]) => command === "agent_send_message"),
    ).toBe(true),
  );
  const call = mockInvoke.mock.calls.find(
    ([command]) => command === "agent_send_message",
  );
  const args = call?.[1] as Record<string, unknown> | undefined;
  const channel = args?.channel as MockChannel;
  channel.onmessage({
    type: "started",
    conversationId: CONVERSATION_ID,
    turnId: REPLY_TURN_ID,
  });
  return channel;
}

function renderChat() {
  return (
    <AegisThemeProvider>
      <AegisI18nProvider>
        <TestQueryProvider>
          <AgentChat />
        </TestQueryProvider>
      </AegisI18nProvider>
    </AegisThemeProvider>
  );
}

describe("the transcript follows the reply", () => {
  it("keeps following while the row grows inside the runtime's own zone", async () => {
    const { container } = render(renderChat());
    const scroller = container.querySelector('[role="log"]') as HTMLElement;
    const geometry = fakeGeometry(scroller);

    const channel = await startATurn();

    // The reply starts at the bottom.
    TestResizeObserver.fireAll();
    await frames();
    expect(geometry.scrollTop).toBe(geometry.scrollHeight - geometry.clientHeight);

    // The row grows by less than the zone the runtime allows for.
    geometry.scrollHeight += AT_BOTTOM_ZONE;
    channel.onmessage({
      type: "toolCallStarted",
      callId: "call-1",
      name: "list_projects",
      arguments: { limit: 10 },
    });
    TestResizeObserver.fireAll();
    await frames();

    expect(geometry.scrollTop).toBe(geometry.scrollHeight - geometry.clientHeight);
  });

  it("gives up when the row grows past the zone — the reason a tool card stays short", async () => {
    const { container } = render(renderChat());
    const scroller = container.querySelector('[role="log"]') as HTMLElement;
    const geometry = fakeGeometry(scroller);

    const channel = await startATurn();

    TestResizeObserver.fireAll();
    await frames();
    const bottom = geometry.scrollHeight - geometry.clientHeight;
    expect(geometry.scrollTop).toBe(bottom);

    // The row grows by more than the zone: the runtime gives up on
    // following, and holds the reader where they were. This is the
    // boundary the chat surface is designed around — a tool card
    // taller than the zone would stop the transcript from following.
    geometry.scrollHeight += AT_BOTTOM_ZONE + 100;
    channel.onmessage({
      type: "toolCallStarted",
      callId: "call-1",
      name: "list_projects",
      arguments: { limit: 10 },
    });
    TestResizeObserver.fireAll();
    await frames();

    expect(geometry.scrollTop).toBe(bottom);
  });
});
