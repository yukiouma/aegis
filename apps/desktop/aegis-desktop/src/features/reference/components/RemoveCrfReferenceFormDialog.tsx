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
import type { ApiError, CrfForm } from "../../../shared/api";

interface Props {
  open: boolean;
  row: CrfForm | null;
  onClose: () => void;
  onConfirm: (form: CrfForm) => void;
  mutationError: ApiError | null;
  mutationPending: boolean;
}

/**
 * Confirms taking a form out of the catalogue.
 *
 * The wording is deliberate: the form is removed from the catalogue,
 * not deleted. The form itself, its items, its options, its units and
 * its annotations all survive — only its reference state is unset.
 */
export function RemoveCrfReferenceFormDialog({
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
      <DialogTitle>{t("reference.crf.remove.title")}</DialogTitle>
      <DialogContent>
        {row && (
          <Alert severity="warning">
            {t("reference.crf.remove.message", {
              code: row.code,
              name: row.name,
            })}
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
          {t("reference.crf.remove.submit")}
        </Button>
      </DialogActions>
    </Dialog>
  );
}
