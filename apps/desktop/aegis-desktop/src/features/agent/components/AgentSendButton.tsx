import { IconButton } from "@aegis/ui/mui";
import { useI18n } from "@aegis/ui/i18n";
import { Stop } from "@aegis/ui/icons";
import { ChatComposerSendButton, type ChatComposerSendButtonProps } from "@aegis/ui/chat";
import { useChat } from "@aegis/ui/chat/core";

/**
 * The composer's button: send, and — while a reply is streaming — stop.
 *
 * The chat runtime ships **no stop control**: its send button is
 * merely disabled while a reply is streaming, so there is nothing on
 * the screen to press. The stop is the desktop's own, and it asks the
 * runtime to stop — which aborts the stream and asks the desktop to
 * cancel the turn, so the model stops working rather than only ceasing
 * to be read.
 */
export function AgentSendButton(props: ChatComposerSendButtonProps) {
  const { t } = useI18n();
  const { isStreaming, stopStreaming } = useChat();

  if (!isStreaming) {
    return <ChatComposerSendButton {...props} />;
  }

  return (
    <IconButton
      onClick={stopStreaming}
      aria-label={t("agent.chat.composer.stop")}
      sx={(theme) => ({
        display: "inline-flex",
        alignItems: "center",
        justifyContent: "center",
        width: 36,
        height: 36,
        border: "none",
        borderRadius: "50%",
        backgroundColor: theme.palette.primary.main,
        color: theme.palette.primary.contrastText,
        cursor: "pointer",
        flexShrink: 0,
        marginInlineStart: "auto",
        "&:hover": { backgroundColor: theme.palette.primary.dark },
        "&:focus-visible": {
          outline: `2px solid ${theme.palette.primary.main}`,
          outlineOffset: 2,
        },
      })}
    >
      <Stop fontSize="inherit" />
    </IconButton>
  );
}
