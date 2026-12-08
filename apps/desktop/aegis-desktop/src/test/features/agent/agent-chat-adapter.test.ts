import { beforeEach, describe, expect, it, vi } from "vitest";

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

import {
  createAgentChatAdapter,
  type ChatAdapter,
} from "../../../features/agent";
import type { AgentChatEvent } from "../../../shared/api";
import { mockInvoke } from "../../helpers/tauri-mock";

/** The id the runtime minted for the user's message. */
const TURN_ID = "3f6c1a3e-2f4b-4c8a-9d1e-5a7b3c9d2e11";
/** The id the server gave the conversation it created. */
const CONVERSATION_ID = "6f0c1a3e-2f4b-4c8a-9d1e-5a7b3c9d2e11";
/** The id the desktop gave the reply's turn. */
const REPLY_TURN_ID = "7a0c1a3e-2f4b-4c8a-9d1e-5a7b3c9d2e11";

type SendInput = Parameters<ChatAdapter["sendMessage"]>[0];
type MockChannel = { onmessage: (event: AgentChatEvent) => void };

function sendInput(text: string, signal?: AbortSignal): SendInput {
  return {
    message: {
      id: TURN_ID,
      role: "user",
      parts: [{ type: "text", text }],
      createdAt: "2026-01-01T00:00:00.000Z",
    } as SendInput["message"],
    messages: [],
    signal: signal ?? new AbortController().signal,
  };
}

/**
 * Start a turn. The command is invoked synchronously, so the channel
 * the adapter handed to it is there to be picked up.
 */
function startTurn(adapter: ChatAdapter, text = "hello") {
  const promise = adapter.sendMessage(sendInput(text));
  const args = mockInvoke.mock.calls[mockInvoke.mock.calls.length - 1][1] as
    | Record<string, unknown>
    | undefined;
  return { promise, args, channel: args?.channel as MockChannel };
}

async function readAll(
  stream: ReadableStream<unknown>,
): Promise<Record<string, unknown>[]> {
  const reader = stream.getReader();
  const chunks: Record<string, unknown>[] = [];
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    chunks.push(value as Record<string, unknown>);
  }
  return chunks;
}

beforeEach(() => {
  mockInvoke.mockReset();
  // The turn is still running: the command resolves when it ends.
  mockInvoke.mockReturnValue(new Promise<never>(() => undefined));
});

