import {
  Alert,
  Button,
  Dialog,
  DialogActions,
  DialogContent,
  DialogTitle,
} from "@aegis/ui/mui";
import { useI18n } from "@aegis/ui/i18n";

import { errorMessage } from "../../../shared/api/error";
import type { ApiError, CrfVersion } from "../../../shared/api";

interface Props {
  open: boolean;
  row: CrfVersion | null;
  onClose: () => void;
  onConfirm: (row: CrfVersion) => void;
  mutationError: ApiError | null;
  mutationPending: boolean;
}

/**
 * The confirmation for deleting a CRF version.
 *
 * Deleting a version is a hard delete: its forms go with it, and
 * through them their items, options, units and annotations. The dialog
 * says so before the user commits, and says more when the version is
 * the one in force — deleting it leaves the project with no active CRF
 * version at all.
 */
export function DeleteCrfVersionDialog({
  open,
  row,
  onClose,
  onConfirm,
  mutationError,
  mutationPending,
}: Props) {
  const { t } = useI18n();
  return (
    <Dialog open={open} onClose={onClose} maxWidth="xs" fullWidth>
      <DialogTitle>{t("crf.versions.delete.title")}</DialogTitle>
      <DialogContent>
        {row && (
          <Alert severity="warning">
            {t("crf.versions.delete.message", { name: row.name })}
          </Alert>
        )}
        {row?.active && (
          <Alert severity="warning" sx={{ mt: 2 }}>
            {t("crf.versions.delete.activeWarning")}
          </Alert>
        )}
        {mutationError && (
          <Alert severity="error" sx={{ mt: 2 }}>
            {errorMessage(mutationError)}
          </Alert>
        )}
      </DialogContent>
      <DialogActions>
        <Button onClick={onClose} disabled={mutationPending}>
          {t("common.cancel")}
        </Button>
        <Button
          variant="contained"
          color="error"
          disabled={mutationPending || !row}
          onClick={() => row && onConfirm(row)}
        >
          {t("crf.versions.delete.submit")}
        </Button>
      </DialogActions>
    </Dialog>
  );
}
