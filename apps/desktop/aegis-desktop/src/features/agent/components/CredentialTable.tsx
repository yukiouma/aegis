import {
  Alert,
  Box,
  Button,
  CircularProgress,
  IconButton,
  Paper,
  Switch,
  Table,
  TableBody,
  TableCell,
  TableContainer,
  TableHead,
  TableRow,
  Tooltip,
  Typography,
} from "@aegis/ui/mui";
import {
  Add as AddIcon,
  Delete as DeleteIcon,
  Edit as EditIcon,
} from "@aegis/ui/icons";
import { useI18n } from "@aegis/ui/i18n";

import { errorMessage } from "../../../shared/api/error";
import type { CredentialView } from "../../../shared/api";

export interface CredentialTableProps {
  rows: CredentialView[];
  loading: boolean;
  error: unknown;
  onRetry: () => void;
  onCreate: () => void;
  onEdit: (row: CredentialView) => void;
  onActivate: (row: CredentialView) => void;
  onDeactivate: (row: CredentialView) => void;
  onDelete: (row: CredentialView) => void;
}

export function CredentialTable({
  rows,
  loading,
  error,
  onRetry,
  onCreate,
  onEdit,
  onActivate,
  onDeactivate,
  onDelete,
}: CredentialTableProps) {
  const { t } = useI18n();

  if (error) {
    return (
      <Box sx={{ display: "flex", flexDirection: "column", gap: 1 }}>
        <Alert severity="error">
          {t("agent.credential.loadFailed", { message: errorMessage(error) })}
        </Alert>
        <Box>
          <Button onClick={onRetry}>{t("common.retry")}</Button>
        </Box>
      </Box>
    );
  }

  const showSpinner = loading && rows.length === 0;

  return (
    <TableContainer component={Paper}>
      <Table size="small">
        <TableHead>
          <TableRow>
            <TableCell>{t("agent.credential.col.name")}</TableCell>
            <TableCell>{t("agent.credential.col.endpoint")}</TableCell>
            <TableCell>{t("agent.credential.col.model")}</TableCell>
            <TableCell>{t("agent.credential.col.active")}</TableCell>
            <TableCell>{t("agent.credential.col.contextWindow")}</TableCell>
            <TableCell align="right">
              <Tooltip title={t("agent.credential.action.create")}>
                <IconButton
                  size="small"
                  aria-label={t("agent.credential.action.create")}
                  onClick={onCreate}
                >
                  <AddIcon fontSize="small" />
                </IconButton>
              </Tooltip>
            </TableCell>
          </TableRow>
        </TableHead>
        <TableBody>
          {rows.map((row) => (
            <TableRow key={row.id} hover>
              <TableCell>{row.name}</TableCell>
              <TableCell>{row.baseUrl}</TableCell>
              <TableCell>{row.modelId}</TableCell>
              <TableCell>
                <Switch
                  size="small"
                  checked={row.isActive}
                  onChange={() =>
                    row.isActive ? onDeactivate(row) : onActivate(row)
                  }
                  slotProps={{
                    input: { "aria-label": t("agent.credential.active") },
                  }}
                />
              </TableCell>
              <TableCell>{row.contextWindow ?? "—"}</TableCell>
              <TableCell align="right">
                <IconButton
                  size="small"
                  aria-label={t("agent.credential.action.edit")}
                  onClick={() => onEdit(row)}
                >
                  <EditIcon fontSize="small" />
                </IconButton>
                <IconButton
                  size="small"
                  color="error"
                  aria-label={t("agent.credential.action.delete")}
                  onClick={() => onDelete(row)}
                >
                  <DeleteIcon fontSize="small" />
                </IconButton>
              </TableCell>
            </TableRow>
          ))}
        </TableBody>
      </Table>
      {showSpinner && (
        <Box sx={{ display: "flex", justifyContent: "center", py: 4 }}>
          <CircularProgress />
        </Box>
      )}
      {!showSpinner && rows.length === 0 && (
        <Box sx={{ display: "flex", justifyContent: "center", py: 4 }}>
          <Typography color="text.secondary">
            {t("agent.credential.empty")}
          </Typography>
        </Box>
      )}
    </TableContainer>
  );
}
