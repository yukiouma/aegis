import { useMemo, useState } from "react";
import {
  Alert,
  Box,
  Checkbox,
  FormControlLabel,
  Skeleton,
  Typography,
} from "@aegis/ui/mui";
import { useI18n } from "@aegis/ui/i18n";

import { errorMessage } from "../../../shared/api/error";
import { useUserWorkload } from "../data/list";
import { WorkloadChart } from "../components/WorkloadChart";

/** The height of the loading skeleton, in px. */
const SKELETON_HEIGHT = 420;

/**
 * The workload of every user in the system.
 *
 * Two kinds of workload are counted — the mission workload (the CRF
 * forms a person is waiting on) and the leader workload (the projects
 * they lead) — and the two checkboxes decide which of them the graph
 * draws. Both start on, so the page opens showing the whole picture.
 *
 * The order of the rows follows the kind on display: with both on, the
 * mission workload orders them; with one on, that kind does. The
 * heaviest is at the top.
 *
 * Role authorization is enforced by the route guard at
 * `/_authed/_layout/management`, not here — by the time this
 * component mounts, the caller is already `root` or `admin`.
 */
export function WorkloadPage() {
  const { t } = useI18n();
  const workload = useUserWorkload();
  const [showMission, setShowMission] = useState(true);
  const [showLeader, setShowLeader] = useState(true);

  const rows = useMemo(() => {
    const list = [...(workload.data ?? [])];
    // The kind on its own orders the rows; the other kind breaks a
    // tie, and the name breaks a tie of that.
    const primary = (row: (typeof list)[number]) =>
      showMission ? row.missionWorkload : row.leaderWorkload;
    const secondary = (row: (typeof list)[number]) =>
      showMission ? row.leaderWorkload : row.missionWorkload;
    list.sort((a, b) => {
      const byPrimary = primary(b) - primary(a);
      if (byPrimary !== 0) return byPrimary;
      const bySecondary = secondary(b) - secondary(a);
      if (bySecondary !== 0) return bySecondary;
      return a.userName.localeCompare(b.userName);
    });
    return list;
  }, [workload.data, showMission]);

  const isLoading = workload.isLoading;
  const isError = workload.isError;
  const hasRows = rows.length > 0;
  const hasNothingSelected = !showMission && !showLeader;

  return (
    <Box sx={{ p: 4, display: "flex", flexDirection: "column", gap: 2 }}>
      <Typography variant="h5">{t("workload.title")}</Typography>

      <Box sx={{ display: "flex", alignItems: "center", gap: 3 }}>
        <FormControlLabel
          control={
            <Checkbox
              checked={showMission}
              onChange={(event) => setShowMission(event.target.checked)}
            />
          }
          label={t("workload.showMission")}
        />
        <FormControlLabel
          control={
            <Checkbox
              checked={showLeader}
              onChange={(event) => setShowLeader(event.target.checked)}
            />
          }
          label={t("workload.showLeader")}
        />
      </Box>

      {isError ? (
        <Alert severity="error">
          {t("workload.loadFailed", { message: errorMessage(workload.error) })}
        </Alert>
      ) : null}

      {isLoading ? (
        <Skeleton variant="rounded" height={SKELETON_HEIGHT} />
      ) : null}

      {!isLoading && !isError && hasNothingSelected ? (
        <Typography color="textSecondary">
          {t("workload.empty.select")}
        </Typography>
      ) : null}

      {!isLoading && !isError && !hasNothingSelected && !hasRows ? (
        <Typography color="textSecondary">{t("workload.empty.none")}</Typography>
      ) : null}

      {!isLoading && !isError && !hasNothingSelected && hasRows ? (
        <WorkloadChart
          rows={rows}
          showMission={showMission}
          showLeader={showLeader}
        />
      ) : null}
    </Box>
  );
}
