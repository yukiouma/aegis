import {
  Box,
  IconButton,
  Paper,
  Table,
  TableBody,
  TableCell,
  TableContainer,
  TableHead,
  TableRow,
  Tooltip,
} from "@aegis/ui/mui";
import {
  Delete as DeleteIcon,
  Edit as EditIcon,
  FiberManualRecord as FiberManualRecordIcon,
  NoteAdd as NoteAddIcon,
  RadioButtonUnchecked as RadioButtonUncheckedIcon,
} from "@aegis/ui/icons";
import { useI18n } from "@aegis/ui/i18n";

import type { CrfVersion } from "../../../shared/api";

interface Props {
  rows: CrfVersion[];
  loading: boolean;
  error: unknown;
  /**
   * Whether the project's leader may change its versions. The
   * operations column is absent for anybody else — the page offers no
   * action that would be refused.
   */
  canManage: boolean;
  onCreate: () => void;
  onEdit: (row: CrfVersion) => void;
  onDelete: (row: CrfVersion) => void;
}

/**
 * The project's CRF versions, and which of them is in force.
 *
 * The active column is the point of the table: a **CRF version** may
 * be active, and at most one in a project is — the one the project is
 * working on. The version in force is drawn in the success colour and
 * every other version apart from it.
 */
export function CrfVersionTable({
  rows,
  loading,
  error,
  canManage,
  onCreate,
  onEdit,
  onDelete,
}: Props) {
  const { t } = useI18n();

  return (
    <TableContainer component={Paper} sx={{ maxHeight: "calc(100vh - 160px)" }}>
      <Table size="small" stickyHeader>
        <TableHead>
          <TableRow>
            <TableCell>{t("crf.versions.column.name")}</TableCell>
            <TableCell>{t("crf.versions.column.active")}</TableCell>
            {canManage && (
              <TableCell
                align="right"
                data-testid="crf-version-table-actions-header"
              >
                <Box
                  sx={{
                    display: "flex",
                    alignItems: "center",
                    justifyContent: "flex-end",
                    gap: 0.5,
                  }}
                >
                  <Tooltip title={t("crf.toolbar.createVersion")}>
                    <IconButton
                      size="small"
                      aria-label={t("crf.toolbar.createVersion")}
                      onClick={onCreate}
                    >
                      <NoteAddIcon />
                    </IconButton>
                  </Tooltip>
                </Box>
              </TableCell>
            )}
          </TableRow>
        </TableHead>
        <TableBody>
          {rows.length === 0 && !loading && !error && (
            <TableRow>
              <TableCell colSpan={canManage ? 3 : 2} align="center">
                <Box sx={{ py: 3, color: "text.secondary" }}>
                  {t("crf.versions.empty")}
                </Box>
              </TableCell>
            </TableRow>
          )}
          {rows.map((row) => (
            <TableRow key={row.id} hover>
              <TableCell>{row.name}</TableCell>
              <TableCell>
                {row.active ? (
                  <FiberManualRecordIcon
                    fontSize="small"
                    color="success"
                    aria-label={t("crf.versions.state.active")}
                  />
                ) : (
                  <RadioButtonUncheckedIcon
                    fontSize="small"
                    color="disabled"
                    aria-label={t("crf.versions.state.inactive")}
                  />
                )}
              </TableCell>
              {canManage && (
                <TableCell align="right">
                  <Tooltip title={t("crf.versions.action.edit")}>
                    <IconButton
                      size="small"
                      aria-label={t("crf.versions.action.edit")}
                      onClick={() => onEdit(row)}
                    >
                      <EditIcon />
                    </IconButton>
                  </Tooltip>
                  <Tooltip title={t("crf.versions.action.delete")}>
                    <IconButton
                      size="small"
                      color="error"
                      aria-label={t("crf.versions.action.delete")}
                      onClick={() => onDelete(row)}
                    >
                      <DeleteIcon />
                    </IconButton>
                  </Tooltip>
                </TableCell>
              )}
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </TableContainer>
  );
}
