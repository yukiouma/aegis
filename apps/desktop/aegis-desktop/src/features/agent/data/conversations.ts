import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import type { ChatBoxProps } from "@aegis/ui/chat";

import {
  api,
  type ApiError,
  type ConversationSummary,
  type ConversationView,
  type PartView,
} from "../../../shared/api";
import { queryKeys } from "../../../shared/query";

// The conversations the server owns, and the chat runtime's vocabulary
// for them.
//
// The runtime's own entities are not exported by name from the chat
// package, so they are read off the adapter contract — the same way the
// adapter reads its chunk vocabulary off it. That keeps the two halves
// from drifting apart.

type ChatAdapter = NonNullable<ChatBoxProps["adapter"]>;

/** A conversation as the chat runtime holds it. */
export type ChatConversation = Awaited<
  ReturnType<NonNullable<ChatAdapter["listConversations"]>>
>["conversations"][number];

/** A message as the chat runtime holds it. */
export type ChatMessage = Awaited<
  ReturnType<NonNullable<ChatAdapter["listMessages"]>>
>["messages"][number];

/** One part of a message, as the chat runtime holds it. */
export type ChatMessagePart = ChatMessage["parts"][number];

/**
 * The conversations the server holds, most recently used first.
 *
 * The list is the server's: the desktop reads it and hands it to the
 * chat runtime, rather than holding a second copy of its own.
 */
export function useListConversations() {
  return useQuery<ConversationSummary[], ApiError>({
    queryKey: queryKeys.agent.conversations(),
    queryFn: () => api.listAgentConversations(),
  });
}

/**
 * Remove a conversation, with its turns, its parts and its summaries.
 *
 * The conversation's own entry goes with it, so that reopening it does
 * not read a tree that is no longer there.
 */
export function useDeleteConversation() {
  const qc = useQueryClient();
  return useMutation<void, ApiError, string>({
    mutationFn: (id) => api.deleteAgentConversation(id),
    onSuccess: (_data, id) => {
      qc.invalidateQueries({ queryKey: queryKeys.agent.conversations() });
      qc.removeQueries({ queryKey: queryKeys.agent.conversation(id) });
    },
  });
}

/**
 * A conversation as the chat runtime holds it.
 *
 * The runtime's conversation carries a **title**, and the title is the
 * conversation's name — the first thing said in it. The server owns that
 * name, so the desktop reads it rather than computing one.
 */
export function toChatConversation(
  summary: ConversationSummary,
): ChatConversation {
  return {
    id: summary.id,
    title: summary.title,
    lastMessageAt: summary.updatedAt,
  };
}

/**
 * A conversation's turns as the chat runtime's messages.
 *
 * Only the conversation's **active branch** is read: the branch is the
 * line of talk the conversation points at, and its other branches stay
 * out of sight.
 *
 * The system turn holds the conversation's instructions rather than
 * something that was said, so it is not a message.
 */
export function toChatMessages(conversation: ConversationView): ChatMessage[] {
  const turns = new Map(conversation.turns.map((turn) => [turn.id, turn]));
  const messages: ChatMessage[] = [];

  for (const turnId of conversation.activePath) {
    const turn = turns.get(turnId);
    if (turn === undefined) continue;
    if (turn.role === "system") continue;
    messages.push({
      id: turn.id,
      conversationId: conversation.id,
      role: turn.role === "user" ? "user" : "assistant",
      parts: toChatParts(turn.parts),
      createdAt: turn.createdAt,
      status: turn.parts.some((part) => part.kind === "error")
        ? "error"
        : "sent",
    });
  }

  return messages;
}

/**
 * A turn's parts as the chat runtime's parts.
 *
 * The transcript keeps a tool call and its result as two parts, and the
 * runtime keeps one part per call — the call and then its result. So
 * the two are folded together here, into the one part the runtime
 * renders.
 */
function toChatParts(parts: PartView[]): ChatMessagePart[] {
  const mapped: ChatMessagePart[] = [];
  // Where each call's part sits, so that the result can complete it.
  const calls = new Map<string, number>();

  for (const part of parts) {
    switch (part.kind) {
      case "text":
        if (part.text !== null && part.text !== undefined) {
          mapped.push({ type: "text", text: part.text, state: "done" });
        }
        break;
      case "reasoning":
        if (part.text !== null && part.text !== undefined) {
          mapped.push({ type: "reasoning", text: part.text, state: "done" });
        }
        break;
      case "tool_call": {
        const call = toolCallOf(part);
        if (call === undefined) break;
        calls.set(call.callId, mapped.length);
        mapped.push({
          type: "dynamic-tool",
          toolInvocation: {
            toolCallId: call.callId,
            toolName: call.name,
            state: "input-available",
            input: JSON.stringify(call.arguments ?? {}),
          },
        });
        break;
      }
      case "tool_result": {
        const result = toolResultOf(part);
        if (result === undefined) break;
        const index = calls.get(result.callId);
        if (index === undefined) break;
        const call = mapped[index];
        if (call.type !== "dynamic-tool") break;
        mapped[index] = {
          type: "dynamic-tool",
          toolInvocation: {
            ...call.toolInvocation,
            state: "output-available",
            output: result.output,
          },
        };
        break;
      }
      case "error": {
        // An error part is not the model's words, so it is not folded
        // into its bubble: the message carries the failure in its
        // status, and the message says what went wrong.
        const message = errorMessageOf(part);
        if (message !== undefined) {
          mapped.push({ type: "text", text: message, state: "done" });
        }
        break;
      }
    }
  }

  return mapped;
}

/** The payload of a tool call's part. */
interface ToolCallPayload {
  callId: string;
  name: string;
  arguments?: unknown;
}

/** The payload of a tool result's part. */
interface ToolResultPayload {
  callId: string;
  name: string;
  output: string;
}

/** The payload of an error's part. */
interface ErrorPayload {
  message: string;
}

function toolCallOf(part: PartView): ToolCallPayload | undefined {
  const data = part.data as Partial<ToolCallPayload> | null | undefined;
  if (data === null || data === undefined) return undefined;
  if (typeof data.callId !== "string" || typeof data.name !== "string") {
    return undefined;
  }
  return { callId: data.callId, name: data.name, arguments: data.arguments };
}

function toolResultOf(part: PartView): ToolResultPayload | undefined {
  const data = part.data as Partial<ToolResultPayload> | null | undefined;
  if (data === null || data === undefined) return undefined;
  if (typeof data.callId !== "string" || typeof data.name !== "string") {
    return undefined;
  }
  return {
    callId: data.callId,
    name: data.name,
    output: typeof data.output === "string" ? data.output : "",
  };
}

function errorMessageOf(part: PartView): string | undefined {
  const data = part.data as Partial<ErrorPayload> | null | undefined;
  if (data === null || data === undefined) return undefined;
  return typeof data.message === "string" ? data.message : undefined;
}