describe("the agent's chat adapter", () => {
  it("sends the user's text with the runtime's own message id as the turn id", () => {
    const adapter = createAgentChatAdapter({
      fallbackErrorMessage: () => "the turn failed",
    });
    startTurn(adapter, "hello");

    expect(mockInvoke).toHaveBeenCalledWith(
      "agent_send_message",
      expect.objectContaining({
        turnId: TURN_ID,
        text: "hello",
      }),
    );
    // No conversation yet: the server creates it with the first message.
    const args = mockInvoke.mock.calls[0][1] as Record<string, unknown>;
    expect(args.conversationId).toBeUndefined();
  });

  it("turns the started event into the runtime's start chunk, first in the stream", async () => {
    const adapter = createAgentChatAdapter({
      fallbackErrorMessage: () => "the turn failed",
    });
    const { promise, channel } = startTurn(adapter);

    channel.onmessage({
      type: "started",
      conversationId: CONVERSATION_ID,
      turnId: REPLY_TURN_ID,
    });
    const stream = await promise;
    channel.onmessage({ type: "completed", turnId: REPLY_TURN_ID });
    const chunks = await readAll(stream);

    expect(chunks[0]).toEqual({
      type: "start",
      messageId: REPLY_TURN_ID,
      conversationId: CONVERSATION_ID,
    });
  });

  it("turns the text deltas into the runtime's text chunks, in order", async () => {
    const adapter = createAgentChatAdapter({
      fallbackErrorMessage: () => "the turn failed",
    });
    const { promise, channel } = startTurn(adapter);

    channel.onmessage({
      type: "started",
      conversationId: CONVERSATION_ID,
      turnId: REPLY_TURN_ID,
    });
    const stream = await promise;
    channel.onmessage({ type: "textDelta", text: "Hello" });
    channel.onmessage({ type: "textDelta", text: " world" });
    channel.onmessage({ type: "completed", turnId: REPLY_TURN_ID });
    const chunks = await readAll(stream);

    expect(chunks.map((chunk) => chunk.type)).toEqual([
      "start",
      "text-start",
      "text-delta",
      "text-delta",
      "text-end",
      "finish",
    ]);
    expect(chunks[2]).toMatchObject({ delta: "Hello" });
    expect(chunks[3]).toMatchObject({ delta: " world" });
  });

  it("turns the reasoning deltas into the runtime's reasoning chunks", async () => {
    const adapter = createAgentChatAdapter({
      fallbackErrorMessage: () => "the turn failed",
    });
    const { promise, channel } = startTurn(adapter);

    channel.onmessage({
      type: "started",
      conversationId: CONVERSATION_ID,
      turnId: REPLY_TURN_ID,
    });
    const stream = await promise;
    channel.onmessage({ type: "reasoningDelta", text: "thinking" });
    channel.onmessage({ type: "completed", turnId: REPLY_TURN_ID });
    const chunks = await readAll(stream);

    expect(chunks.map((chunk) => chunk.type)).toEqual([
      "start",
      "reasoning-start",
      "reasoning-delta",
      "reasoning-end",
      "finish",
    ]);
    expect(chunks[2]).toMatchObject({ delta: "thinking" });
  });

  it("turns a tool call into the runtime's tool chunks, and its result into the output", async () => {
    const adapter = createAgentChatAdapter({
      fallbackErrorMessage: () => "the turn failed",
    });
    const { promise, channel } = startTurn(adapter);

    channel.onmessage({
      type: "started",
      conversationId: CONVERSATION_ID,
      turnId: REPLY_TURN_ID,
    });
    const stream = await promise;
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
      output: "[]",
    });
    channel.onmessage({ type: "completed", turnId: REPLY_TURN_ID });
    const chunks = await readAll(stream);

    // The call arrives the way the model wrote it: the call starts,
    // the arguments come in pieces, and then they are all there.
    expect(chunks.map((chunk) => chunk.type)).toEqual([
      "start",
      "tool-input-start",
      "tool-input-delta",
      "tool-input-available",
      "tool-output-available",
      "finish",
    ]);
    expect(chunks[1]).toMatchObject({
      toolCallId: "call-1",
      toolName: "list_projects",
    });
    // The arguments travel as the JSON the model wrote: the runtime
    // draws the call's section only when the input is there.
    expect(chunks[3]).toMatchObject({
      toolCallId: "call-1",
      toolName: "list_projects",
      input: '{"limit":10}',
    });
    expect(chunks[4]).toMatchObject({ toolCallId: "call-1", output: "[]" });
  });

  it("fails the stream when the turn reports a failure", async () => {
    const adapter = createAgentChatAdapter({
      fallbackErrorMessage: () => "the turn failed",
    });
    const { promise, channel } = startTurn(adapter);

    channel.onmessage({
      type: "started",
      conversationId: CONVERSATION_ID,
      turnId: REPLY_TURN_ID,
    });
    const stream = await promise;
    channel.onmessage({ type: "failed", message: "the model gave up" });

    await expect(readAll(stream)).rejects.toThrow("the model gave up");
  });

  it("carries the conversation's id into the next turn", async () => {
    const adapter = createAgentChatAdapter({
      fallbackErrorMessage: () => "the turn failed",
    });
    const first = startTurn(adapter);
    first.channel.onmessage({
      type: "started",
      conversationId: CONVERSATION_ID,
      turnId: REPLY_TURN_ID,
    });
    await first.promise;

    const second = startTurn(adapter, "again");

    expect(second.args?.conversationId).toBe(CONVERSATION_ID);
  });

  it("rejects the send when the turn fails before it produced anything", async () => {
    mockInvoke.mockReturnValue(
      Promise.reject(new Error("no active credential")),
    );
    const adapter = createAgentChatAdapter({
      fallbackErrorMessage: () => "the turn failed",
    });

    await expect(adapter.sendMessage(sendInput("hello"))).rejects.toThrow(
      "no active credential",
    );
  });

  it("stops enqueuing once the runtime has aborted the turn", async () => {
    const adapter = createAgentChatAdapter({
      fallbackErrorMessage: () => "the turn failed",
    });
    const controller = new AbortController();
    const promise = adapter.sendMessage(sendInput("hello", controller.signal));
    const channel = mockInvoke.mock.calls[0][1].channel as MockChannel;

    channel.onmessage({
      type: "started",
      conversationId: CONVERSATION_ID,
      turnId: REPLY_TURN_ID,
    });
    const stream = await promise;
    controller.abort();
    channel.onmessage({ type: "textDelta", text: "too late" });

    const chunks = await readAll(stream);
    expect(chunks.map((chunk) => chunk.type)).toEqual(["start"]);
  });
});
