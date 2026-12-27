import { useState } from "react";
import { Alert, Box, CircularProgress, IconButton, Tooltip, Typography } from "@aegis/ui/mui";
import { ArrowBack as ArrowBackIcon } from "@aegis/ui/icons";
import { useI18n } from "@aegis/ui/i18n";
import { useNavigate, useParams, useRouter } from "@tanstack/react-router";

import {
  CrfVersionDrawer,
  CrfVersionTable,
  DeleteCrfVersionDialog,
  type CrfVersionChange,
} from "../components";
import {
  useDeleteCrfVersion,
  useListCrfVersions,
  useSetCrfVersionActive,
  useUpdateCrfVersion,
} from "../data/versions";
import { useIsProjectLeader } from "../../mission";
import { errorMessage } from "../../../shared/api/error";
import type { CrfVersion } from "../../../shared/api";

/**
 * The project's CRF versions, and which of them is in force.
 *
 * The page is readable by every member of the project — the version in
 * force is the project's, and everybody works against it. What a
 * **Leader** may change is the operations column, which is absent for
 * anybody else.
 */
export function CrfVersionManagementPage() {
  const { projectCode } = useParams({ strict: false }) as {
    projectCode: string;
  };
  const navigate = useNavigate();
  const router = useRouter();
  const { t } = useI18n();

  const versionsQuery = useListCrfVersions(projectCode);
  const versions = versionsQuery.data ?? [];

  // The leader gate. `null` means the answer is not known yet, and the
  // operations column is absent then too — so it never flashes for a
  // user who is not a leader.
  const isLeader = useIsProjectLeader(projectCode);
  const canManage = isLeader === true;

  const updateMutation = useUpdateCrfVersion(projectCode);
  const activeMutation = useSetCrfVersionActive(projectCode);
  const deleteMutation = useDeleteCrfVersion(projectCode);
  const [editing, setEditing] = useState<CrfVersion | null>(null);
  const [deleting, setDeleting] = useState<CrfVersion | null>(null);

  /**
   * Save what the drawer changed.
   *
   * The name and the flag are two writes: the flag has one write path
   * of its own, and the general update of a version leaves it alone.
   * So a change to one is not a change to the other, and a drawer that
   * changed both makes both writes.
   *
   * The drawer closes when they are all done. A failure leaves it open
   * with the error, so the user can read what went wrong and try
   * again.
   */
  async function save(id: number, change: CrfVersionChange) {
    try {
      if (change.name !== undefined) {
        await updateMutation.mutateAsync({
          id,
          body: { name: change.name },
        });
      }
      if (change.active !== undefined) {
        await activeMutation.mutateAsync({
          id,
          body: { active: change.active },
        });
      }
      setEditing(null);
    } catch {
      // The failure is on the mutation, and the drawer renders it.
    }
  }

  /**
   * Go back in the browser's history, so the user returns to wherever
   * they came from. With no history to go back to — the page opened
   * directly — the CRF form list is where there is to go.
   */
  function goBack() {
    if (router.history.canGoBack()) {
      router.history.back();
      return;
    }
    navigate({
      to: "/project/$projectCode/crf",
      params: { projectCode },
    });
  }

  return (
    <Box sx={{ p: 4, display: "flex", flexDirection: "column", gap: 2 }}>
      <Box sx={{ display: "flex", alignItems: "center", gap: 1 }}>
        <Tooltip title={t("common.back")}>
          <IconButton onClick={goBack} aria-label={t("common.back")}>
            <ArrowBackIcon />
          </IconButton>
        </Tooltip>
        <Typography variant="h5">{t("crf.versions.heading")}</Typography>
      </Box>

      {versionsQuery.isError && (
        <Alert severity="error">{errorMessage(versionsQuery.error)}</Alert>
      )}
      {versionsQuery.isFetching && !versionsQuery.data && (
        <Box sx={{ display: "flex", justifyContent: "center", py: 4 }}>
          <CircularProgress />
        </Box>
      )}

      <CrfVersionTable
        rows={versions}
        loading={versionsQuery.isFetching}
        error={versionsQuery.error}
        canManage={canManage}
        onCreate={() =>
          navigate({
            to: "/project/$projectCode/crf/versions/new",
            params: { projectCode },
          })
        }
        onEdit={setEditing}
        onDelete={setDeleting}
      />

      <CrfVersionDrawer
        open={editing != null}
        row={editing}
        canMutate={canManage}
        onClose={() => setEditing(null)}
        onSave={(id, change) => {
          void save(id, change);
        }}
        mutationError={updateMutation.error ?? activeMutation.error ?? null}
        mutationPending={
          updateMutation.isPending || activeMutation.isPending
        }
      />

      <DeleteCrfVersionDialog
        open={deleting != null}
        row={deleting}
        onClose={() => setDeleting(null)}
        onConfirm={(row) => {
          deleteMutation.mutate(
            { id: row.id },
            { onSuccess: () => setDeleting(null) },
          );
        }}
        mutationError={deleteMutation.error ?? null}
        mutationPending={deleteMutation.isPending}
      />
    </Box>
  );
}
