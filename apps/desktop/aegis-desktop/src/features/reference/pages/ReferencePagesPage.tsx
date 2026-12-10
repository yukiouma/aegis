import type { ComponentType } from "react";
import { useNavigate } from "@tanstack/react-router";
import {
  Box,
  Card,
  CardActionArea,
  CardContent,
  Typography,
} from "@aegis/ui/mui";
import { useI18n, type TranslationKey } from "@aegis/ui/i18n";
import { Article as ArticleIcon } from "@aegis/ui/icons";

const CrfReferenceIcon = () => <ArticleIcon />;

/**
 * A kind of reference the application knows about — a card on the hub.
 */
interface ReferenceKind {
  titleKey: TranslationKey;
  descriptionKey: TranslationKey;
  target: "/references/crf";
  icon: ComponentType;
}

/**
 * The kinds of reference. The hub is a navigation surface: it lists
 * kinds, not the material they hold, so it counts nothing.
 *
 * A second kind — a project SDTM reference, say — takes its place
 * beside this one without anything else moving.
 */
const KINDS: ReferenceKind[] = [
  {
    titleKey: "reference.crf.heading",
    descriptionKey: "reference.crf.description",
    target: "/references/crf",
    icon: CrfReferenceIcon,
  },
];

export function ReferencePagesPage() {
  const { t } = useI18n();
  const navigate = useNavigate();

  return (
    <Box sx={{ p: 4, display: "flex", flexDirection: "column", gap: 3 }}>
      <Typography variant="h4">{t("reference.heading")}</Typography>

      <Box sx={{ display: "flex", gap: 3, flexWrap: "wrap" }}>
        {KINDS.map((kind) => (
          <Card key={kind.target} sx={{ flex: 1, minWidth: 320 }}>
            <CardActionArea onClick={() => navigate({ to: kind.target })}>
              <CardContent>
                <Box sx={{ display: "flex", alignItems: "center", gap: 1 }}>
                  <kind.icon />
                  <Typography variant="h6">{t(kind.titleKey)}</Typography>
                </Box>
                <Typography color="textSecondary">
                  {t(kind.descriptionKey)}
                </Typography>
              </CardContent>
            </CardActionArea>
          </Card>
        ))}
      </Box>
    </Box>
  );
}
