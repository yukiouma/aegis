import { useEffect, useState } from "react";
import {
  Alert,
  Button,
  Dialog,
  DialogActions,
  DialogContent,
  DialogTitle,
  TextField,
} from "@aegis/ui/mui";
import { useI18n } from "@aegis/ui/i18n";

import type { ApiError } from "../../../shared/api";
import { errorMessage } from "../../../shared/api/error";

interface CreateMissionDialogProps {
  open: boolean;
  /** Whether the reader may make a mission. */
  canMutate: boolean;
  onClose: () => void;
  /**
   * The mission is made with this code, and this description.
   *
   * The description is `null` when the leader wrote nothing worth
   * saying: a description that is present but says nothing is refused
   * by the domain, so the desktop does not offer one.
   */
  onCreate: (missionCode: string, missionDescription: string | null) => void;
  mutationError: ApiError | null;
  mutationPending: boolean;
}

/**
 * The dialog that makes a mission.
 *
 * The code is free text: a mission names one piece of work, and nothing
 * constrains what a piece of work may be called. The description says
 * what the mission is for, and is optional — a mission with no
 * description is a normal mission. The mission is made with nobody on
 * it — the drawer is where people are put on it.
 *
 * Only a leader of the project may make a mission, so the code, the
 * description and the button are disabled for anybody else.
 */
export function CreateMissionDialog({
  open,
  canMutate,
  onClose,
  onCreate,
  mutationError,
  mutationPending,
}: CreateMissionDialogProps) {
  const { t } = useI18n();
  const [missionCode, setMissionCode] = useState("");
  const [description, setDescription] = useState("");

  useEffect(() => {
    if (!open) return;
    setMissionCode("");
    setDescription("");
  }, [open]);

  return (
    <Dialog open={open} onClose={onClose} fullWidth maxWidth="xs">
      <DialogTitle>{t("missionAssignment.create.title")}</DialogTitle>
      <DialogContent>
        {mutationError && (
          <Alert severity="error" sx={{ mb: 2 }}>
            {errorMessage(mutationError)}
          </Alert>
        )}
        <TextField
          autoFocus
          fullWidth
          size="small"
          disabled={!canMutate}
          label={t("missionAssignment.create.field.code")}
          value={missionCode}
          onChange={(event) => setMissionCode(event.target.value)}
        />
        <TextField
          fullWidth
          multiline
          minRows={2}
          size="small"
          disabled={!canMutate}
          sx={{ mt: 2 }}
          label={t("missionAssignment.create.field.description")}
          value={description}
          onChange={(event) => setDescription(event.target.value)}
        />
      </DialogContent>
      <DialogActions>
        <Button onClick={onClose}>{t("common.close")}</Button>
        <Button
          variant="contained"
          disabled={!canMutate || missionCode.trim() === "" || mutationPending}
          onClick={() => onCreate(missionCode.trim(), description.trim() || null)}
        >
          {t("missionAssignment.create.submit")}
        </Button>
      </DialogActions>
    </Dialog>
  );
}
