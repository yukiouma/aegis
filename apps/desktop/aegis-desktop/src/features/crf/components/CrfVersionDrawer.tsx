import { useEffect, useState } from "react";
import {
  Alert,
  Box,
  Button,
  Drawer,
  Stack,
  TextField,
  Typography,
} from "@aegis/ui/mui";
import { useI18n } from "@aegis/ui/i18n";

import { errorMessage } from "../../../shared/api/error";
import type { ApiError, CrfVersion } from "../../../shared/api";

/**
 * What the user changed about a version. A field that was not changed
 * is absent from it, so the page issues only the writes that were
 * asked for.
 */
export interface CrfVersionChange {
  /** The version's new name. Absent when the name was not changed. */
  name?: string;
  /** Whether the version is the one in force. Absent when unchanged. */
  active?: boolean;
}

interface Props {
  open: boolean;
  row: CrfVersion | null;
  onClose: () => void;
  onSave: (id: number, change: CrfVersionChange) => void;
  mutationError: ApiError | null;
  mutationPending: boolean;
}

/**
 * Right-anchored drawer for editing a **CRF version**.
 *
 * The drawer owns its form state; the page owns the writes. What the
 * drawer reports is what changed — a name that was not touched is not
 * in the change, so no write is made for it.
 */
export function CrfVersionDrawer({
  open,
  row,
  onClose,
  onSave,
  mutationError,
  mutationPending,
}: Props) {
  const { t } = useI18n();
  const [name, setName] = useState("");

  useEffect(() => {
    if (!open || !row) return;
    setName(row.name);
  }, [open, row]);

  const trimmed = name.trim();
  const nameChanged = row != null && trimmed !== "" && trimmed !== row.name;
  const submitDisabled = mutationPending || !nameChanged;

  function handleSubmit() {
    if (submitDisabled || !row) return;
    onSave(row.id, { name: trimmed });
  }

  return (
    <Drawer
      anchor="right"
      open={open}
      onClose={onClose}
      slotProps={{ paper: { sx: { width: 480 } } }}
    >
      <Box sx={{ p: 3, display: "flex", flexDirection: "column", gap: 2 }}>
        <Typography variant="h6">{t("crf.versions.drawer.title")}</Typography>
        <Stack spacing={2}>
          <TextField
            size="small"
            label={t("crf.versions.drawer.field.name")}
            value={name}
            onChange={(e) => setName(e.target.value)}
            required
            slotProps={{ htmlInput: { maxLength: 128 } }}
          />
        </Stack>
        {mutationError && (
          <Alert severity="error">{errorMessage(mutationError)}</Alert>
        )}
        <Box sx={{ display: "flex", gap: 1, justifyContent: "flex-end" }}>
          <Button onClick={onClose} disabled={mutationPending}>
            {t("common.cancel")}
          </Button>
          <Button
            variant="contained"
            onClick={handleSubmit}
            disabled={submitDisabled}
          >
            {t("common.save")}
          </Button>
        </Box>
      </Box>
    </Drawer>
  );
}
