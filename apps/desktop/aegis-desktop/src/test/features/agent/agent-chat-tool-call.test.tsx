import "@testing-library/jest-dom/vitest";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { AegisI18nProvider } from "@aegis/ui/i18n";
import { AegisThemeProvider } from "@aegis/ui/theme";

// The real `Channel` asks the Tauri runtime to register a callback, so
// the test stands one in. The stand-in keeps the handler the adapter
// hands it, which is how the test delivers the turn's events.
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

beforeEach(() => {
  mockInvoke.mockReset();
  mockInvoke.mockImplementation((command: string) =>
    Promise.resolve(command === "list_agent_conversations" ? [] : {}),
  );
});

afterEach(() => cleanup());

/**
 * The channel the turn handed to the command, once the turn has
 * started.
 */
function theChannel(): MockChannel {
  const call = mockInvoke.mock.calls.find(
    ([command]) => command === "agent_send_message",
  );
  const args = call?.[1] as Record<string, unknown> | undefined;
  return args?.channel as MockChannel;
}

/**
 * Send a message and let the turn run.
 *
 * The runtime owns the composer and the transcript, so the message
 * goes in the way a user's does — and the reply comes back through
 * the channel the command was handed.
 */
async function sendAMessage(text: string) {
  const user = userEvent.setup();
  await user.type(screen.getByRole("textbox"), text);
  await user.click(screen.getByRole("button", { name: "Send message" }));

  await waitFor(() => expect(theChannel()).toBeDefined());
  const channel = theChannel();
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

/**
 * The tool call is what the model did, and the user reads it.
 *
 * The runtime draws a tool card with a section for the call and a
 * section for its result. The call's section appears only when the
 * call's arguments reach it — so this drives the whole surface and
 * looks at what the user can see.
 */
describe("the agent chat shows the tool call", () => {
  it("shows the tool's name, the arguments it was called with, and its result", async () => {
    render(renderChat());

    const channel = await sendAMessage("what projects are there?");

    channel.onmessage({
      type: "toolCallStarted",
      callId: "call-1",
      name: "list_projects",
      arguments: { limit: 10 },
    });
    channel.onmessage({
      type: "toolCallFinished",
      callId: "call-1",
      name: "list_projects",
      output: '[{"code":"DEMO-001"}]',
    });
    channel.onmessage({ type: "completed", turnId: REPLY_TURN_ID });

    // The tool's name, on the card.
    await waitFor(() =>
      expect(screen.getByText("list_projects")).toBeInTheDocument(),
    );

    // The call's own section carries the arguments the model passed.
    // The runtime draws that section only when the arguments reach
    // it, so a call without them shows nothing but its result.
    const call = await screen.findByText(/Tool call/);
    expect(screen.getAllByText(/"limit":10/).length).toBeGreaterThan(0);

    // The call's section stays collapsed. A card that is open is a
    // card taller than the runtime's own tolerance for a growing row,
    // and a row that grows past that tolerance is a row the
    // transcript stops following.
    expect(call.closest("details")).not.toHaveAttribute("open");

    // The result the tool returned, open for reading.
    const result = await screen.findByText(/Tool result/);
    expect(result.closest("details")).toHaveAttribute("open");
    expect(screen.getAllByText(/DEMO-001/).length).toBeGreaterThan(0);
  });
});
