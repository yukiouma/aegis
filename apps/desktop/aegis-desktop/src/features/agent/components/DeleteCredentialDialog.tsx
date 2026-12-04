import {
  Alert,
  Button,
  Dialog,
  DialogActions,
  DialogContent,
  DialogContentText,
  DialogTitle,
} from "@aegis/ui/mui";
import { useI18n } from "@aegis/ui/i18n";

import { errorMessage } from "../../../shared/api/error";
import type { CredentialView } from "../../../shared/api";

export interface DeleteCredentialDialogProps {
  open: boolean;
  row: CredentialView | null;
  onClose: () => void;
  onConfirm: (row: CredentialView) => void;
  pending: boolean;
  error: unknown;
}

export function DeleteCredentialDialog({
  open,
  row,
  onClose,
  onConfirm,
  pending,
  error,
}: DeleteCredentialDialogProps) {
  const { t } = useI18n();
  return (
    <Dialog open={open} onClose={onClose}>
      <DialogTitle>{t("agent.credential.delete.title")}</DialogTitle>
      <DialogContent>
        <DialogContentText>
          {t("agent.credential.delete.confirm", { name: row?.name ?? "" })}
        </DialogContentText>
        {row?.isActive && (
          <Alert severity="warning" sx={{ mt: 2 }}>
            {t("agent.credential.delete.activeWarning")}
          </Alert>
        )}
        {Boolean(error) && (
          <DialogContentText sx={{ mt: 2, color: "error.main" }}>
            {t("agent.credential.delete.failed", {
              message: errorMessage(error),
            })}
          </DialogContentText>
        )}
      </DialogContent>
      <DialogActions>
        <Button onClick={onClose} disabled={pending}>
          {t("common.cancel")}
        </Button>
        <Button
          color="error"
          onClick={() => row && onConfirm(row)}
          disabled={pending || !row}
        >
          {t("common.confirm")}
        </Button>
      </DialogActions>
    </Dialog>
  );
}
