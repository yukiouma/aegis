import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { Box } from "@aegis/ui/mui";
import { useI18n, type TranslationKey } from "@aegis/ui/i18n";
import { ChatBox, type ChatConversationListProps } from "@aegis/ui/chat";

import { queryKeys, useQueryClient } from "../../../shared/query";

import { createAgentChatAdapter } from "../data/agentChat";
import { toChatConversation, useListConversations } from "../data/conversations";

import { AgentConversations, StreamingConversationContext } from "./AgentConversations";
import { AgentSendButton } from "./AgentSendButton";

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
 * The component owns the **adapter** it gives the runtime and the
 * conversation the runtime is showing. The runtime owns the transcript,
 * the streaming state and the composer; the page that mounts it owns
 * nothing but where it sits.
 *
 * The conversation list is the runtime's own list: the desktop hands it
 * the conversations the server holds and lets it select one. The
 * desktop's part is the pane around it — the control that starts a new
 * conversation and the control that removes one.
 */
export function AgentChat() {
  const { t } = useI18n();
  const queryClient = useQueryClient();
  const { data: conversations } = useListConversations();

  // The conversation the runtime is showing. It is the server's own
  // conversation once one exists: the turn's first event names it, and
  // the list selects it.
  const [activeConversationId, setActiveConversationId] = useState<
    string | undefined
  >(undefined);
  // The conversation the model is replying in. A conversation cannot be
  // removed while the model is replying in it.
  const [streamingConversationId, setStreamingConversationId] = useState<
    string | undefined
  >(undefined);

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
        queryClient,
        onConversationId: (conversationId) => {
          setActiveConversationId(conversationId);
          setStreamingConversationId(conversationId);
        },
        fallbackErrorMessage: () => fallbackErrorMessage.current,
      }),
    [queryClient],
  );

  // The conversation that was last used opens with the application, so
  // that the user resumes rather than starts over.
  const openedRef = useRef(false);
  useEffect(() => {
    if (openedRef.current) return;
    if (conversations === undefined) return;
    openedRef.current = true;
    setActiveConversationId(conversations[0]?.id);
  }, [conversations]);

  // The conversations the runtime holds. The server's order is the one
  // the user sees: the most recently used first.
  const chatConversations = useMemo(
    () => (conversations ?? []).map(toChatConversation),
    [conversations],
  );

  // Read through a ref, so that the pane and the list inside it keep
  // their identity while a turn runs.
  const conversationsRef = useRef(conversations);
  useEffect(() => {
    conversationsRef.current = conversations;
  }, [conversations]);

  /**
   * Start a new conversation.
   *
   * Nothing is created on the server: the conversation comes into being
   * when something is said in it, and it takes that first message as
   * its title.
   */
  const startNewConversation = useCallback(() => {
    setActiveConversationId(undefined);
  }, []);

  /**
   * A conversation was removed. When it was the open one, the next
   * conversation opens in its place — or a fresh, empty conversation
   * when none remains.
   */
  const handleConversationRemoved = useCallback((conversationId: string) => {
    setActiveConversationId((current) => {
      if (current !== conversationId) return current;
      const next = conversationsRef.current?.find(
        (conversation) => conversation.id !== conversationId,
      );
      return next?.id;
    });
  }, []);

  /**
   * The turn is over. The conversation's title and its place in the
   * list have both moved, so both are read again.
   */
  const handleFinish = useCallback(() => {
    setStreamingConversationId(undefined);
    void queryClient.invalidateQueries({
      queryKey: queryKeys.agent.conversations(),
    });
  }, [queryClient]);

  const conversationsPane = useCallback(
    (listProps: ChatConversationListProps) => (
      <AgentConversations
        listProps={listProps}
        onNewConversation={startNewConversation}
        onConversationRemoved={handleConversationRemoved}
      />
    ),
    [handleConversationRemoved, startNewConversation],
  );

  const slots = useMemo(
    () => ({
      conversationList: conversationsPane,
      // The runtime ships no stop control, so the composer's button is
      // the desktop's own: it sends, and it stops while a reply is
      // streaming.
      composerSendButton: AgentSendButton,
    }),
    [conversationsPane],
  );

  return (
    <Box
      sx={{
        display: "flex",
        flexDirection: "column",
        // The chat takes the room the page leaves it, and no more: the
        // transcript scrolls inside it and the composer stays put.
        // A percentage height against an auto-height parent is `auto`,
        // so a chat that is not given a height grows with its
        // transcript instead of scrolling inside it.
        flex: 1,
        height: "100%",
        minHeight: 0,
        border: 1,
        borderColor: "divider",
        borderRadius: 1,
        overflow: "hidden",
      }}
    >
      <StreamingConversationContext.Provider value={streamingConversationId}>
        <ChatBox
          adapter={adapter}
          variant="compact"
          density="compact"
          // The runtime scopes a reply to the active conversation, so the
          // id the server named is handed to it as soon as it is known.
          activeConversationId={activeConversationId}
          onActiveConversationChange={setActiveConversationId}
          onFinish={handleFinish}
          conversations={chatConversations}
          slots={slots}
          features={{
            // The conversation list is the runtime's own: it holds the
            // conversations and selects one. The desktop's pane adds the
            // control that starts a new one and the one that removes it.
            conversationList: true,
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
            conversationListLandmarkLabel: t("agent.conversations.list"),
            conversationListNoConversationsLabel: t(
              "agent.conversations.empty",
            ),
            conversationHeaderMenuLabel: t("agent.conversations.list"),
            messageStatusLabel: (status) => {
              const key = MESSAGE_STATUS_LABEL[status];
              return key === undefined ? status : t(key);
            },
            toolStateLabel: (state) => {
              const key = TOOL_STATE_LABEL[state];
              return key === undefined ? state : t(key);
            },
          }}
          sx={{ flex: 1, minHeight: 0 }}
        />
      </StreamingConversationContext.Provider>
    </Box>
  );
}
