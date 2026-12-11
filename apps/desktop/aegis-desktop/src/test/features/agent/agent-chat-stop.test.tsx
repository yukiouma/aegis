import "@testing-library/jest-dom/vitest";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { AegisI18nProvider } from "@aegis/ui/i18n";
import { AegisThemeProvider } from "@aegis/ui/theme";

// The real `Channel` asks the Tauri runtime to register a callback, so
// the test stands one in.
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

/** The id the server gave the conversation it created. */
const CONVERSATION_ID = "6f0c1a3e-2f4b-4c8a-9d1e-5a7b3c9d2e11";
/** The id the desktop gave the reply's turn. */
const REPLY_TURN_ID = "7a0c1a3e-2f4b-4c8a-9d1e-5a7b3c9d2e11";

type MockChannel = { onmessage: (event: AgentChatEvent) => void };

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

/** The channel the turn streams into. */
function theChannel(): MockChannel {
  const call = mockInvoke.mock.calls.find(
    ([command]) => command === "agent_send_message",
  );
  const args = call?.[1] as Record<string, unknown> | undefined;
  return args?.channel as MockChannel;
}

beforeEach(() => {
  mockInvoke.mockReset();
  mockInvoke.mockImplementation((command: string) => {
    if (command === "list_agent_conversations") {
      return Promise.resolve([]);
    }
    // The turn is still running: the command resolves when it ends.
    if (command === "agent_send_message") {
      return new Promise<never>(() => undefined);
    }
    return Promise.resolve({});
  });
});

afterEach(() => {
  cleanup();
});

describe("the reply can be stopped", () => {
  it("turns the send button into a stop button while the reply streams", async () => {
    const user = userEvent.setup();
    render(renderChat());

    await user.type(screen.getByRole("textbox"), "hello");
    await user.click(screen.getByRole("button", { name: /send message/i }));

    // The reply is streaming, so the button is a stop.
    const stop = await screen.findByRole("button", { name: /stop the reply/i });
    expect(stop).toBeEnabled();
    expect(
      screen.queryByRole("button", { name: /send message/i }),
    ).not.toBeInTheDocument();
  });

  it("asks the desktop to cancel the turn when the stop is pressed", async () => {
    const user = userEvent.setup();
    render(renderChat());

    await user.type(screen.getByRole("textbox"), "hello");
    await user.click(screen.getByRole("button", { name: /send message/i }));
    await waitFor(() => expect(theChannel()).toBeDefined());
    theChannel().onmessage({
      type: "started",
      conversationId: CONVERSATION_ID,
      turnId: REPLY_TURN_ID,
    });

    const stopBtn = await screen.findByRole("button", { name: /stop the reply/i });
    await user.click(stopBtn);

    // The turn is named by the id of the message that began it — the
    // id the runtime minted and the desktop sent.
    const sent = mockInvoke.mock.calls.find(
      ([command]) => command === "agent_send_message",
    );
    const args = sent?.[1] as Record<string, unknown> | undefined;
    await waitFor(() => {
      expect(mockInvoke).toHaveBeenCalledWith("agent_cancel_turn", {
        turnId: args?.turnId,
      });
    });

    // And the composer is usable again: the button is a send button
    // once more.
    await waitFor(() => {
      expect(
        screen.getByRole("button", { name: /send message/i }),
      ).toBeInTheDocument();
    });
  });
});
