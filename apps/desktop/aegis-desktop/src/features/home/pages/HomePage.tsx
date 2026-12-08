import { Box, Typography } from "@aegis/ui/mui";
import { useI18n } from "@aegis/ui/i18n";

import { AgentChat } from "../../agent";

export function HomePage() {
  const { t } = useI18n();
  return (
    <Box
      sx={{
        p: 4,
        // The chat fills the pane it is given, so the page needs a
        // height of its own: a percentage height against an
        // auto-height parent is `auto`, and the chat would grow with
        // its transcript instead of scrolling inside it.
        height: "100vh",
        display: "flex",
        flexDirection: "column",
        gap: 3,
        minHeight: 0,
      }}
    >
      <Box>
        <Typography variant="h4" gutterBottom>
          {t("home.heading")}
        </Typography>
        <Typography variant="body1">{t("home.welcome")}</Typography>
      </Box>
      <Typography variant="h6">{t("agent.chat.title")}</Typography>
      {/* The chat's pane takes the room the rest of the page leaves,
          and stretches the chat to fill it. */}
      <Box sx={{ flex: 1, minHeight: 0, display: "flex" }}>
        <AgentChat />
      </Box>
    </Box>
  );
}
