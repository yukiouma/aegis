import { Box, Typography } from "@aegis/ui/mui";
import { useI18n } from "@aegis/ui/i18n";

import { AgentChat } from "../../agent";

export function HomePage() {
  const { t } = useI18n();
  return (
    <Box
      sx={{
        p: 4,
        height: "100%",
        display: "flex",
        flexDirection: "column",
        gap: 3,
      }}
    >
      <Box>
        <Typography variant="h4" gutterBottom>
          {t("home.heading")}
        </Typography>
        <Typography variant="body1">{t("home.welcome")}</Typography>
      </Box>
      <Typography variant="h6">{t("agent.chat.title")}</Typography>
      <Box sx={{ flex: 1, minHeight: 0 }}>
        <AgentChat />
      </Box>
    </Box>
  );
}
