import { useEffect, useMemo, useRef, useState } from "react";
import { Box } from "@aegis/ui/mui";
import { useI18n, type TranslationKey } from "@aegis/ui/i18n";
import { ChatBox, type ChatBoxProps } from "@aegis/ui/chat";

import { createAgentChatAdapter } from "../data/agentChat";

/**
 * The tool part's own props, read off the `ChatBox`'s own prop type.
 *
 * The runtime keeps the expansion policy for a tool card in the props
 * of the part renderer, and the `ChatBox` does not name that type — so
 * it is read off the prop the `ChatBox` does expose.
 */
type ToolPartProps = NonNullable<
  NonNullable<
    NonNullable<
      NonNullable<ChatBoxProps["slotProps"]>["messageContent"]
    >["partProps"]
  >["tool"]
>;

/**
 * Which of a tool card's sections start open.
 *
 * The runtime opens the **output** section when the tool's result
 * arrives, and the **input** section only while the tool is still
 * gathering its arguments — so a call's arguments would sit collapsed
 * behind a summary line. They are what the model did, and the user
 * reads them: the input section starts open.
 *
 * The card itself and the output section are left to the runtime's own
 * default, so the card still opens as the tool starts and the result
 * still opens as it lands.
 */
const TOOL_SECTION_EXPANSION: ToolPartProps["defaultExpanded"] = {
  "*": (ownerState) => (ownerState.section === "input" ? true : undefined),
};

/**
 * The chat runtime labels a message's status and a tool call's state
 * through functions, so the catalogue is reached through a map rather
 * than through a key built at runtime.
 */
const MESSAGE_STATUS_LABEL: Record<string, TranslationKey> = {
  pending: "agent.chat.message.status.pending",
  sending: "agent.chat.message.status.sending",
  streaming: "agent.chat.message.status.streaming",
  sent: "agent.chat.message.status.sent",
  read: "agent.chat.message.status.read",
  error: "agent.chat.message.status.error",
  cancelled: "agent.chat.message.status.cancelled",
};

const TOOL_STATE_LABEL: Record<string, TranslationKey> = {
  "input-streaming": "agent.chat.toolState.running",
  "input-available": "agent.chat.toolState.running",
  "approval-requested": "agent.chat.toolState.awaitingApproval",
  "approval-responded": "agent.chat.toolState.running",
  "output-available": "agent.chat.toolState.completed",
  "output-error": "agent.chat.toolState.failed",
  "output-denied": "agent.chat.toolState.denied",
};

/**
 * The chat surface.
 *
 * The component owns the **adapter** it gives the runtime and nothing
 * else: the runtime owns the transcript, the streaming state and the
 * composer. The page that mounts it owns nothing but where it sits.
 *
 * The conversation is fresh: the first message creates it on the server,
 * and the id comes back in the turn's first event.
 */
export function AgentChat() {
  const { t } = useI18n();
  const [conversationId, setConversationId] = useState<string | undefined>(
    undefined,
  );

  // The adapter is built once: rebuilding it would drop the
  // conversation, and the conversation lives for the whole session.
  // `t` changes with the locale, so the one string the adapter reads
  // late is kept in a ref instead of being captured.
  const fallbackErrorMessage = useRef(t("agent.chat.error.generic"));
  useEffect(() => {
    fallbackErrorMessage.current = t("agent.chat.error.generic");
  }, [t]);

  const adapter = useMemo(
    () =>
      createAgentChatAdapter({
        onConversationId: setConversationId,
        fallbackErrorMessage: () => fallbackErrorMessage.current,
      }),
    [],
  );

  return (
    <Box
      sx={{
        display: "flex",
        flexDirection: "column",
        height: "100%",
        minHeight: 0,
        border: 1,
        borderColor: "divider",
        borderRadius: 1,
        overflow: "hidden",
      }}
    >
      <ChatBox
        adapter={adapter}
        variant="compact"
        density="compact"
        // The runtime scopes a reply to the active conversation, so the
        // id the server named is handed to it as soon as it is known.
        activeConversationId={conversationId}
        features={{
          // The conversation list is out of scope: one session, one
          // conversation, and the server owns the rest.
          conversationList: false,
          // This feature has no attachment pipeline.
          attachments: false,
          // The header titles the conversation, and the conversation does
          // not exist until the first message — so it would be an empty
          // bar over the empty state. Its actions belong to a
          // conversation list this feature does not have.
          conversationHeader: false,
          // The reply is in flight from the moment the user sends, which
          // is before the runtime knows that an assistant is replying.
          streamingIndicator: true,
          // There are no prompt suggestions to offer.
          suggestions: false,
        }}
        localeText={{
          composerInputPlaceholder: t("agent.chat.composer.placeholder"),
          composerInputAriaLabel: t("agent.chat.composer.ariaLabel"),
          composerSendButtonLabel: t("agent.chat.composer.send"),
          composerLandmarkLabel: t("agent.chat.composer.landmark"),
          threadLandmarkLabel: t("agent.chat.thread.landmark"),
          threadNoMessagesLabel: t("agent.chat.thread.empty"),
          threadNoMessagesHelperText: t("agent.chat.thread.emptyHelper"),
          messageListLabel: t("agent.chat.message.listLabel"),
          messageLabel: t("agent.chat.message.label"),
          messageActionsLabel: t("agent.chat.message.actionsLabel"),
          messageCopyButtonLabel: t("agent.chat.message.copy"),
          retryButtonLabel: t("agent.chat.message.retry"),
          messageAuthorUserLabel: t("agent.chat.message.user"),
          messageAuthorAssistantLabel: t("agent.chat.message.assistant"),
          messageAuthorSystemLabel: t("agent.chat.message.system"),
          messageReasoningLabel: t("agent.chat.message.reasoning"),
          messageReasoningStreamingLabel: t(
            "agent.chat.message.reasoningStreaming",
          ),
          messageToolInputLabel: t("agent.chat.message.toolInput"),
          messageToolOutputLabel: t("agent.chat.message.toolOutput"),
          genericErrorLabel: t("agent.chat.error.generic"),
          loadingLabel: t("agent.chat.loading"),
          scrollToBottomLabel: t("agent.chat.scrollToBottom"),
          messageStatusLabel: (status) => {
            const key = MESSAGE_STATUS_LABEL[status];
            return key === undefined ? status : t(key);
          },
          toolStateLabel: (state) => {
            const key = TOOL_STATE_LABEL[state];
            return key === undefined ? state : t(key);
          },
        }}
        slotProps={{
          messageContent: {
            partProps: {
              tool: {
                defaultExpanded: TOOL_SECTION_EXPANSION,
              },
            },
          },
        }}
        sx={{ flex: 1, minHeight: 0 }}
      />
    </Box>
  );
}
